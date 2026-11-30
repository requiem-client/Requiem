use std::{
    collections::BTreeMap,
    fs,
    io::{
        self,
        Write,
    },
    path::PathBuf,
    sync::Once,
};

use keyring::Entry;
use thiserror::Error;

use crate::utils::prefs;

const SERVICE: &str = "requiem";

/// Where secrets go when the OS has no credential store to put them in.
const PLAIN_FILE: &str = "secrets.json";

#[derive(Debug, Error)]
pub enum TokenStoreError {
    #[error("keyring error: {0}")]
    Keyring(#[from] keyring::Error),
    #[error("no credential store and no config directory to fall back to")]
    NoConfigDir,
    #[error("plain text store error: {0}")]
    Plain(#[from] io::Error),
    #[error("plain text store is corrupted: {0}")]
    PlainFormat(#[from] serde_json::Error),
}

pub struct TokenStore {
    service: &'static str,
    account: String,
}

impl TokenStore {
    pub fn new(account: impl Into<String>) -> Self {
        Self::in_service(SERVICE, account)
    }

    pub(crate) fn in_service(
        service: &'static str,
        account: impl Into<String>,
    ) -> Self {
        Self {
            service,
            account: account.into(),
        }
    }

    /// The OS keyring entry, or [`None`] when no credential store could be
    /// started (e.g. no Secret Service provider on Linux).
    fn entry(&self) -> Option<Entry> {
        match Entry::new(self.service, &self.account) {
            Ok(entry) => Some(entry),
            Err(err) => {
                static WARNED: Once = Once::new();
                WARNED.call_once(|| {
                    log::warn!(
                        "no OS credential store ({err}); keeping secrets in \
                         plain text in {PLAIN_FILE}"
                    );
                });
                None
            }
        }
    }

    pub fn save(
        &self,
        token: &str,
    ) -> Result<(), TokenStoreError> {
        let Some(entry) = self.entry() else {
            return PlainStore::open()?.set(self.service, &self.account, token);
        };
        entry.set_password(token)?;
        if let Some(plain) = PlainStore::at_config_dir() {
            plain.remove(self.service, &self.account)?;
        }
        Ok(())
    }

    pub fn load(&self) -> Result<Option<String>, TokenStoreError> {
        let Some(entry) = self.entry() else {
            return PlainStore::open()?.get(self.service, &self.account);
        };
        match entry.get_password() {
            Ok(token) => return Ok(Some(token)),
            Err(keyring::Error::NoEntry) => {}
            Err(err) => return Err(err.into()),
        }
        // A store showed up since this was saved in plain text, transfer it to the store
        let Some(plain) = PlainStore::at_config_dir() else {
            return Ok(None);
        };
        let Some(token) = plain.get(self.service, &self.account)? else {
            return Ok(None);
        };
        match entry.set_password(&token) {
            Ok(()) => plain.remove(self.service, &self.account)?,
            Err(err) => {
                log::warn!(
                    "failed to move a plain-text secret to the keyring: {err}"
                );
            }
        }
        Ok(Some(token))
    }

    pub fn clear(&self) -> Result<(), TokenStoreError> {
        if let Some(entry) = self.entry() {
            match entry.delete_credential() {
                Ok(()) | Err(keyring::Error::NoEntry) => {}
                Err(err) => return Err(err.into()),
            }
        }
        if let Some(plain) = PlainStore::at_config_dir() {
            plain.remove(self.service, &self.account)?;
        }
        Ok(())
    }
}

/// Plain text token store for when there is no secret service
struct PlainStore {
    path: PathBuf,
}

type Secrets = BTreeMap<String, BTreeMap<String, String>>;

impl PlainStore {
    fn at_config_dir() -> Option<Self> {
        prefs::config_dir().map(|dir| Self {
            path: dir.join(PLAIN_FILE),
        })
    }

    fn open() -> Result<Self, TokenStoreError> {
        Self::at_config_dir().ok_or(TokenStoreError::NoConfigDir)
    }

    fn read(&self) -> Result<Secrets, TokenStoreError> {
        match fs::read_to_string(&self.path) {
            Ok(raw) => Ok(serde_json::from_str(&raw)?),
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                Ok(Secrets::new())
            }
            Err(err) => Err(err.into()),
        }
    }

    fn write(
        &self,
        secrets: &Secrets,
    ) -> Result<(), TokenStoreError> {
        if secrets.is_empty() {
            return match fs::remove_file(&self.path) {
                Ok(()) => Ok(()),
                Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
                Err(err) => Err(err.into()),
            };
        }
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
        }
        let tmp = self.path.with_extension("json.tmp");
        let mut options = fs::OpenOptions::new();
        options
            .write(true)
            .create(true)
            .truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(&tmp)?;
        serde_json::to_writer_pretty(&mut file, secrets)?;
        file.flush()?;
        file.sync_all()?;
        fs::rename(&tmp, &self.path)?;
        Ok(())
    }

    fn get(
        &self,
        service: &str,
        account: &str,
    ) -> Result<Option<String>, TokenStoreError> {
        Ok(self
            .read()?
            .get(service)
            .and_then(|accounts| accounts.get(account))
            .cloned())
    }

    fn set(
        &self,
        service: &str,
        account: &str,
        secret: &str,
    ) -> Result<(), TokenStoreError> {
        let mut secrets = self.read()?;
        secrets
            .entry(service.to_string())
            .or_default()
            .insert(account.to_string(), secret.to_string());
        self.write(&secrets)
    }

    fn remove(
        &self,
        service: &str,
        account: &str,
    ) -> Result<(), TokenStoreError> {
        let mut secrets = self.read()?;
        let Some(accounts) = secrets.get_mut(service) else {
            return Ok(());
        };
        if accounts.remove(account).is_none() {
            return Ok(());
        }
        if accounts.is_empty() {
            secrets.remove(service);
        }
        self.write(&secrets)
    }
}
