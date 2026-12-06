//! The synthesiser, which runs in the audio callback: it takes commands from
//! the game through a lock-free queue, starts each sound at its time on the
//! audio clock, and mixes them as `game_audio::mix` describes.
//!
//! Nothing here allocates, locks or waits once the synthesiser is made: the
//! sounds live in a fixed number of slots, the commands are plain values, and
//! the clock is an atomic counter of the frames played.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use game_audio::effects::JINGLE_VOLUME;
use game_audio::mix::{EFFECTS_REVERB_SEND, MASTER_VOLUME, MUSIC_REVERB_SEND, NOISE_SECONDS};
use game_audio::music::{FADE_IN_SECONDS, FADE_OUT_SECONDS};
use game_audio::samples::Sample;
use game_audio::{MusicEvent, mix::NoiseGenerator};
use rtrb::Consumer;

use crate::dsp::Noise;
use crate::master::{Compressor, Reverb, soft_limit};
use crate::param::Param;
use crate::recordings::Recordings;
use crate::voices::{Context, Playing};

/// The most sounds at once; more are not played. The busiest music (the march at
/// dusk, with the fanfare) needs about forty.
pub const VOICES: usize = 128;
/// The most runs of the music at once: the one playing, and those fading out.
const RUNS: usize = 4;

/// The audio clock: how many frames have been played, shared by the game and the callback.
#[derive(Debug)]
pub struct Clock {
    frames: AtomicU64,
    sample_rate: u32,
    /// While suspended, the callback plays silence and the clock stands still.
    suspended: AtomicBool,
}

impl Clock {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            frames: AtomicU64::new(0),
            sample_rate: sample_rate.max(1),
            suspended: AtomicBool::new(false),
        }
    }

    /// The time on the audio clock, in seconds.
    pub fn now(&self) -> f64 {
        self.frames.load(Ordering::Acquire) as f64 / f64::from(self.sample_rate)
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    pub fn set_suspended(&self, suspended: bool) {
        self.suspended.store(suspended, Ordering::Release);
    }

    pub fn is_suspended(&self) -> bool {
        self.suspended.load(Ordering::Acquire)
    }
}

/// The two buses, each with its own volume (the switches).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bus {
    Music,
    Effects,
}

/// What the game asks the synthesiser to do. Times are on the audio clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    /// Fades a bus to `volume`.
    BusVolume {
        bus: Bus,
        volume: f32,
        now: f64,
    },
    /// A run of the music starts, fading in: its notes play at the run's own volume.
    StartRun {
        run: u32,
        now: f64,
    },
    /// The run fades out, with its notes and drone.
    StopRun {
        run: u32,
        now: f64,
    },
    /// A note or drum stroke of a run of the music, or (without a run) of a tune on the effects bus.
    Play {
        event: MusicEvent,
        run: Option<u32>,
    },
    StartDrone {
        run: u32,
        drone: u32,
        time: f64,
        root: i32,
        dark: bool,
    },
    StopDrone {
        drone: u32,
        now: f64,
        time: f64,
    },
    /// A recording on the effects bus.
    Recording {
        sample: Sample,
        volume: f32,
        rate: f32,
        time: f64,
    },
    Footstep {
        sample: Sample,
        rate: f32,
        time: f64,
    },
    /// The purring loop, `offset` seconds into the recording, fading in to `volume`.
    StartPurr {
        purr: u32,
        offset: f64,
        volume: f32,
        now: f64,
    },
    FadePurr {
        purr: u32,
        volume: f32,
        now: f64,
    },
    StopPurr {
        purr: u32,
        now: f64,
    },
}

