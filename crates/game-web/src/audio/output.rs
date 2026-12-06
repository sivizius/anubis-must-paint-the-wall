//! The Web Audio graph of `game_audio::mix`: one `AudioContext`, a bus for the
//! music and one for the sound effects, a reverb (a convolver) for both, and a
//! compressor.

use game_audio::mix::{
    BUS_RAMP_SECONDS, EFFECTS_REVERB_SEND, MASTER_VOLUME, MUSIC_REVERB_SEND, NOISE_SECONDS,
    NoiseGenerator, REVERB_DECAY_SECONDS, REVERB_SECONDS,
};
use js_sys::Reflect;
use wasm_bindgen::prelude::*;
use web_sys::{
    AudioBuffer, AudioBufferSourceNode, AudioContext, AudioContextState, AudioNode, AudioParam,
    BiquadFilterNode, BiquadFilterType, GainNode, OscillatorNode, OscillatorType, Window,
};

/// The audio context and the fixed part of the graph.
pub struct AudioOutput {
    pub context: AudioContext,
    pub music: GainNode,
    pub effects: GainNode,
    pub noise: AudioBuffer,
}

impl AudioOutput {
    /// Creates the context (only allowed on a user gesture, or it starts suspended) and the graph.
    pub fn new() -> Result<Self, JsValue> {
        let context = AudioContext::new()?;
        let master = context.create_gain()?;
        master.gain().set_value(MASTER_VOLUME);
        let compressor = context.create_dynamics_compressor()?;
        master.connect_with_audio_node(&compressor)?;
        compressor.connect_with_audio_node(&context.destination())?;

        let reverb = context.create_convolver()?;
        reverb.set_buffer(Some(&decaying_noise(
            &context,
            2,
            REVERB_SECONDS,
            REVERB_DECAY_SECONDS,
        )?));
        reverb.connect_with_audio_node(&master)?;

        let music = context.create_gain()?;
        let effects = context.create_gain()?;
        for (bus, send) in [(&music, MUSIC_REVERB_SEND), (&effects, EFFECTS_REVERB_SEND)] {
            bus.gain().set_value(0.0);
            bus.connect_with_audio_node(&master)?;
            let send_gain = context.create_gain()?;
            send_gain.gain().set_value(send);
            bus.connect_with_audio_node(&send_gain)?;
            send_gain.connect_with_audio_node(&reverb)?;
        }
        let noise = decaying_noise(&context, 1, NOISE_SECONDS, f64::INFINITY)?;
        Ok(Self {
            context,
            music,
            effects,
            noise,
        })
    }

    /// The audio clock, in seconds.
    pub fn now(&self) -> f64 {
        self.context.current_time()
    }

    pub fn is_running(&self) -> bool {
        self.context.state() == AudioContextState::Running
    }

    pub fn state_name(&self) -> &'static str {
        match self.context.state() {
            AudioContextState::Running => "running",
            AudioContextState::Suspended => "suspended",
            AudioContextState::Closed => "closed",
            _ => "unknown",
        }
    }

    pub fn resume(&self) {
        if self.context.state() == AudioContextState::Suspended {
            let _ = self.context.resume();
        }
    }

    pub fn suspend(&self) {
        if self.is_running() {
            let _ = self.context.suspend();
        }
    }

    /// Fades a bus to `volume`.
    pub fn set_bus_volume(&self, bus: &GainNode, volume: f32) {
        ramp_to(&bus.gain(), volume, self.now(), BUS_RAMP_SECONDS);
    }

    // ---- Building blocks for sounds ----

    pub fn gain(&self, level: f32, destination: &AudioNode) -> Result<GainNode, JsValue> {
        let gain = self.context.create_gain()?;
        gain.gain().set_value(level);
        gain.connect_with_audio_node(destination)?;
        Ok(gain)
    }

    pub fn filter(
        &self,
        kind: BiquadFilterType,
        frequency: f32,
        q: f32,
        destination: &AudioNode,
    ) -> Result<BiquadFilterNode, JsValue> {
        let filter = self.context.create_biquad_filter()?;
        filter.set_type(kind);
        filter.frequency().set_value(frequency);
        filter.q().set_value(q);
        filter.connect_with_audio_node(destination)?;
        Ok(filter)
    }

    /// An oscillator, playing from `start` until `stop`.
    pub fn oscillator(
        &self,
        kind: OscillatorType,
        frequency: f64,
        destination: &AudioNode,
        start: f64,
        stop: f64,
    ) -> Result<OscillatorNode, JsValue> {
        let oscillator = self.context.create_oscillator()?;
        oscillator.set_type(kind);
        oscillator.frequency().set_value(frequency as f32);
        oscillator.connect_with_audio_node(destination)?;
        oscillator.start_with_when(start)?;
        oscillator.stop_with_when(stop)?;
        Ok(oscillator)
    }

    /// A recording, not yet started.
    pub fn buffer_source(
        &self,
        buffer: &AudioBuffer,
        destination: &AudioNode,
    ) -> Result<AudioBufferSourceNode, JsValue> {
        let source = self.context.create_buffer_source()?;
        source.set_buffer(Some(buffer));
        source.connect_with_audio_node(destination)?;
        Ok(source)
    }

    /// A burst of the noise, from `start` for `length` seconds.
    pub fn noise(&self, destination: &AudioNode, start: f64, length: f64) -> Result<(), JsValue> {
        let source = self.buffer_source(&self.noise, destination)?;
        // A random offset, so that drum strokes don't all sound the same.
        let offset = js_sys::Math::random() * (NOISE_SECONDS - length).max(0.0);
        source.start_with_when_and_grain_offset_and_grain_duration(start, offset, length)
    }
}

