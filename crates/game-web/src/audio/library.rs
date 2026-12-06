//! Loading the recordings and the melodies, once the audio context exists: each
//! file is fetched and decoded in the background, and can be played as soon as it
//! has arrived. A file that fails to load (e.g. offline before it was cached)
//! simply stays silent.

use std::cell::RefCell;
use std::rc::Rc;

use game_audio::samples::Sample;
use game_audio::{Piece, Score, Scores};
use js_sys::Promise;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{AudioBuffer, AudioContext, Response, Window};

/// The recordings and melodies loaded so far.
#[derive(Clone, Default)]
pub struct Library {
    samples: Rc<RefCell<Vec<Option<AudioBuffer>>>>,
    scores: Rc<RefCell<Scores>>,
}

impl Library {
    /// Starts loading every recording and melody.
    pub fn load(window: &Window, context: &AudioContext) -> Self {
        let library = Self {
            samples: Rc::new(RefCell::new(vec![None; Sample::ALL.len()])),
            scores: Rc::default(),
        };
        for sample in Sample::ALL {
            let samples = Rc::clone(&library.samples);
            let context = context.clone();
            fetch(window, &sample.url(), move |response| {
                let Ok(data) = response.array_buffer() else {
                    return;
                };
                when_resolved(&data, move |data| {
                    let Ok(decoded) = context.decode_audio_data(data.unchecked_ref()) else {
                        return;
                    };
                    when_resolved(&decoded, move |buffer| {
                        samples.borrow_mut()[sample.index()] = Some(buffer.unchecked_into());
                    });
                });
            });
        }
        for piece in Piece::ALL {
            let scores = Rc::clone(&library.scores);
            fetch(window, &piece.url(), move |response| {
                let Ok(text) = response.text() else {
                    return;
                };
                when_resolved(&text, move |text| {
                    scores.borrow_mut()[piece.index()] =
                        text.as_string().and_then(|text| Score::from_json(&text));
                });
            });
        }
        library
    }

    pub fn sample(&self, sample: Sample) -> Option<AudioBuffer> {
        self.samples.borrow()[sample.index()].clone()
    }

    /// Runs `f` with the melodies loaded so far.
    pub fn with_scores<R>(&self, f: impl FnOnce(&Scores) -> R) -> R {
        f(&self.scores.borrow())
    }

    /// How many recordings and melodies have arrived, for the debug API.
    pub fn loaded(&self) -> (usize, usize) {
        let samples = self.samples.borrow().iter().flatten().count();
        let scores = self.scores.borrow().iter().flatten().count();
        (samples, scores)
    }
}

/// Fetches `url` and calls `on_response` with a successful response.
fn fetch(window: &Window, url: &str, on_response: impl FnOnce(Response) + 'static) {
    when_resolved(&window.fetch_with_str(url), move |response| {
        let response: Response = response.unchecked_into();
        if response.ok() {
            on_response(response);
        }
    });
}

/// Calls `f` with the value of `promise` once it is fulfilled; a rejection is ignored.
fn when_resolved(promise: &Promise, f: impl FnOnce(JsValue) + 'static) {
    let mut f = Some(f);
    let on_fulfilled = Closure::<dyn FnMut(JsValue)>::new(move |value| {
        if let Some(f) = f.take() {
            f(value);
        }
    });
    let on_rejected = Closure::<dyn FnMut(JsValue)>::new(|_| {});
    let _ = promise.then2(&on_fulfilled, &on_rejected);
    // Each is called at most once; the few closures of loading are kept for the page's life.
    on_fulfilled.forget();
    on_rejected.forget();
}
