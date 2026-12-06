//! Remembers the paint selection in `localStorage`, with the same key and JSON
//! as the JavaScript version, if the browser allows storage.

use game_core::PaintSelection;
use web_sys::{Storage, Window};

/// Where the selection is stored.
pub const PAINT_STORAGE_KEY: &str = "anubis-must-paint-the-wall.paint";

/// The browser's storage, if it allows any.
pub struct PaintStorage {
    storage: Option<Storage>,
}

impl PaintStorage {
    pub fn open(window: &Window) -> Self {
        Self {
            // Throws when storage is disabled, e.g. for files or by privacy settings.
            storage: window.local_storage().ok().flatten(),
        }
    }

    /// The saved selection; whatever is missing or invalid keeps its default.
    pub fn load(&self) -> PaintSelection {
        self.storage
            .as_ref()
            .and_then(|storage| storage.get_item(PAINT_STORAGE_KEY).ok().flatten())
            .map_or_else(PaintSelection::default, |saved| {
                PaintSelection::from_json(&saved)
            })
    }

    pub fn save(&self, selection: &PaintSelection) {
        if let Some(storage) = &self.storage {
            // Storage may be full or disabled; the selection just isn't remembered.
            let _ = storage.set_item(PAINT_STORAGE_KEY, &selection.to_json());
        }
    }
}
