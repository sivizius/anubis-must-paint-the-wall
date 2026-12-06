//! Media controls for the music (#38), with the Media Session API: phones and
//! desktops show the melody playing, with the game's icon, and their media keys
//! and lock screens switch the music on (play) and off (pause). The game itself
//! goes on either way.

use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::*;
use web_sys::Window;

use super::score::Piece;
use crate::app::with_app;
use crate::js::{call_method, construct, object_member, plain_object, set_member};

/// The album the melodies are shown in.
const ALBUM: &str = "Anubis MUST Paint the Wall";
/// The game's icons, for the artwork: (path, size, type).
const ARTWORK: [(&str, &str, &str); 2] = [
    ("icons/icon-192.png", "192x192", "image/png"),
    ("icons/icon-512.png", "512x512", "image/png"),
];
const PLAYING: &str = "playing";
const PAUSED: &str = "paused";

/// What the media controls show; nothing where the browser has none.
pub struct MediaSession {
    /// `navigator.mediaSession`.
    session: Option<JsValue>,
    /// The constructor `MediaMetadata`.
    metadata: Option<JsValue>,
    shown_piece: Option<Piece>,
    shown_state: Option<&'static str>,
}

impl MediaSession {
    /// Finds the media session, and lets its play and pause actions switch the music.
    pub fn new(window: &Window) -> Self {
        let session = object_member(&window.navigator(), "mediaSession");
        if let Some(session) = &session {
            set_action_handler(session, "play", true);
            set_action_handler(session, "pause", false);
        }
        Self {
            session,
            metadata: object_member(window, "MediaMetadata"),
            shown_piece: None,
            shown_state: None,
        }
    }

    /// Shows `piece` (the melody playing, or the last one), and whether music is playing now.
    pub fn show(&mut self, piece: Option<Piece>, playing: bool) {
        let Some(session) = &self.session else {
            return;
        };
        if piece != self.shown_piece
            && let Some(piece) = piece
            && let Some(metadata) = self.metadata_of(piece)
        {
            set_member(session, "metadata", &metadata);
            self.shown_piece = Some(piece);
        }
        // Without a melody, there is nothing to play or pause yet.
        if self.shown_piece.is_some() {
            let state = if playing { PLAYING } else { PAUSED };
            if self.shown_state != Some(state) {
                set_member(session, "playbackState", &JsValue::from_str(state));
                self.shown_state = Some(state);
            }
        }
    }

    /// `new MediaMetadata({ title, artist, album, artwork })` for `piece`.
    fn metadata_of(&self, piece: Piece) -> Option<JsValue> {
        let artwork: js_sys::Array = ARTWORK
            .iter()
            .map(|(src, sizes, kind)| {
                plain_object(&[
                    ("src", JsValue::from_str(src)),
                    ("sizes", JsValue::from_str(sizes)),
                    ("type", JsValue::from_str(kind)),
                ])
            })
            .collect();
        let init = plain_object(&[
            ("title", JsValue::from_str(piece.title())),
            ("artist", JsValue::from_str(piece.composer())),
            ("album", JsValue::from_str(ALBUM)),
            ("artwork", artwork.into()),
        ]);
        let constructor = self.metadata.as_ref()?;
        construct(constructor, &[init])
    }
}

/// Lets the media session's `action` switch the music on or off; browsers
/// that don't know the action throw, which is ignored.
fn set_action_handler(session: &JsValue, action: &str, music_on: bool) {
    let handler = Closure::<dyn Fn()>::new(move || {
        with_app(|app| app.audio.set_music(music_on));
    });
    call_method(
        session,
        "setActionHandler",
        &[JsValue::from_str(action), handler.as_ref().clone()],
    );
    handler.forget();
}