/// Fades `param` from its current value to `value` over `seconds`, starting at `now`.
pub fn ramp_to(param: &AudioParam, value: f32, now: f64, seconds: f64) {
    let _ = param.cancel_scheduled_values(now);
    let _ = param.set_value_at_time(param.value(), now);
    let _ = param.linear_ramp_to_value_at_time(value, now + seconds);
}

/// An envelope on `param`: silent until `start`, up to `peak` in `attack` seconds, then
/// decaying towards silence with time constant `decay`.
pub fn pluck_envelope(param: &AudioParam, start: f64, peak: f32, attack: f64, decay: f64) {
    let _ = param.set_value_at_time(0.0, start);
    let _ = param.linear_ramp_to_value_at_time(peak, start + attack);
    let _ = param.set_target_at_time(0.0, start + attack, decay);
}

/// An envelope on `param`: up to `level` in `attack` seconds from `start`, held until `end`,
/// then down to silence in `release` seconds.
pub fn held_envelope(
    param: &AudioParam,
    start: f64,
    end: f64,
    level: f32,
    attack: f64,
    release: f64,
) {
    let attack_end = start + attack.min((end - start) * 0.5);
    let _ = param.set_value_at_time(0.0, start);
    let _ = param.linear_ramp_to_value_at_time(level, attack_end);
    let _ = param.set_value_at_time(level, end.max(attack_end));
    let _ = param.linear_ramp_to_value_at_time(0.0, end.max(attack_end) + release);
}

/// Noise of `seconds`, fading with time constant `decay` (`INFINITY` for steady noise).
fn decaying_noise(
    context: &AudioContext,
    channels: u32,
    seconds: f64,
    decay: f64,
) -> Result<AudioBuffer, JsValue> {
    let rate = context.sample_rate();
    let length = (seconds * f64::from(rate)) as u32;
    let buffer = context.create_buffer(channels, length, rate)?;
    let mut random = NoiseGenerator::new(u64::from(channels) * 0x9e37_79b9);
    for channel in 0..channels {
        let samples: Vec<f32> = (0..length)
            .map(|index| {
                let time = f64::from(index) / f64::from(rate);
                (random.next() * (-time / decay).exp()) as f32
            })
            .collect();
        buffer.copy_to_channel(&samples, channel as i32)?;
    }
    Ok(buffer)
}

/// Asks iOS to treat the game's sound like other ambient sounds, so that the
/// phone's mute switch silences it (`navigator.audioSession`, Safari 16.4 and later).
pub fn respect_the_mute_switch(window: &Window) {
    let navigator = window.navigator();
    if let Ok(session) = Reflect::get(&navigator, &"audioSession".into())
        && session.is_object()
    {
        let _ = Reflect::set(&session, &"type".into(), &"ambient".into());
    }
}
