use crate::models::{AudioCleanupConfig, DspParams};
use nnnoiseless::DenoiseState;
use std::f32::consts::PI;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

/// Lock-free atomic snapshot of global acoustic cleanup settings (RNNoise + Anti-Echo + Compressor).
pub struct AtomicCleanupConfig {
    noise_suppression: AtomicBool,
    noise_suppression_mix: AtomicU32,
    echo_suppression: AtomicBool,
    echo_suppression_strength: AtomicU32,
    vocal_compressor: AtomicBool,
}

impl AtomicCleanupConfig {
    pub fn new(c: AudioCleanupConfig) -> Self {
        Self {
            noise_suppression: AtomicBool::new(c.noise_suppression),
            noise_suppression_mix: AtomicU32::new(c.noise_suppression_mix.to_bits()),
            echo_suppression: AtomicBool::new(c.echo_suppression),
            echo_suppression_strength: AtomicU32::new(c.echo_suppression_strength.to_bits()),
            vocal_compressor: AtomicBool::new(c.vocal_compressor),
        }
    }

    pub fn store(&self, c: AudioCleanupConfig) {
        self.noise_suppression
            .store(c.noise_suppression, Ordering::Relaxed);
        self.noise_suppression_mix.store(
            c.noise_suppression_mix.clamp(0.0, 1.0).to_bits(),
            Ordering::Relaxed,
        );
        self.echo_suppression
            .store(c.echo_suppression, Ordering::Relaxed);
        self.echo_suppression_strength.store(
            c.echo_suppression_strength.clamp(0.0, 1.0).to_bits(),
            Ordering::Relaxed,
        );
        self.vocal_compressor
            .store(c.vocal_compressor, Ordering::Relaxed);
    }

    #[inline]
    pub fn load(&self) -> AudioCleanupConfig {
        AudioCleanupConfig {
            noise_suppression: self.noise_suppression.load(Ordering::Relaxed),
            noise_suppression_mix: f32::from_bits(
                self.noise_suppression_mix.load(Ordering::Relaxed),
            ),
            echo_suppression: self.echo_suppression.load(Ordering::Relaxed),
            echo_suppression_strength: f32::from_bits(
                self.echo_suppression_strength.load(Ordering::Relaxed),
            ),
            vocal_compressor: self.vocal_compressor.load(Ordering::Relaxed),
        }
    }
}

/// Real-time zero-allocation neural noise suppression powered by RNNoise (`nnnoiseless`).
/// Processes 10 ms frames (480 samples at 48 kHz) and exposes neural Voice Activity Detection (VAD).
pub struct NeuralDenoiser {
    state: Box<DenoiseState<'static>>,
    in_buf: [f32; DenoiseState::FRAME_SIZE],
    out_buf: [f32; DenoiseState::FRAME_SIZE],
    pos: usize,
    vad_prob: f32,
}

impl NeuralDenoiser {
    pub fn new() -> Self {
        Self {
            state: DenoiseState::new(),
            in_buf: [0.0; DenoiseState::FRAME_SIZE],
            out_buf: [0.0; DenoiseState::FRAME_SIZE],
            pos: 0,
            vad_prob: 0.0,
        }
    }

    #[inline]
    pub fn process_sample(&mut self, x: f32, enabled: bool, mix: f32) -> (f32, f32) {
        if !enabled || mix <= 0.005 {
            return (x, 1.0);
        }
        // RNNoise expects PCM amplitude scaled to signed 16-bit range [-32768, 32767].
        self.in_buf[self.pos] = x * 32768.0;
        let denoised = self.out_buf[self.pos] / 32768.0;
        self.pos += 1;
        if self.pos >= DenoiseState::FRAME_SIZE {
            let mut next_out = [0.0_f32; DenoiseState::FRAME_SIZE];
            self.vad_prob = self.state.process_frame(&mut next_out, &self.in_buf);
            self.out_buf = next_out;
            self.pos = 0;
        }
        let wet = mix.clamp(0.0, 1.0);
        (x * (1.0 - wet) + denoised * wet, self.vad_prob)
    }
}

/// Adaptive acoustic echo / laptop-speaker feedback suppressor + room-echo tail attenuator.
/// shortcut: envelope + neural VAD acoustic suppression prevents speaker howling and room tail echo;
/// full linear AEC (WebRTC AEC3) would be needed for simultaneous double-talk on loud laptop speakers.
pub struct EchoGuard {
    ref_env: f32,
    mic_env: f32,
    gain: f32,
    attack_c: f32,
    release_c: f32,
    env_c: f32,
}

impl EchoGuard {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            ref_env: 0.0,
            mic_env: 0.0,
            gain: 1.0,
            attack_c: (-1.0 / (0.004 * sample_rate)).exp(),
            release_c: (-1.0 / (0.085 * sample_rate)).exp(),
            env_c: (-1.0 / (0.025 * sample_rate)).exp(),
        }
    }

    #[inline]
    pub fn process(&mut self, x: f32, speaker_ref: f32, vad_prob: f32, strength: f32) -> f32 {
        self.ref_env = self.env_c * self.ref_env + (1.0 - self.env_c) * speaker_ref.abs();
        self.mic_env = self.env_c * self.mic_env + (1.0 - self.env_c) * x.abs();

        if strength <= 0.005 {
            self.gain = 1.0;
            return x;
        }

        let mut target = 1.0_f32;
        // 1. Acoustic speaker bleed / feedback guard: when speaker output dominates mic energy.
        let bleed_thresh = self.ref_env * (0.25 + strength * 0.85);
        if self.ref_env > 0.015 && self.mic_env < bleed_thresh {
            let ratio = (self.mic_env / bleed_thresh.max(1e-5)).clamp(0.0, 1.0);
            let min_floor = (1.0 - strength * 0.94).max(0.03);
            target = target.min(min_floor + (ratio * ratio) * (1.0 - min_floor));
        }

        // 2. Room-echo tail suppression: gently tighten non-speech tails when neural VAD drops.
        if vad_prob < 0.35 {
            let vad_scale = (vad_prob / 0.35).clamp(0.0, 1.0);
            let tail_floor = (1.0 - strength * 0.85).max(0.08);
            target = target.min(tail_floor + vad_scale * (1.0 - tail_floor));
        }

        let coeff = if target < self.gain {
            self.attack_c
        } else {
            self.release_c
        };
        self.gain = coeff * self.gain + (1.0 - coeff) * target;
        x * self.gain
    }
}

