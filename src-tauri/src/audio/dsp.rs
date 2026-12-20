use crate::models::DspParams;
use std::f32::consts::PI;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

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
/// shortcut: delay-line granular pitch shifting alters perceived formants at extreme shifts;
/// upgrade to phase-vocoder / Signalsmith Stretch / ONNX VC for formant-independent character realism.
struct PitchShifter {
    buf: Vec<f32>,
    write_pos: usize,
    phase: f32,
    window_samples: f32,
}

impl PitchShifter {
    fn new(sample_rate: f32) -> Self {
        // ~28 ms window keeps vocal pitch tracking smooth with low real-time latency.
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
        let frac = rpos - (rpos.floor());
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

            // Offset by 2 samples to stay safely behind write_pos.
            let d1 = 2.0 + p1 * self.window_samples;
            let d2 = 2.0 + p2 * self.window_samples;

            // Raised cosine (Hann) crossfade keeps sum of weights == 1.0.
            let w1 = 0.5 - 0.5 * (2.0 * PI * p1).cos();
            let w2 = 1.0 - w1;
            self.read_interp(d1) * w1 + self.read_interp(d2) * w2
        };
        self.write_pos = (self.write_pos + 1) % self.buf.len();
        out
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
        let alpha = sin_w / 2.0 * 2.0_f32.sqrt();
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
        let a0 = (a + 1.0) - (a - 1.0) * cos_w + two_sqrt_a_alpha;
        self.b0 = (a * ((a + 1.0) + (a - 1.0) * cos_w + two_sqrt_a_alpha)) / a0;
        self.b1 = (-2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w)) / a0;
        self.b2 = (a * ((a + 1.0) + (a - 1.0) * cos_w - two_sqrt_a_alpha)) / a0;
        self.a1 = (2.0 * ((a - 1.0) - (a + 1.0) * cos_w)) / a0;
        self.a2 = ((a + 1.0) - (a - 1.0) * cos_w - two_sqrt_a_alpha) / a0;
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
    damp_state: f32,
}

impl CombFilter {
    fn new(delay_samples: usize, feedback: f32) -> Self {
        Self {
            buf: vec![0.0; delay_samples.max(8)],
            idx: 0,
            feedback,
            damp_state: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let y = self.buf[self.idx];
        self.damp_state = y * 0.72 + self.damp_state * 0.28;
        self.buf[self.idx] = x + self.damp_state * self.feedback;
        self.idx = (self.idx + 1) % self.buf.len();
        y
    }
}

struct AllPassFilter {
    buf: Vec<f32>,
    idx: usize,
    gain: f32,
}

impl AllPassFilter {
    fn new(delay_samples: usize, gain: f32) -> Self {
        Self {
            buf: vec![0.0; delay_samples.max(8)],
            idx: 0,
            gain,
        }
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let buf_out = self.buf[self.idx];
        let y = -x + buf_out;
        self.buf[self.idx] = x + buf_out * self.gain;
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

/// Complete real-time mono voice DSP chain (zero allocations inside `process_sample`).
pub struct DspChain {
    sample_rate: f32,
    dc_hp: Biquad,
    gate: NoiseGate,
    pitch: PitchShifter,
    tone_shelf: Biquad,
    last_tone_tilt: f32,
    radio_hp: Biquad,
    radio_lp: Biquad,
    ring_phase: f32,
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

        Self {
            sample_rate: sr,
            dc_hp,
            gate: NoiseGate::new(sr),
            pitch: PitchShifter::new(sr),
            tone_shelf: Biquad::bypass(),
            last_tone_tilt: 0.0,
            radio_hp,
            radio_lp,
            ring_phase: 0.0,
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

        // 1. Pitch shifting
        x = self.pitch.process(x, p.pitch_semitones);

        // 2. Tone/brightness shelf (recompute coefficients only when UI slider changes)
        if (p.tone_tilt - self.last_tone_tilt).abs() > 0.01 {
            self.last_tone_tilt = p.tone_tilt;
            self.tone_shelf.set_high_shelf(self.sample_rate, 1600.0, p.tone_tilt * 9.0);
        }
        if p.tone_tilt.abs() > 0.01 {
            x = self.tone_shelf.process(x);
        }

        // 3. Ring modulator (Robot / Android)
        if p.robot_mix > 0.005 {
            self.ring_phase = (self.ring_phase + p.robot_freq_hz / self.sample_rate) % 1.0;
            let carrier = (2.0 * PI * self.ring_phase).sin();
            let mod_sig = x * carrier * 1.4;
            x = x * (1.0 - p.robot_mix) + mod_sig * p.robot_mix;
        }

        // 4. Radio / Walkie-Talkie band-pass filter
        if p.radio_mix > 0.005 {
            let bp = self.radio_lp.process(self.radio_hp.process(x)) * 1.5;
            x = x * (1.0 - p.radio_mix) + bp * p.radio_mix;
        }

        // 5. Soft overdrive saturation
        if p.drive > 0.005 {
            let pre = 1.0 + p.drive * 10.0;
            let sat = (x * pre).tanh();
            x = x * (1.0 - p.drive * 0.7) + sat * (p.drive * 0.7);
        }

        // 6. Schroeder reverb
        x = self.reverb.process(x, p.reverb_mix);

        // 7. Safety limiter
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
        for preset in builtin_presets() {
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
        let orig = builtin_presets()[3].params;
        let atomic = AtomicDspParams::new(DspParams::default());
        atomic.store(orig);
        assert_eq!(atomic.load(), orig);
    }
}
