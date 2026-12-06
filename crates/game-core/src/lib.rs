//! Game logic of Anubis MUST Paint the Wall.
//!
//! Everything that decides what happens in the game lives here, without any
//! browser dependency, so it can be tested with plain `cargo test`. The
//! browser layer (`game-web`) feeds it input and draws its state. See
//! `docs/adr/0001-rust-wasm.md`.

/// Width of the game's view, in view units; the browser scales it to the screen.
pub const VIEW_WIDTH: f64 = 800.0;
/// Height of the game's view, in view units.
pub const VIEW_HEIGHT: f64 = 450.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_is_16_by_9() {
        assert!((VIEW_WIDTH / VIEW_HEIGHT - 16.0 / 9.0).abs() < 1e-9);
    }
}