/// Smooth studio RMS vocal compressor for consistent speech loudness in calls.
pub struct VocalCompressor {
    env: f32,
    attack_c: f32,
    release_c: f32,
}

impl VocalCompressor {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            env: 0.0,
            attack_c: (-1.0 / (0.008 * sample_rate)).exp(),
            release_c: (-1.0 / (0.110 * sample_rate)).exp(),
        }
    }

    #[inline]
    pub fn process(&mut self, x: f32, enabled: bool) -> f32 {
        if !enabled {
            return x;
        }
        let abs_x = x.abs();
        let coeff = if abs_x > self.env {
            self.attack_c
        } else {
            self.release_c
        };
        self.env = coeff * self.env + (1.0 - coeff) * abs_x;

        let thresh = 0.14_f32; // ~ -17 dBFS
        let ratio = 3.0_f32;
        let gain = if self.env > thresh {
            let over = self.env / thresh;
            let compressed = over.powf(1.0 / ratio);
            (compressed / over) * 1.32
        } else {
            1.32
        };
        x * gain
    }
}

/// Complete real-time acoustic front-end (Rumble HP -> RNNoise AI -> Anti-Echo -> Vocal Compressor).
pub struct AcousticCleaner {
    rumble_hp: Biquad,
    denoiser: NeuralDenoiser,
    echo_guard: EchoGuard,
    compressor: VocalCompressor,
}

impl AcousticCleaner {
    pub fn new(sample_rate: u32) -> Self {
        let sr = sample_rate.max(8_000) as f32;
        let mut rumble_hp = Biquad::bypass();
        rumble_hp.set_highpass(sr, 85.0, 0.707);
        Self {
            rumble_hp,
            denoiser: NeuralDenoiser::new(),
            echo_guard: EchoGuard::new(sr),
            compressor: VocalCompressor::new(sr),
        }
    }

    #[inline]
    pub fn process_sample(
        &mut self,
        input: f32,
        speaker_ref: f32,
        cfg: &AudioCleanupConfig,
    ) -> (f32, f32) {
        let mut x = self.rumble_hp.process(input);
        let (denoised, vad) =
            self.denoiser
                .process_sample(x, cfg.noise_suppression, cfg.noise_suppression_mix);
        x = denoised;

        if cfg.echo_suppression {
            x = self
                .echo_guard
                .process(x, speaker_ref, vad, cfg.echo_suppression_strength);
        }
        x = self.compressor.process(x, cfg.vocal_compressor);
        (x, vad)
    }
}

/// Lock-free atomic snapshot of DSP parameters read by the real-time audio callback.
pub struct AtomicDspParams {
    enabled: AtomicBool,
    pitch_semitones: AtomicU32,
    tone_tilt: AtomicU32,
    radio_mix: AtomicU32,
    robot_freq_hz: AtomicU32,
    robot_mix: AtomicU32,
    drive: AtomicU32,
    reverb_mix: AtomicU32,
    gate_threshold_db: AtomicU32,
    double_pitch_semitones: AtomicU32,
    double_pitch_mix: AtomicU32,
    chorus_mix: AtomicU32,
    chorus_rate_hz: AtomicU32,
    echo_mix: AtomicU32,
    echo_ms: AtomicU32,
    bitcrush: AtomicU32,
    lowpass_mix: AtomicU32,
    autotune: AtomicU32,
    formant_shift: AtomicU32,
    tremolo_mix: AtomicU32,
    tremolo_hz: AtomicU32,
}

impl AtomicDspParams {
    pub fn new(p: DspParams) -> Self {
        Self {
            enabled: AtomicBool::new(p.enabled),
            pitch_semitones: AtomicU32::new(p.pitch_semitones.to_bits()),
            tone_tilt: AtomicU32::new(p.tone_tilt.to_bits()),
            radio_mix: AtomicU32::new(p.radio_mix.to_bits()),
            robot_freq_hz: AtomicU32::new(p.robot_freq_hz.to_bits()),
            robot_mix: AtomicU32::new(p.robot_mix.to_bits()),
            drive: AtomicU32::new(p.drive.to_bits()),
            reverb_mix: AtomicU32::new(p.reverb_mix.to_bits()),
            gate_threshold_db: AtomicU32::new(p.gate_threshold_db.to_bits()),
            double_pitch_semitones: AtomicU32::new(p.double_pitch_semitones.to_bits()),
            double_pitch_mix: AtomicU32::new(p.double_pitch_mix.to_bits()),
            chorus_mix: AtomicU32::new(p.chorus_mix.to_bits()),
            chorus_rate_hz: AtomicU32::new(p.chorus_rate_hz.to_bits()),
            echo_mix: AtomicU32::new(p.echo_mix.to_bits()),
            echo_ms: AtomicU32::new(p.echo_ms.to_bits()),
            bitcrush: AtomicU32::new(p.bitcrush.to_bits()),
            lowpass_mix: AtomicU32::new(p.lowpass_mix.to_bits()),
            autotune: AtomicU32::new(p.autotune.to_bits()),
            formant_shift: AtomicU32::new(p.formant_shift.to_bits()),
            tremolo_mix: AtomicU32::new(p.tremolo_mix.to_bits()),
            tremolo_hz: AtomicU32::new(p.tremolo_hz.to_bits()),
        }
    }

