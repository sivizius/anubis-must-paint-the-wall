//! Sound of Anubis MUST Paint the Wall, without any platform: everything that
//! decides *what* plays and *when*, shared by the browser's player (Web Audio,
//! in `game-web`) and the native one (`game-audio-native`).
//!
//! - [`score`]: the transcribed melodies, read from `assets/music/`;
//! - [`arrangement`]: which melody plays when, on which instruments, with which
//!   drum pattern (the Lane songs by day, *Aida* from sunset);
//! - [`music`]: scheduling the arrangement a little ahead on the audio clock;
//! - [`jingles`]: the tunes at the end of the day;
//! - [`cues`]: the sound effects of the core's events and Anubis' steps;
//! - [`effects`]: which recording a cue plays, how loud and how fast;
//! - [`purr`]: the purring loop; [`samples`]: the recordings in `assets/audio/`;
//! - [`instruments`] and [`mix`]: the numbers the synthesised sound is made of;
//! - [`switches`]: how the music and effects switches are remembered.
//!
//! The players only carry the decisions out, and everything here is tested
//! without a sound card.

pub mod arrangement;
pub mod cues;
pub mod effects;
pub mod instruments;
pub mod jingles;
pub mod json;
pub mod mix;
pub mod music;
pub mod purr;
pub mod samples;
pub mod score;
pub mod switches;

use game_core::Game;

pub use arrangement::{Drum, MusicEvent, Scores, Section, Voice};
pub use cues::{Cue, CueTracker, purr_level};
pub use score::{Piece, Score, frequency};

/// How loud the cat should purr now (0 to 1): never with the effects switched off.
pub fn wanted_purr(effects_on: bool, game: &Game) -> f64 {
    if effects_on {
        purr_level(game.player(), game.is_over())
    } else {
        0.0
    }
}

/// Whether music should play now: switched on, and the game not over (its tune plays instead).
pub fn music_wanted(music_on: bool, game: &Game) -> bool {
    music_on && !game.is_over()
}

/// The part of the day the music plays now.
pub fn section_of(game: &Game) -> Section {
    Section::at(game.day_progress())
}

/// Whether every melody has arrived: the music only starts then, so that the
/// playlist doesn't skip songs that are still loading.
pub fn all_loaded(scores: &Scores) -> bool {
    scores.iter().all(Option::is_some)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_switches_silence_music_and_purr() {
        let game = Game::new(1);
        assert!(music_wanted(true, &game));
        assert!(!music_wanted(false, &game));
        assert_eq!(wanted_purr(true, &game), 0.0, "not carrying the cat");
        assert_eq!(wanted_purr(false, &game), 0.0);
        assert_eq!(section_of(&game), Section::Day);
    }

    #[test]
    fn the_music_waits_for_every_melody() {
        let mut scores = Piece::built_in_scores();
        assert!(all_loaded(&scores));
        scores[2] = None;
        assert!(!all_loaded(&scores));
    }
}
