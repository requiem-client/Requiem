use std::{
    borrow::Cow,
    path,
    sync::{
        LazyLock,
        Mutex,
        PoisonError,
    },
};

use arboard::Clipboard;

static CB: LazyLock<Option<Mutex<Clipboard>>> =
    LazyLock::new(|| match Clipboard::new() {
        Ok(cb) => Some(Mutex::new(cb)),
        Err(e) => {
            log::error!("Failed to initialize clipboard: {e}");
            None
        }
    });

#[must_use]
pub fn get_text() -> Option<String> {
    CB.as_ref()?
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get_text()
        .ok()
}

pub fn set_text(text: impl Into<String>) -> bool {
    CB.as_ref()
        .map(|mutex| {
            mutex
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
        })
        .and_then(|mut clipboard| clipboard.set_text(text.into()).ok())
        .is_some()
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
    rgba: Vec<u8>,
) -> bool {
    CB.as_ref()
        .map(|mtx| {
            mtx.lock()
                .unwrap_or_else(PoisonError::into_inner)
        })
        .and_then(|mut clipboard| {
            clipboard
                .set_image(arboard::ImageData {
                    width,
                    height,
                    bytes: Cow::Owned(rgba),
                })
                .ok()
        })
        .is_some()
}