    pub fn store(&self, p: DspParams) {
        self.enabled.store(p.enabled, Ordering::Relaxed);
        self.pitch_semitones.store(p.pitch_semitones.clamp(-12.0, 12.0).to_bits(), Ordering::Relaxed);
        self.tone_tilt.store(p.tone_tilt.clamp(-1.0, 1.0).to_bits(), Ordering::Relaxed);
        self.radio_mix.store(p.radio_mix.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.robot_freq_hz.store(p.robot_freq_hz.clamp(20.0, 600.0).to_bits(), Ordering::Relaxed);
        self.robot_mix.store(p.robot_mix.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.drive.store(p.drive.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.reverb_mix.store(p.reverb_mix.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.gate_threshold_db.store(p.gate_threshold_db.clamp(-80.0, -10.0).to_bits(), Ordering::Relaxed);
        self.double_pitch_semitones.store(p.double_pitch_semitones.clamp(-12.0, 12.0).to_bits(), Ordering::Relaxed);
        self.double_pitch_mix.store(p.double_pitch_mix.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.chorus_mix.store(p.chorus_mix.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.chorus_rate_hz.store(p.chorus_rate_hz.clamp(0.2, 12.0).to_bits(), Ordering::Relaxed);
        self.echo_mix.store(p.echo_mix.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.echo_ms.store(p.echo_ms.clamp(40.0, 480.0).to_bits(), Ordering::Relaxed);
        self.bitcrush.store(p.bitcrush.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.lowpass_mix.store(p.lowpass_mix.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.autotune.store(p.autotune.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.formant_shift.store(p.formant_shift.clamp(-1.0, 1.0).to_bits(), Ordering::Relaxed);
        self.tremolo_mix.store(p.tremolo_mix.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.tremolo_hz.store(p.tremolo_hz.clamp(1.0, 30.0).to_bits(), Ordering::Relaxed);
    }

    #[inline]
    pub fn load(&self) -> DspParams {
        DspParams {
            enabled: self.enabled.load(Ordering::Relaxed),
            pitch_semitones: f32::from_bits(self.pitch_semitones.load(Ordering::Relaxed)),
            tone_tilt: f32::from_bits(self.tone_tilt.load(Ordering::Relaxed)),
            radio_mix: f32::from_bits(self.radio_mix.load(Ordering::Relaxed)),
            robot_freq_hz: f32::from_bits(self.robot_freq_hz.load(Ordering::Relaxed)),
            robot_mix: f32::from_bits(self.robot_mix.load(Ordering::Relaxed)),
            drive: f32::from_bits(self.drive.load(Ordering::Relaxed)),
            reverb_mix: f32::from_bits(self.reverb_mix.load(Ordering::Relaxed)),
            gate_threshold_db: f32::from_bits(self.gate_threshold_db.load(Ordering::Relaxed)),
            double_pitch_semitones: f32::from_bits(self.double_pitch_semitones.load(Ordering::Relaxed)),
            double_pitch_mix: f32::from_bits(self.double_pitch_mix.load(Ordering::Relaxed)),
            chorus_mix: f32::from_bits(self.chorus_mix.load(Ordering::Relaxed)),
            chorus_rate_hz: f32::from_bits(self.chorus_rate_hz.load(Ordering::Relaxed)),
            echo_mix: f32::from_bits(self.echo_mix.load(Ordering::Relaxed)),
            echo_ms: f32::from_bits(self.echo_ms.load(Ordering::Relaxed)),
            bitcrush: f32::from_bits(self.bitcrush.load(Ordering::Relaxed)),
            lowpass_mix: f32::from_bits(self.lowpass_mix.load(Ordering::Relaxed)),
            autotune: f32::from_bits(self.autotune.load(Ordering::Relaxed)),
            formant_shift: f32::from_bits(self.formant_shift.load(Ordering::Relaxed)),
            tremolo_mix: f32::from_bits(self.tremolo_mix.load(Ordering::Relaxed)),
            tremolo_hz: f32::from_bits(self.tremolo_hz.load(Ordering::Relaxed)),
        }
    }
}

/// Smooth RMS envelope noise gate.
struct NoiseGate {
    env: f32,
    gain: f32,
    attack_coeff: f32,
    release_coeff: f32,
    env_coeff: f32,
}

impl NoiseGate {
    fn new(sample_rate: f32) -> Self {
        Self {
            env: 0.0,
            gain: 1.0,
            attack_coeff: (-1.0 / (0.005 * sample_rate)).exp(),
            release_coeff: (-1.0 / (0.080 * sample_rate)).exp(),
            env_coeff: (-1.0 / (0.015 * sample_rate)).exp(),
        }
    }

    #[inline]
    fn process(&mut self, x: f32, threshold_db: f32) -> (f32, bool) {
        if threshold_db <= -79.0 {
            self.gain = 1.0;
            return (x, true);
        }
        let abs_x = x.abs();
        self.env = self.env_coeff * self.env + (1.0 - self.env_coeff) * abs_x;
        let thresh_lin = 10.0_f32.powf(threshold_db / 20.0);
        let open = self.env >= thresh_lin;
        let target = if open { 1.0 } else { 0.0 };
        let coeff = if target > self.gain {
            self.attack_coeff
        } else {
            self.release_coeff
        };
        self.gain = coeff * self.gain + (1.0 - coeff) * target;
        (x * self.gain, self.gain > 0.1)
    }
}

/// Zero-allocation dual-tap granular delay-line pitch shifter (Hann crossfaded).
/// shortcut: granular delay-line pitch shifting alters formants at extreme shifts;
/// upgrade to phase-vocoder or ONNX VC for formant-independent character realism.
struct PitchShifter {
    buf: Vec<f32>,
    write_pos: usize,
    phase: f32,
    window_samples: f32,
}

impl PitchShifter {
    fn new(sample_rate: f32) -> Self {
        let win = ((sample_rate * 0.028) as usize).clamp(512, 2048);
        Self {
            buf: vec![0.0; win * 2],
            write_pos: 0,
            phase: 0.0,
            window_samples: win as f32,
        }
    }

    #[inline]
    fn read_interp(&self, delay: f32) -> f32 {
        let len = self.buf.len();
        let len_f = len as f32;
        let mut rpos = self.write_pos as f32 - delay;
        while rpos < 0.0 {
            rpos += len_f;
        }
        while rpos >= len_f {
            rpos -= len_f;
        }
        let idx0 = rpos as usize % len;
        let idx1 = (idx0 + 1) % len;
        let frac = rpos - rpos.floor();
        self.buf[idx0] * (1.0 - frac) + self.buf[idx1] * frac
    }

    #[inline]
    fn process(&mut self, x: f32, semitones: f32) -> f32 {
        self.buf[self.write_pos] = x;
        let out = if semitones.abs() < 0.05 {
            x
        } else {
            let ratio = 2.0_f32.powf(semitones / 12.0);
            let step = (1.0 - ratio) / self.window_samples;
            self.phase = (self.phase + step).rem_euclid(1.0);
            let p1 = self.phase;
            let p2 = (self.phase + 0.5).rem_euclid(1.0);
            let d1 = 2.0 + p1 * self.window_samples;
            let d2 = 2.0 + p2 * self.window_samples;
            let w1 = 0.5 - 0.5 * (2.0 * PI * p1).cos();
            let w2 = 1.0 - w1;
            self.read_interp(d1) * w1 + self.read_interp(d2) * w2
        };
        self.write_pos = (self.write_pos + 1) % self.buf.len();
        out
    }
}

/// LFO-modulated fractional delay for Chorus / Vibrato / Alien / Underwater effects.
struct ChorusVibrato {
    buf: Vec<f32>,
    pos: usize,
    phase: f32,
    sample_rate: f32,
}

impl ChorusVibrato {
    fn new(sample_rate: f32) -> Self {
        let cap = ((sample_rate * 0.045) as usize).max(1024);
        Self {
            buf: vec![0.0; cap],
            pos: 0,
            phase: 0.0,
            sample_rate,
        }
    }

    #[inline]
    fn process(&mut self, x: f32, mix: f32, rate_hz: f32) -> f32 {
        self.buf[self.pos] = x;
        let out = if mix <= 0.005 {
            x
        } else {
            self.phase = (self.phase + rate_hz / self.sample_rate) % 1.0;
            let lfo = (2.0 * PI * self.phase).sin();
            // Center at 11 ms, modulate +/- 5 ms for rich chorus or deep wobble.
            let delay_ms = 11.0 + lfo * (4.5 + mix * 3.0);
            let delay_s = (delay_ms * 0.001 * self.sample_rate).clamp(2.0, (self.buf.len() - 3) as f32);
            let len = self.buf.len();
            let mut rpos = self.pos as f32 - delay_s;
            if rpos < 0.0 {
                rpos += len as f32;
            }
            let i0 = rpos as usize % len;
            let i1 = (i0 + 1) % len;
            let frac = rpos - rpos.floor();
            let delayed = self.buf[i0] * (1.0 - frac) + self.buf[i1] * frac;
            x * (1.0 - mix * 0.65) + delayed * (mix * 0.85)
        };
        self.pos = (self.pos + 1) % self.buf.len();
        out
    }
}

/// Zero-allocation feedback echo / slapback delay line (up to 500 ms).
struct EchoDelay {
    buf: Vec<f32>,
    pos: usize,
    sample_rate: f32,
}

impl EchoDelay {
    fn new(sample_rate: f32) -> Self {
        let cap = ((sample_rate * 0.52) as usize).max(8192);
        Self {
            buf: vec![0.0; cap],
            pos: 0,
            sample_rate,
        }
    }

    #[inline]
    fn process(&mut self, x: f32, mix: f32, delay_ms: f32) -> f32 {
        let delay_samples = ((delay_ms.clamp(40.0, 480.0) * 0.001) * self.sample_rate) as usize;
        let delay_samples = delay_samples.min(self.buf.len() - 1).max(1);
        let read_idx = (self.pos + self.buf.len() - delay_samples) % self.buf.len();
        let delayed = self.buf[read_idx];
        let fb = if mix > 0.005 { 0.42 } else { 0.0 };
        self.buf[self.pos] = (x + delayed * fb).clamp(-2.0, 2.0);
        self.pos = (self.pos + 1) % self.buf.len();
        if mix <= 0.005 {
            x
        } else {
            x + delayed * mix * 0.72
        }
    }
}

/// Lo-Fi Bitcrusher + Sample-Rate Decimator (8-Bit, Retro, Glitch, Old Phone).
struct Bitcrusher {
    hold: f32,
    counter: f32,
}

impl Bitcrusher {
    fn new() -> Self {
        Self { hold: 0.0, counter: 0.0 }
    }

    #[inline]
    fn process(&mut self, x: f32, amount: f32) -> f32 {
        if amount <= 0.005 {
            return x;
        }
        // Decimate sample rate from 1x up to ~16x and quantize amplitude levels.
        let step = 1.0 + amount * amount * 14.0;
        self.counter += 1.0;
        if self.counter >= step {
            self.counter -= step;
            let levels = (32.0 - amount * 26.0).max(4.0);
            self.hold = (x * levels).round() / levels;
        }
        x * (1.0 - amount) + self.hold * amount
    }
}

/// Direct Form II Transposed biquad filter (RBJ Audio EQ Cookbook).
#[derive(Clone)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biquad {
    fn bypass() -> Self {
        Self { b0: 1.0, b1: 0.0, b2: 0.0, a1: 0.0, a2: 0.0, z1: 0.0, z2: 0.0 }
    }

    fn set_highpass(&mut self, sr: f32, freq: f32, q: f32) {
        let w0 = 2.0 * PI * freq.clamp(20.0, sr * 0.45) / sr;
        let cos_w = w0.cos();
        let alpha = w0.sin() / (2.0 * q.max(0.1));
        let a0 = 1.0 + alpha;
        self.b0 = ((1.0 + cos_w) * 0.5) / a0;
        self.b1 = -(1.0 + cos_w) / a0;
        self.b2 = ((1.0 + cos_w) * 0.5) / a0;
        self.a1 = (-2.0 * cos_w) / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    fn set_lowpass(&mut self, sr: f32, freq: f32, q: f32) {
        let w0 = 2.0 * PI * freq.clamp(100.0, sr * 0.45) / sr;
        let cos_w = w0.cos();
        let alpha = w0.sin() / (2.0 * q.max(0.1));
        let a0 = 1.0 + alpha;
        self.b0 = ((1.0 - cos_w) * 0.5) / a0;
        self.b1 = (1.0 - cos_w) / a0;
        self.b2 = ((1.0 - cos_w) * 0.5) / a0;
        self.a1 = (-2.0 * cos_w) / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    fn set_high_shelf(&mut self, sr: f32, freq: f32, gain_db: f32) {
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * freq.clamp(200.0, sr * 0.45) / sr;
        let cos_w = w0.cos();
        let sin_w = w0.sin();
        let alpha = sin_w / 2.0 * ((a + 1.0 / a) * (1.0 / 0.9 - 1.0) + 2.0).max(0.01).sqrt();
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

        let a0 = (a + 1.0) - (a - 1.0) * cos_w + two_sqrt_a_alpha;
        self.b0 = (a * ((a + 1.0) + (a - 1.0) * cos_w + two_sqrt_a_alpha)) / a0;
        self.b1 = (-2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w)) / a0;
        self.b2 = (a * ((a + 1.0) + (a - 1.0) * cos_w - two_sqrt_a_alpha)) / a0;
        self.a1 = (2.0 * ((a - 1.0) - (a + 1.0) * cos_w)) / a0;
        self.a2 = ((a + 1.0) - (a - 1.0) * cos_w - two_sqrt_a_alpha) / a0;
    }

    fn set_peaking(&mut self, sr: f32, freq: f32, q: f32, gain_db: f32) {
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * freq.clamp(80.0, sr * 0.45) / sr;
        let cos_w = w0.cos();
        let alpha = w0.sin() / (2.0 * q.max(0.2));
        let a0 = 1.0 + alpha / a;
        self.b0 = (1.0 + alpha * a) / a0;
        self.b1 = (-2.0 * cos_w) / a0;
        self.b2 = (1.0 - alpha * a) / a0;
        self.a1 = (-2.0 * cos_w) / a0;
        self.a2 = (1.0 - alpha / a) / a0;
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

struct CombFilter {
    buf: Vec<f32>,
    idx: usize,
    feedback: f32,
    damp: f32,
    filter_store: f32,
}

impl CombFilter {
    fn new(size: usize, feedback: f32) -> Self {
        Self {
            buf: vec![0.0; size.max(16)],
            idx: 0,
            feedback,
            damp: 0.25,
            filter_store: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let out = self.buf[self.idx];
        self.filter_store = out * (1.0 - self.damp) + self.filter_store * self.damp;
        self.buf[self.idx] = x + self.filter_store * self.feedback;
        self.idx = (self.idx + 1) % self.buf.len();
        out
    }
}

struct AllPassFilter {
    buf: Vec<f32>,
    idx: usize,
    feedback: f32,
}

impl AllPassFilter {
    fn new(size: usize, feedback: f32) -> Self {
        Self {
            buf: vec![0.0; size.max(16)],
            idx: 0,
            feedback,
        }
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let buf_out = self.buf[self.idx];
        let y = -x + buf_out;
        self.buf[self.idx] = x + buf_out * self.feedback;
        self.idx = (self.idx + 1) % self.buf.len();
        y
    }
}

/// Classic low-CPU Schroeder reverb (4 parallel combs + 2 series all-pass).
struct SchroederReverb {
    combs: [CombFilter; 4],
    allpasses: [AllPassFilter; 2],
}

impl SchroederReverb {
    fn new(sample_rate: f32) -> Self {
        let scale = sample_rate / 48_000.0;
        Self {
            combs: [
                CombFilter::new((1557.0 * scale) as usize, 0.78),
                CombFilter::new((1617.0 * scale) as usize, 0.76),
                CombFilter::new((1491.0 * scale) as usize, 0.79),
                CombFilter::new((1422.0 * scale) as usize, 0.77),
            ],
            allpasses: [
                AllPassFilter::new((225.0 * scale) as usize, 0.5),
                AllPassFilter::new((556.0 * scale) as usize, 0.5),
            ],
        }
    }

    #[inline]
    fn process(&mut self, x: f32, wet_mix: f32) -> f32 {
        if wet_mix <= 0.001 {
            return x;
        }
        let mut sum = 0.0;
        for c in &mut self.combs {
            sum += c.process(x);
        }
        let mut wet = sum * 0.25;
        for ap in &mut self.allpasses {
            wet = ap.process(wet);
        }
        x * (1.0 - wet_mix * 0.5) + wet * wet_mix
    }
}

/// Zero-allocation autocorrelation F0 pitch tracker + C Major / A Minor Auto-Tune quantizer.
struct AutoTuneTracker {
    buf: [f32; 512],
    pos: usize,
    hop: usize,
    sample_rate: f32,
    current_correction: f32,
    target_correction: f32,
}

impl AutoTuneTracker {
    fn new(sample_rate: f32) -> Self {
        Self {
            buf: [0.0; 512],
            pos: 0,
            hop: 0,
            sample_rate,
            current_correction: 0.0,
            target_correction: 0.0,
        }
    }

    #[inline]
    fn next_correction(&mut self, x: f32, amount: f32) -> f32 {
        self.buf[self.pos] = x;
        self.pos = (self.pos + 1) % 512;
        if amount <= 0.01 {
            self.current_correction *= 0.99;
            return 0.0;
        }

        self.hop += 1;
        if self.hop >= 256 {
            self.hop = 0;
            self.target_correction = self.estimate_snap_semitones();
        }
        // Higher amount => faster T-Pain/Trap snap speed.
        let smooth = 0.002 + amount * amount * 0.025;
        self.current_correction += (self.target_correction - self.current_correction) * smooth;
        self.current_correction * amount
    }

    fn estimate_snap_semitones(&self) -> f32 {
        // Compute energy first; skip unvoiced / silence frames.
        let mut energy = 0.0_f32;
        for &s in &self.buf {
            energy += s * s;
        }
        if energy < 0.002 {
            return 0.0;
        }

        // Vocal F0 range: ~95 Hz to ~480 Hz (fits cleanly inside 512-sample buffer at 48 kHz).
        let min_lag = ((self.sample_rate / 480.0) as usize).clamp(40, 200);
        let max_lag = ((self.sample_rate / 95.0) as usize).clamp(min_lag + 10, 440);
        let mut best_lag = 0usize;
        let mut best_corr = 0.0_f32;

        // Stride by 2 in inner sum for ultra-low CPU (<0.1% on single core).
        for lag in (min_lag..=max_lag).step_by(2) {
            let mut corr = 0.0_f32;
            let limit = 512 - lag;
            let mut i = 0;
            while i < limit {
                let a = self.buf[(self.pos + i) % 512];
                let b = self.buf[(self.pos + i + lag) % 512];
                corr += a * b;
                i += 2;
            }
            if corr > best_corr {
                best_corr = corr;
                best_lag = lag;
            }
        }

        if best_lag == 0 || best_corr < energy * 0.16 {
            return 0.0;
        }

        let f0 = self.sample_rate / best_lag as f32;
        let midi = 69.0 + 12.0 * (f0 / 440.0).log2();
        // Snap to C Major / A Minor diatonic scale degrees [0, 2, 4, 5, 7, 9, 11].
        const SCALE: [f32; 7] = [0.0, 2.0, 4.0, 5.0, 7.0, 9.0, 11.0];
        let oct = (midi / 12.0).floor();
        let note_in_oct = midi - oct * 12.0;
        let mut best_delta = 12.0_f32;
        for deg in SCALE {
            for shift in [-12.0, 0.0, 12.0] {
                let d = (deg + shift) - note_in_oct;
                if d.abs() < best_delta.abs() {
                    best_delta = d;
                }
            }
        }
        best_delta.clamp(-3.0, 3.0)
    }
}

/// Dual-band vocal formant/resonance shaper (deep chest vs bright nasal/anime).
struct FormantFilter {
    chest: Biquad,
    presence: Biquad,
    last_shift: f32,
    sample_rate: f32,
}

impl FormantFilter {
    fn new(sample_rate: f32) -> Self {
        Self {
            chest: Biquad::bypass(),
            presence: Biquad::bypass(),
            last_shift: 0.0,
            sample_rate,
        }
    }

    #[inline]
    fn process(&mut self, x: f32, shift: f32) -> f32 {
        if shift.abs() <= 0.01 {
            return x;
        }
        if (shift - self.last_shift).abs() > 0.015 {
            self.last_shift = shift;
            if shift > 0.0 {
                // Upward formant sculpting: trim chest boom, boost bright F1/F2 vowel resonances.
                self.chest.set_peaking(self.sample_rate, 260.0, 1.1, -shift * 6.5);
                self.presence
                    .set_peaking(self.sample_rate, 1650.0 + shift * 750.0, 1.5, shift * 8.0);
            } else {
                // Downward formant sculpting: boost deep chest/throat resonance, soften nasal highs.
                let s = -shift;
                self.chest.set_peaking(self.sample_rate, 220.0, 1.0, s * 7.5);
                self.presence.set_peaking(self.sample_rate, 2100.0, 1.2, -s * 6.5);
            }
        }
        self.presence.process(self.chest.process(x))
    }
}

/// LFO amplitude tremolo / chopper (Fan voice, Bad Internet / Lag, Hologram).
struct Tremolo {
    phase: f32,
    sample_rate: f32,
}

impl Tremolo {
    fn new(sample_rate: f32) -> Self {
        Self {
            phase: 0.0,
            sample_rate,
        }
    }

    #[inline]
    fn process(&mut self, x: f32, mix: f32, rate_hz: f32) -> f32 {
        if mix <= 0.005 {
            return x;
        }
        self.phase = (self.phase + rate_hz.clamp(1.0, 30.0) / self.sample_rate) % 1.0;
        let lfo = 0.5 + 0.5 * (2.0 * PI * self.phase).sin();
        // Sharpen curve slightly at high mix so fan/lag sounds crisp and unmistakable.
        let shaped = if mix > 0.85 {
            if lfo > 0.42 { 1.0 } else { 0.08 }
        } else {
            lfo
        };
        let gain = 1.0 - mix * (1.0 - shaped);
        x * gain
    }
}

/// Complete real-time mono voice DSP chain (zero allocations inside `process_sample`).
pub struct DspChain {
    sample_rate: f32,
    dc_hp: Biquad,
    gate: NoiseGate,
    autotune: AutoTuneTracker,
    pitch: PitchShifter,
    double_pitch: PitchShifter,
    formant: FormantFilter,
    tone_shelf: Biquad,
    last_tone_tilt: f32,
    chorus: ChorusVibrato,
    ring_phase: f32,
    tremolo: Tremolo,
    bitcrusher: Bitcrusher,
    radio_hp: Biquad,
    radio_lp: Biquad,
    muffle_lp: Biquad,
    echo: EchoDelay,
    reverb: SchroederReverb,
}

impl DspChain {
    pub fn new(sample_rate: u32) -> Self {
        let sr = sample_rate.max(8_000) as f32;
        let mut dc_hp = Biquad::bypass();
        dc_hp.set_highpass(sr, 75.0, 0.707);
        let mut radio_hp = Biquad::bypass();
        radio_hp.set_highpass(sr, 380.0, 0.9);
        let mut radio_lp = Biquad::bypass();
        radio_lp.set_lowpass(sr, 3100.0, 0.9);
        let mut muffle_lp = Biquad::bypass();
        muffle_lp.set_lowpass(sr, 480.0, 0.85);

        Self {
            sample_rate: sr,
            dc_hp,
            gate: NoiseGate::new(sr),
            autotune: AutoTuneTracker::new(sr),
            pitch: PitchShifter::new(sr),
            double_pitch: PitchShifter::new(sr),
            formant: FormantFilter::new(sr),
            tone_shelf: Biquad::bypass(),
            last_tone_tilt: 0.0,
            chorus: ChorusVibrato::new(sr),
            ring_phase: 0.0,
            tremolo: Tremolo::new(sr),
            bitcrusher: Bitcrusher::new(),
            radio_hp,
            radio_lp,
            muffle_lp,
            echo: EchoDelay::new(sr),
            reverb: SchroederReverb::new(sr),
        }
    }

    #[inline]
    pub fn process_sample(&mut self, input: f32, p: &DspParams) -> (f32, bool) {
        let mut x = self.dc_hp.process(input);
        let (gated, gate_open) = self.gate.process(x, p.gate_threshold_db);
        x = gated;

        if !p.enabled {
            return (soft_limit(x), gate_open);
        }

        // 1. Auto-Tune pitch quantization + Primary pitch + parallel secondary pitch
        let at_delta = self.autotune.next_correction(x, p.autotune);
        let effective_pitch = (p.pitch_semitones + at_delta).clamp(-12.0, 12.0);
        let main_voice = self.pitch.process(x, effective_pitch);
        let second_voice = self.double_pitch.process(x, p.double_pitch_semitones);
        x = if p.double_pitch_mix > 0.005 {
            main_voice * (1.0 - p.double_pitch_mix * 0.35) + second_voice * p.double_pitch_mix
        } else {
            main_voice
        };

        // 2. Vocal tract formant/resonance shaping + Tone brightness shelf
        x = self.formant.process(x, p.formant_shift);
        if (p.tone_tilt - self.last_tone_tilt).abs() > 0.01 {
            self.last_tone_tilt = p.tone_tilt;
            self.tone_shelf
                .set_high_shelf(self.sample_rate, 1600.0, p.tone_tilt * 9.0);
        }
        if p.tone_tilt.abs() > 0.01 {
            x = self.tone_shelf.process(x);
        }

        // 3. Chorus / Vibrato / Alien Wobble
        x = self.chorus.process(x, p.chorus_mix, p.chorus_rate_hz);

        // 4. Ring modulator (Robot / Android) & Tremolo / Chopper (Fan / Lag / Hologram)
        if p.robot_mix > 0.005 {
            self.ring_phase = (self.ring_phase + p.robot_freq_hz / self.sample_rate) % 1.0;
            let carrier = (2.0 * PI * self.ring_phase).sin();
            let mod_sig = x * carrier * 1.4;
            x = x * (1.0 - p.robot_mix) + mod_sig * p.robot_mix;
        }
        x = self.tremolo.process(x, p.tremolo_mix, p.tremolo_hz);

        // 5. Bitcrusher (8-Bit / Glitch / Trash Mic)
        x = self.bitcrusher.process(x, p.bitcrush);

        // 6. Radio / Walkie band-pass & Deep Underwater low-pass
        if p.radio_mix > 0.005 {
            let bp = self.radio_lp.process(self.radio_hp.process(x)) * 1.45;
            x = x * (1.0 - p.radio_mix) + bp * p.radio_mix;
        }
        if p.lowpass_mix > 0.005 {
            let lp = self.muffle_lp.process(x) * 1.35;
            x = x * (1.0 - p.lowpass_mix) + lp * p.lowpass_mix;
        }

        // 7. Soft overdrive saturation
        if p.drive > 0.005 {
            let pre = 1.0 + p.drive * 10.0;
            let sat = (x * pre).tanh();
            x = x * (1.0 - p.drive * 0.7) + sat * (p.drive * 0.7);
        }

        // 8. Feedback Echo + Schroeder Reverb
        x = self.echo.process(x, p.echo_mix, p.echo_ms);
        x = self.reverb.process(x, p.reverb_mix);

        // 9. Safety limiter
        (soft_limit(x), gate_open)
    }
}

#[inline]
pub fn soft_limit(x: f32) -> f32 {
    if !x.is_finite() {
        return 0.0;
    }
    (x * 1.1).tanh() * 0.96
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::builtin_presets;

    #[test]
    fn all_presets_produce_finite_bounded_audio() {
        let sr = 48_000;
        let all = builtin_presets();
        assert!(all.len() >= 40, "Expected expanded 40+ voice catalog, got {}", all.len());
        for preset in all {
            let mut dsp = DspChain::new(sr);
            let mut max_abs = 0.0_f32;
            for i in 0..4800 {
                let sample = (2.0 * PI * 220.0 * (i as f32) / (sr as f32)).sin() * 0.5;
                let (out, _) = dsp.process_sample(sample, &preset.params);
                assert!(out.is_finite(), "Preset {} produced non-finite sample", preset.id);
                max_abs = max_abs.max(out.abs());
            }
            assert!(max_abs > 0.01, "Preset {} unexpectedly silent", preset.id);
            assert!(max_abs <= 0.99, "Preset {} exceeded limiter ceiling: {}", preset.id, max_abs);
        }
    }

    #[test]
    fn noise_gate_attenuates_quiet_floor() {
        let mut dsp = DspChain::new(48_000);
        let p = DspParams {
            gate_threshold_db: -30.0,
            ..DspParams::default()
        };
        let mut last = 1.0_f32;
        for _ in 0..12_000 {
            let (out, _) = dsp.process_sample(0.001, &p);
            last = out.abs();
        }
        assert!(last < 0.0002, "Noise gate failed to attenuate quiet noise: {}", last);
    }

    #[test]
    fn atomic_params_round_trip() {
        let orig = builtin_presets()[10].params;
        let atomic = AtomicDspParams::new(DspParams::default());
        atomic.store(orig);
        assert_eq!(atomic.load(), orig);
    }

    #[test]
    fn rnnoise_reduces_stationary_noise_and_stays_finite() {
        let mut denoiser = NeuralDenoiser::new();
        let mut seed: u32 = 0x1234_5678;
        let mut in_energy = 0.0_f64;
        let mut out_energy = 0.0_f64;
        for i in 0..9600 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let noise = ((seed >> 9) as f32 / (u32::MAX >> 9) as f32) * 0.06 - 0.03;
            let (y, vad) = denoiser.process_sample(noise, true, 1.0);
            assert!(y.is_finite() && vad.is_finite());
            if i >= 2400 {
                in_energy += (noise as f64).powi(2);
                out_energy += (y as f64).powi(2);
            }
        }
        assert!(
            out_energy < in_energy * 0.35,
            "RNNoise did not meaningfully attenuate white noise: out={out_energy} vs in={in_energy}"
        );
    }

    #[test]
    fn echo_guard_attenuates_speaker_bleed() {
        let mut guard = EchoGuard::new(48_000.0);
        let mut last = 1.0_f32;
        for _ in 0..4800 {
            last = guard.process(0.05, 0.45, 0.05, 0.85).abs();
        }
        assert!(last < 0.015, "EchoGuard failed to attenuate speaker bleed: {last}");
    }

    #[test]
    fn vocal_compressor_tames_loud_peaks() {
        let mut comp = VocalCompressor::new(48_000.0);
        let mut peak = 0.0_f32;
        for i in 0..4800 {
            let s = (2.0 * PI * 300.0 * i as f32 / 48_000.0).sin() * 0.9;
            let y = comp.process(s, true);
            if i > 2000 {
                peak = peak.max(y.abs());
            }
        }
        assert!(peak < 0.72, "Vocal compressor failed to reduce loud peak: {peak}");
    }

    #[test]
    fn autotune_formant_and_tremolo_modulate_signal() {
        // Off-scale pitch (~233 Hz = A#3) should trigger a non-zero C-major correction.
        let mut at = AutoTuneTracker::new(48_000.0);
        let mut max_corr = 0.0_f32;
        for i in 0..4096 {
            let s = (2.0 * PI * 233.08 * i as f32 / 48_000.0).sin() * 0.4;
            max_corr = max_corr.max(at.next_correction(s, 1.0).abs());
        }
        assert!(max_corr > 0.25, "Auto-Tune did not quantize off-scale note: {max_corr}");

        // Formant filter & Tremolo stay finite and actively shape amplitude.
        let mut form = FormantFilter::new(48_000.0);
        let mut trem = Tremolo::new(48_000.0);
        let mut min_amp = 1.0_f32;
        let mut max_amp = 0.0_f32;
        for i in 0..4800 {
            let s = (2.0 * PI * 260.0 * i as f32 / 48_000.0).sin() * 0.5;
            let f = form.process(s, 0.75);
            assert!(f.is_finite());
            let t = trem.process(0.5, 0.9, 16.0);
            min_amp = min_amp.min(t);
            max_amp = max_amp.max(t);
        }
        assert!(max_amp - min_amp > 0.3, "Tremolo failed to modulate amplitude");

        // AtomicDspParams preserves all new v0.6 fields.
        let p = DspParams {
            autotune: 0.85,
            formant_shift: -0.6,
            tremolo_mix: 0.7,
            tremolo_hz: 18.5,
            ..DspParams::default()
        };
        let atomic = AtomicDspParams::new(DspParams::default());
        atomic.store(p);
        assert_eq!(atomic.load(), p);
    }
}
