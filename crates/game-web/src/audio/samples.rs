//! The recordings in `assets/audio/` (see its `README.md`), which the site
//! serves from `audio/`.

/// A recording.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sample {
    Meow1,
    Meow2,
    Meow3,
    Meow4,
    Meow5,
    Meow6,
    PurrLoop,
    StepWood1,
    StepWood2,
    StepWood3,
    StepWood4,
    StepWood5,
    LadderCreak1,
    LadderCreak2,
    LadderCreak3,
    LadderKnock1,
    LadderKnock2,
    LadderSetDown,
}

/// Recordings of the same kind, one of which is picked at random.
pub const MEOWS: [Sample; 6] = [
    Sample::Meow1,
    Sample::Meow2,
    Sample::Meow3,
    Sample::Meow4,
    Sample::Meow5,
    Sample::Meow6,
];
pub const FOOTSTEPS: [Sample; 5] = [
    Sample::StepWood1,
    Sample::StepWood2,
    Sample::StepWood3,
    Sample::StepWood4,
    Sample::StepWood5,
];
pub const CREAKS: [Sample; 3] = [
    Sample::LadderCreak1,
    Sample::LadderCreak2,
    Sample::LadderCreak3,
];
pub const KNOCKS: [Sample; 2] = [Sample::LadderKnock1, Sample::LadderKnock2];

/// Length of the purr's loop: 459,264 samples at 44.1 kHz.
pub const PURR_LOOP_SECONDS: f64 = 10.414_15;
/// The MP3 encoder's delay at the start of the purr, if the browser does not remove it.
pub const PURR_ENCODER_DELAY_SECONDS: f64 = 1105.0 / 44_100.0;

impl Sample {
    pub const ALL: [Self; 18] = [
        Self::Meow1,
        Self::Meow2,
        Self::Meow3,
        Self::Meow4,
        Self::Meow5,
        Self::Meow6,
        Self::PurrLoop,
        Self::StepWood1,
        Self::StepWood2,
        Self::StepWood3,
        Self::StepWood4,
        Self::StepWood5,
        Self::LadderCreak1,
        Self::LadderCreak2,
        Self::LadderCreak3,
        Self::LadderKnock1,
        Self::LadderKnock2,
        Self::LadderSetDown,
    ];

    /// The file's name, without the directory and extension.
    pub fn name(self) -> &'static str {
        match self {
            Self::Meow1 => "meow-1",
            Self::Meow2 => "meow-2",
            Self::Meow3 => "meow-3",
            Self::Meow4 => "meow-4",
            Self::Meow5 => "meow-5",
            Self::Meow6 => "meow-6",
            Self::PurrLoop => "purr-loop",
            Self::StepWood1 => "step-wood-1",
            Self::StepWood2 => "step-wood-2",
            Self::StepWood3 => "step-wood-3",
            Self::StepWood4 => "step-wood-4",
            Self::StepWood5 => "step-wood-5",
            Self::LadderCreak1 => "ladder-creak-1",
            Self::LadderCreak2 => "ladder-creak-2",
            Self::LadderCreak3 => "ladder-creak-3",
            Self::LadderKnock1 => "ladder-knock-1",
            Self::LadderKnock2 => "ladder-knock-2",
            Self::LadderSetDown => "ladder-set-down",
        }
    }

    /// Where the site serves the file.
    pub fn url(self) -> String {
        format!("audio/{}.mp3", self.name())
    }

    pub fn index(self) -> usize {
        self as usize
    }
}

/// Where the purr's loop starts in a decoded buffer of `duration` seconds: after the
/// encoder delay, if the browser left it in (the buffer is then longer than the loop).
pub fn purr_loop_start(duration: f64) -> f64 {
    let extra = duration - PURR_LOOP_SECONDS;
    if extra > 1e-3 {
        PURR_ENCODER_DELAY_SECONDS.min(extra)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sample_is_listed_once_in_order() {
        for (index, sample) in Sample::ALL.iter().enumerate() {
            assert_eq!(sample.index(), index);
        }
        assert_eq!(Sample::LadderSetDown.url(), "audio/ladder-set-down.mp3");
    }

    #[test]
    fn the_purr_loops_after_the_encoder_delay() {
        assert_eq!(purr_loop_start(PURR_LOOP_SECONDS), 0.0, "delay removed");
        let with_delay = PURR_LOOP_SECONDS + PURR_ENCODER_DELAY_SECONDS + 0.02;
        assert_eq!(purr_loop_start(with_delay), PURR_ENCODER_DELAY_SECONDS);
        assert!((purr_loop_start(PURR_LOOP_SECONDS + 0.01) - 0.01).abs() < 1e-9);
    }
}