/// Where a sound goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Route {
    /// Into a run of the music (its slot, and the run, to tell when the slot was reused).
    Run {
        slot: usize,
        run: u32,
    },
    Effects,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Slot {
    playing: Playing,
    route: Route,
    /// Drones and purrs are found by this, to be faded later.
    id: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Run {
    id: u32,
    level: Param,
    /// When it has faded out completely.
    end: f64,
}

/// Makes the sound.
pub struct Synth {
    sample_rate: f64,
    clock: Arc<Clock>,
    commands: Consumer<Command>,
    slots: Vec<Option<Slot>>,
    runs: [Option<Run>; RUNS],
    music_bus: Param,
    effects_bus: Param,
    reverb: Reverb,
    compressor: Compressor,
    noise: Noise,
    recordings: Arc<Recordings>,
    /// Picks where in the noise a drum stroke starts, so that they don't all sound alike.
    random: NoiseGenerator,
}

impl Synth {
    pub fn new(
        clock: Arc<Clock>,
        commands: Consumer<Command>,
        recordings: Arc<Recordings>,
    ) -> Self {
        let sample_rate = f64::from(clock.sample_rate());
        Self {
            sample_rate,
            clock,
            commands,
            slots: vec![None; VOICES],
            runs: [None; RUNS],
            // The buses start silent; the switches fade them in.
            music_bus: Param::new(0.0),
            effects_bus: Param::new(0.0),
            reverb: Reverb::new(sample_rate),
            compressor: Compressor::new(sample_rate),
            noise: Noise::new(NOISE_SECONDS, sample_rate),
            recordings,
            random: NoiseGenerator::new(0x5eed),
        }
    }

    /// How many sounds are playing or waiting for their time.
    pub fn voices(&self) -> usize {
        self.slots.iter().flatten().count()
    }

    /// Fills `frames` frames, calling `write` with each (left and right). While the
    /// clock is suspended, the frames are silent and the clock stands still.
    pub fn render(&mut self, frames: usize, mut write: impl FnMut([f32; 2])) {
        while let Ok(command) = self.commands.pop() {
            self.obey(command);
        }
        if self.clock.is_suspended() {
            (0..frames).for_each(|_| write([0.0; 2]));
            return;
        }
        let start = self.clock.frames.load(Ordering::Acquire);
        for index in 0..frames {
            let time = (start + index as u64) as f64 / self.sample_rate;
            write(self.frame(time));
        }
        self.clock
            .frames
            .store(start + frames as u64, Ordering::Release);
    }

    fn frame(&mut self, time: f64) -> [f32; 2] {
        let mut run_levels = [0.0_f32; RUNS];
        for (level, run) in run_levels.iter_mut().zip(&mut self.runs) {
            if let Some(active) = run {
                *level = active.level.at(time);
                if time > active.end {
                    *run = None;
                }
            }
        }
        let context = Context {
            sample_rate: self.sample_rate,
            noise: &self.noise,
            recordings: &self.recordings,
        };
        let (mut music, mut effects) = (0.0_f32, 0.0_f32);
        for entry in &mut self.slots {
            let Some(slot) = entry else {
                continue;
            };
            if time >= slot.playing.end {
                *entry = None;
                continue;
            }
            if time < slot.playing.start {
                continue;
            }
            match slot.route {
                Route::Run { slot: index, run } => {
                    if self.runs[index].is_some_and(|active| active.id == run) {
                        music += slot.playing.next(time, &context) * run_levels[index];
                    } else {
                        *entry = None; // its run has faded out
                    }
                }
                Route::Effects => effects += slot.playing.next(time, &context),
            }
        }
        let music = music * self.music_bus.at(time);
        let effects = effects * self.effects_bus.at(time);
        let dry = music + effects;
        let wet = self
            .reverb
            .process(music * MUSIC_REVERB_SEND + effects * EFFECTS_REVERB_SEND);
        let mixed = wet.map(|wet| (dry + wet) * MASTER_VOLUME);
        let gain = self.compressor.gain(mixed[0].abs().max(mixed[1].abs()));
        mixed.map(|side| soft_limit(side * gain))
    }

    fn obey(&mut self, command: Command) {
        let rate = self.sample_rate;
        match command {
            Command::BusVolume { bus, volume, now } => {
                let param = match bus {
                    Bus::Music => &mut self.music_bus,
                    Bus::Effects => &mut self.effects_bus,
                };
                param.ramp_to(volume, now, game_audio::mix::BUS_RAMP_SECONDS);
            }
            Command::StartRun { run, now } => {
                // A free slot, or else the one that fades out soonest.
                let index = self
                    .runs
                    .iter()
                    .position(Option::is_none)
                    .or_else(|| {
                        (0..RUNS).min_by(|&a, &b| {
                            let end = |index: usize| self.runs[index].map_or(0.0, |run| run.end);
                            end(a).total_cmp(&end(b))
                        })
                    })
                    .unwrap_or(0);
                let mut level = Param::new(0.0);
                level.ramp_to(1.0, now, FADE_IN_SECONDS);
                self.runs[index] = Some(Run {
                    id: run,
                    level,
                    end: f64::INFINITY,
                });
            }
            Command::StopRun { run, now } => {
                if let Some(active) = self
                    .runs
                    .iter_mut()
                    .flatten()
                    .find(|active| active.id == run)
                {
                    active.level.ramp_to(0.0, now, FADE_OUT_SECONDS);
                    active.end = now + FADE_OUT_SECONDS;
                }
            }
            Command::Play { event, run } => {
                let offset = self.noise_offset();
                let playing = match event {
                    MusicEvent::Note {
                        time,
                        pitch,
                        duration,
                        voice,
                        velocity,
                    } => Playing::note(voice, time, pitch, duration, velocity as f32, rate, offset),
                    MusicEvent::Drum {
                        time,
                        drum,
                        velocity,
                    } => Playing::drum(drum, time, velocity as f32, rate, offset),
                    // The player turns these into drones.
                    MusicEvent::PieceStart { .. } => return,
                };
                match run {
                    Some(run) => self.start_in_run(playing, run, None),
                    None => {
                        let mut playing = playing;
                        playing.volume *= JINGLE_VOLUME;
                        self.start(playing, Route::Effects, None);
                    }
                }
            }
            Command::StartDrone {
                run,
                drone,
                time,
                root,
                dark,
            } => self.start_in_run(Playing::drone(time, root, dark, rate), run, Some(drone)),
            Command::StopDrone { drone, now, time } => {
                if let Some(slot) = self.find(drone) {
                    slot.playing.stop_drone(now, time);
                }
            }
            Command::Recording {
                sample,
                volume,
                rate: speed,
                time,
            } => {
                let playing =
                    Playing::recording(sample, &self.recordings, time, volume, speed, rate);
                self.start(playing, Route::Effects, None);
            }
            Command::Footstep {
                sample,
                rate: speed,
                time,
            } => {
                let playing = Playing::footstep(sample, &self.recordings, time, speed, rate);
                self.start(playing, Route::Effects, None);
            }
            Command::StartPurr {
                purr,
                offset,
                volume,
                now,
            } => {
                let playing = Playing::purr(&self.recordings, now, offset, volume, rate);
                self.start(playing, Route::Effects, Some(purr));
            }
            Command::FadePurr { purr, volume, now } => {
                if let Some(slot) = self.find(purr) {
                    slot.playing.fade_purr(Some(volume), now);
                }
            }
            Command::StopPurr { purr, now } => {
                if let Some(slot) = self.find(purr) {
                    slot.playing.fade_purr(None, now);
                }
            }
        }
    }

    fn noise_offset(&mut self) -> usize {
        (self.random.uniform() * self.noise.len() as f64) as usize
    }

    fn start_in_run(&mut self, playing: Playing, run: u32, id: Option<u32>) {
        if let Some(slot) = self
            .runs
            .iter()
            .position(|active| active.is_some_and(|active| active.id == run))
        {
            self.start(playing, Route::Run { slot, run }, id);
        }
    }

    fn start(&mut self, playing: Playing, route: Route, id: Option<u32>) {
        if let Some(free) = self.slots.iter_mut().find(|slot| slot.is_none()) {
            *free = Some(Slot { playing, route, id });
        }
    }

    fn find(&mut self, id: u32) -> Option<&mut Slot> {
        self.slots
            .iter_mut()
            .flatten()
            .find(|slot| slot.id == Some(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use game_audio::{Drum, Voice};
    use rtrb::RingBuffer;

    const RATE: u32 = 48_000;

    fn synth() -> (Synth, rtrb::Producer<Command>, Arc<Clock>) {
        let clock = Arc::new(Clock::new(RATE));
        let (producer, consumer) = RingBuffer::new(256);
        let synth = Synth::new(
            Arc::clone(&clock),
            consumer,
            Arc::new(Recordings::decode_all()),
        );
        (synth, producer, clock)
    }

    fn render(synth: &mut Synth, seconds: f64) -> Vec<[f32; 2]> {
        let mut frames = Vec::new();
        synth.render((seconds * f64::from(RATE)) as usize, |frame| {
            frames.push(frame)
        });
        frames
    }

    fn peak(frames: &[[f32; 2]]) -> f32 {
        frames.iter().fold(0.0, |peak, [left, right]| {
            peak.max(left.abs()).max(right.abs())
        })
    }

    fn switch_on(producer: &mut rtrb::Producer<Command>) {
        for bus in [Bus::Music, Bus::Effects] {
            let command = Command::BusVolume {
                bus,
                volume: 1.0,
                now: 0.0,
            };
            assert!(producer.push(command).is_ok());
        }
    }

    #[test]
    fn the_clock_runs_with_the_frames_and_stops_while_suspended() {
        let (mut synth, _, clock) = synth();
        assert_eq!(clock.now(), 0.0);
        render(&mut synth, 0.5);
        assert_eq!(clock.now(), 0.5);
        clock.set_suspended(true);
        assert_eq!(peak(&render(&mut synth, 0.5)), 0.0);
        assert_eq!(clock.now(), 0.5);
        clock.set_suspended(false);
        render(&mut synth, 0.25);
        assert_eq!(clock.now(), 0.75);
    }

    #[test]
    fn notes_start_at_their_time_and_end_by_themselves() {
        let (mut synth, mut producer, _) = synth();
        switch_on(&mut producer);
        for command in [
            Command::StartRun { run: 1, now: 0.0 },
            Command::Play {
                event: MusicEvent::Note {
                    time: 0.5,
                    pitch: 69,
                    duration: 0.3,
                    voice: Voice::Horn,
                    velocity: 1.0,
                },
                run: Some(1),
            },
        ] {
            assert!(producer.push(command).is_ok());
        }
        let frames = render(&mut synth, 0.49);
        assert_eq!(peak(&frames), 0.0, "nothing before its time");
        assert_eq!(synth.voices(), 1);
        let frames = render(&mut synth, 0.5);
        assert!(peak(&frames) > 0.05);
        render(&mut synth, 2.0);
        assert_eq!(synth.voices(), 0, "the note ended");
    }

    #[test]
    fn notes_of_a_run_that_is_not_playing_are_dropped() {
        let (mut synth, mut producer, _) = synth();
        let note = Command::Play {
            event: MusicEvent::Drum {
                time: 0.0,
                drum: Drum::Dum,
                velocity: 1.0,
            },
            run: Some(7),
        };
        assert!(producer.push(note).is_ok());
        render(&mut synth, 0.01);
        assert_eq!(synth.voices(), 0);
    }

    #[test]
    fn a_stopped_run_fades_out_with_its_drone() {
        let (mut synth, mut producer, _) = synth();
        switch_on(&mut producer);
        for command in [
            Command::StartRun { run: 1, now: 0.0 },
            Command::StartDrone {
                run: 1,
                drone: 2,
                time: 0.0,
                root: 45,
                dark: true,
            },
        ] {
            assert!(producer.push(command).is_ok());
        }
        let playing = render(&mut synth, 2.0);
        assert!(peak(&playing[48_000..]) > 0.01);
        assert!(producer.push(Command::StopRun { run: 1, now: 2.0 }).is_ok());
        assert!(
            producer
                .push(Command::StopDrone {
                    drone: 2,
                    now: 2.0,
                    time: 2.0
                })
                .is_ok()
        );
        render(&mut synth, 2.0);
        assert_eq!(synth.voices(), 0);
        let after = render(&mut synth, 0.5);
        assert!(peak(&after) < 1e-3, "only the reverb's tail");
    }

    #[test]
    fn effects_play_on_their_bus_and_the_switch_silences_them() {
        let (mut synth, mut producer, _) = synth();
        let meow = Command::Recording {
            sample: Sample::Meow2,
            volume: 0.7,
            rate: 1.0,
            time: 0.0,
        };
        assert!(producer.push(meow).is_ok());
        assert_eq!(peak(&render(&mut synth, 1.0)), 0.0, "switched off");
        switch_on(&mut producer);
        let meow = Command::Recording {
            sample: Sample::Meow2,
            volume: 0.7,
            rate: 1.0,
            time: 1.0,
        };
        assert!(producer.push(meow).is_ok());
        assert!(peak(&render(&mut synth, 1.0)) > 0.05);
    }

    #[test]
    fn the_purr_fades_and_stops() {
        let (mut synth, mut producer, _) = synth();
        switch_on(&mut producer);
        let start = Command::StartPurr {
            purr: 3,
            offset: 1.0,
            volume: 0.5,
            now: 0.0,
        };
        assert!(producer.push(start).is_ok());
        let loud = peak(&render(&mut synth, 1.0)[24_000..]);
        assert!(
            producer
                .push(Command::FadePurr {
                    purr: 3,
                    volume: 0.1,
                    now: 1.0
                })
                .is_ok()
        );
        let quiet = peak(&render(&mut synth, 1.0)[24_000..]);
        assert!(quiet < loud * 0.5, "{quiet} < {loud}");
        assert!(
            producer
                .push(Command::StopPurr { purr: 3, now: 2.0 })
                .is_ok()
        );
        render(&mut synth, 1.0);
        assert_eq!(synth.voices(), 0);
    }

    #[test]
    fn a_tune_plays_on_the_effects_bus() {
        let (mut synth, mut producer, _) = synth();
        switch_on(&mut producer);
        let note = Command::Play {
            event: MusicEvent::Note {
                time: 0.0,
                pitch: 60,
                duration: 0.5,
                voice: Voice::Oud,
                velocity: 1.0,
            },
            run: None,
        };
        assert!(producer.push(note).is_ok());
        let footstep = Command::Footstep {
            sample: Sample::StepWood3,
            rate: 1.0,
            time: 0.0,
        };
        assert!(producer.push(footstep).is_ok());
        assert_eq!(render(&mut synth, 0.001).len(), 48);
        assert_eq!(synth.voices(), 2);
        assert!(peak(&render(&mut synth, 0.5)) > 0.01);
    }

    #[test]
    fn many_sounds_at_once_never_clip() {
        let (mut synth, mut producer, _) = synth();
        switch_on(&mut producer);
        assert!(
            producer
                .push(Command::StartRun { run: 1, now: 0.0 })
                .is_ok()
        );
        for index in 0..200 {
            let event = MusicEvent::Note {
                time: f64::from(index % 10) * 0.01,
                pitch: 48 + index % 24,
                duration: 1.0,
                voice: [Voice::Oud, Voice::Ney, Voice::Horn][index as usize % 3],
                velocity: 1.0,
            };
            let _ = producer.push(Command::Play {
                event,
                run: Some(1),
            });
            if index % 10 == 0 {
                synth.render(1, |_| {});
            }
        }
        assert_eq!(synth.voices(), VOICES, "the rest is not played");
        let frames = render(&mut synth, 1.5);
        let loudest = peak(&frames);
        assert!(loudest > 0.5 && loudest < 1.0, "{loudest}");
        assert!(frames.iter().flatten().all(|sample| sample.is_finite()));
    }
}
