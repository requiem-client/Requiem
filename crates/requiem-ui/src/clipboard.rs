use std::{
    borrow::Cow,
    env,
    io,
    path,
    process::{
        self,
        Command,
        Stdio,
    },
    sync::{
        LazyLock,
        Mutex,
        PoisonError,
    },
    thread::{
        self,
        JoinHandle,
    },
};

use arboard::{
    Clipboard,
    ImageData,
};
use ipc_channel::ipc::{
    self,
    IpcOneShotServer,
    IpcReceiver,
    IpcSender,
    IpcSharedMemory,
};
use serde::{
    Deserialize,
    Serialize,
};

static CB: LazyLock<Option<Mutex<Clipboard>>> =
    LazyLock::new(|| match Clipboard::new() {
        Ok(cb) => Some(Mutex::new(cb)),
        Err(e) => {
            log::error!("Failed to initialize clipboard: {e}");
            None
        }
    });

#[derive(Serialize, Deserialize)]
enum Msg {
    SetText(String),
    SetImage {
        width: usize,
        height: usize,
        rgba: IpcSharedMemory,
    },
}

type Tx = IpcSender<Msg>;
type Rx = IpcReceiver<Msg>;
type Bootstrap = (Tx, Rx);

const ENV_KEY: &str = "REQUIEM_CLIP_SOCJKET_NAME";

/// On linux, the clipboard is held by the process that set it, when the process exits, the data is lost
/// to avoid losing the data, we spawn a daemon that holds the data and outlives us
static DAEMON: Mutex<Option<Tx>> = Mutex::new(None);

/// `cmd` must be setup to call [`handle_daemon`] in the child process
pub fn spawn_daemon(mut cmd: Command) -> io::Result<()> {
    let (tx, name) = IpcOneShotServer::<Bootstrap>::new()?;
    // we can't leave stdio open because the daemon will outlive us and anything that waits on the fds will hang
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .env(ENV_KEY, &name);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt as _;
        // The whole point of the daemon is to outlive the parent
        cmd.process_group(0);
    }
    cmd.spawn().inspect_err(|e| {
        log::error!("Failed to spawn clipboard daemon process: {e}");
    })?;
    let (_, (tx, _)) = tx
        .accept()
        .map_err(io::Error::other)
        .inspect_err(|e| {
            log::error!("Failed to accept clipboard daemon connection: {e}");
        })?;
    let mut d = DAEMON
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    if d.is_some() {
        log::warn!("Clipboard daemon already running");
    }
    *d = Some(tx);
    drop(d);
    Ok(())
}

fn finalize(t: JoinHandle<()>) -> ! {
    t.join()
        .expect("Failed to join last clipboard waiter");
    process::exit(0);
}

#[cfg(target_os = "linux")]
macro_rules! wait {
    ($e:expr) => {
        ::arboard::SetExtLinux::wait($e)
    };
}
#[cfg(not(target_os = "linux"))]
macro_rules! wait {
    ($e:expr) => {
        $e
    };
}

pub fn handle_daemon() -> ! {
    let name = env::var(ENV_KEY).expect("REQUIEM_CLIP_SOCKET_NAME not set");
    let bootstrap = IpcSender::<Bootstrap>::connect(name)
        .expect("Failed to connect to bootstrap socket");
    let (parent_tx, self_rx) =
        ipc::channel().expect("failed to make parent_tx channel");
    let (self_tx, parent_rx) =
        ipc::channel().expect("failed to make parent_rx channel");
    bootstrap
        .send((parent_tx, parent_rx))
        .expect("Failed to bootstrap daemon socket");
    drop(self_tx);
    let mut last_thread: JoinHandle<()> = thread::spawn(|| {});
    loop {
        let Ok(msg) = self_rx.recv() else {
            log::info!(
                "Clipboard parent process exited, waiting for last clipboard to be cleared, then exiting"
            );
            finalize(last_thread);
        };
        match msg {
            Msg::SetText(text) => {
                last_thread = thread::spawn(move || {
                    wait!(
                        Clipboard::new()
                            .expect("Failed to create clipboard")
                            .set()
                    )
                    .text(text)
                    .expect("Failed to set text");
                });
            }
            Msg::SetImage {
                width,
                height,
                rgba,
            } => {
                last_thread = thread::spawn(move || {
                    wait!(
                        Clipboard::new()
                            .expect("Failed to create clipboard")
                            .set()
                    )
                    .image(ImageData {
                        width,
                        height,
                        bytes: Cow::Borrowed(&rgba),
                    })
                    .expect("Failed to set image");
                });
            }
        }
    }
}

#[must_use]
pub fn get_text() -> Option<String> {
    CB.as_ref()?
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get_text()
        .ok()
}

pub fn set_text(text: impl Into<String>) -> bool {
    if let Some(tx) = DAEMON
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
    {
        tx.send(Msg::SetText(text.into()))
            .is_ok()
    } else {
        log::warn!(
            "Clipboard daemon not running, falling back to local clipboard"
        );
        CB.as_ref()
            .map(|mutex| {
                mutex
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
            })
            .and_then(|mut clipboard| clipboard.set_text(text.into()).ok())
            .is_some()
    }
}

#[must_use]
pub fn get_files() -> Vec<path::PathBuf> {
    CB.as_ref()
        .map(|mtx| {
            mtx.lock()
                .unwrap_or_else(PoisonError::into_inner)
        })
        .and_then(|mut c| c.get().file_list().ok())
        .unwrap_or_default()
}

#[must_use]
pub fn get_image() -> Option<(usize, usize, Vec<u8>)> {
    let image = CB
        .as_ref()?
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get_image()
        .ok()?;

    Some((image.width, image.height, image.bytes.into_owned()))
}

#[must_use]
pub fn set_image(
    width: usize,
    height: usize,
    rgba: IpcSharedMemory,
) -> bool {
    if let Some(tx) = DAEMON
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
    {
        tx.send(Msg::SetImage {
            width,
            height,
            rgba,
        })
        .is_ok()
    } else {
        log::warn!(
            "Clipboard daemon not running, falling back to local clipboard"
        );
        CB.as_ref()
            .map(|mtx| {
                mtx.lock()
                    .unwrap_or_else(PoisonError::into_inner)
            })
            .and_then(|mut clipboard| {
                clipboard
                    .set_image(ImageData {
                        width,
                        height,
                        bytes: Cow::Borrowed(&rgba),
                    })
                    .ok()
            })
            .is_some()
    }
}
