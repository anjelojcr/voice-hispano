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
    double_pitch_semitones: AtomicU32,
    double_pitch_mix: AtomicU32,
    chorus_mix: AtomicU32,
    chorus_rate_hz: AtomicU32,
    echo_mix: AtomicU32,
    echo_ms: AtomicU32,
    bitcrush: AtomicU32,
    lowpass_mix: AtomicU32,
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

/// Complete real-time mono voice DSP chain (zero allocations inside `process_sample`).
pub struct DspChain {
    sample_rate: f32,
    dc_hp: Biquad,
    gate: NoiseGate,
    pitch: PitchShifter,
    double_pitch: PitchShifter,
    tone_shelf: Biquad,
    last_tone_tilt: f32,
    chorus: ChorusVibrato,
    ring_phase: f32,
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
            pitch: PitchShifter::new(sr),
            double_pitch: PitchShifter::new(sr),
            tone_shelf: Biquad::bypass(),
            last_tone_tilt: 0.0,
            chorus: ChorusVibrato::new(sr),
            ring_phase: 0.0,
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

        // 1. Primary pitch + optional parallel secondary pitch (sub-octave / harmony doubler)
        let main_voice = self.pitch.process(x, p.pitch_semitones);
        let second_voice = self.double_pitch.process(x, p.double_pitch_semitones);
        x = if p.double_pitch_mix > 0.005 {
            main_voice * (1.0 - p.double_pitch_mix * 0.35) + second_voice * p.double_pitch_mix
        } else {
            main_voice
        };

        // 2. Tone/brightness shelf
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

        // 4. Ring modulator (Robot / Android)
        if p.robot_mix > 0.005 {
            self.ring_phase = (self.ring_phase + p.robot_freq_hz / self.sample_rate) % 1.0;
            let carrier = (2.0 * PI * self.ring_phase).sin();
            let mod_sig = x * carrier * 1.4;
            x = x * (1.0 - p.robot_mix) + mod_sig * p.robot_mix;
        }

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
        assert!(all.len() >= 25, "Expected rich catalog of presets, got {}", all.len());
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
}
