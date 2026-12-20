use ringbuf::{
    traits::{Consumer, Split},
    HeapCons, HeapProd, HeapRb,
};
use std::fs::File;
use std::io::Cursor;
use std::path::Path;
use std::sync::Arc;
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

pub enum SoundCommand {
    Play { samples: Arc<Vec<f32>>, volume: f32 },
    StopAll,
}

struct ActiveVoice {
    samples: Arc<Vec<f32>>,
    cursor: usize,
    volume: f32,
}

/// Lock-free Soundboard & TTS mixer owned exclusively by the real-time output audio callback.
pub struct SoundboardMixer {
    cmd_rx: HeapCons<SoundCommand>,
    voices: Vec<ActiveVoice>,
}

impl SoundboardMixer {
    pub fn pair() -> (HeapProd<SoundCommand>, Self) {
        let rb = HeapRb::<SoundCommand>::new(64);
        let (tx, rx) = rb.split();
        (
            tx,
            Self {
                cmd_rx: rx,
                voices: Vec::with_capacity(16),
            },
        )
    }

    #[inline]
    pub fn next_sample(&mut self, master_gain: f32) -> f32 {
        while let Some(cmd) = self.cmd_rx.try_pop() {
            match cmd {
                SoundCommand::Play { samples, volume } => {
                    if self.voices.len() >= 16 {
                        self.voices.remove(0);
                    }
                    self.voices.push(ActiveVoice {
                        samples,
                        cursor: 0,
                        volume,
                    });
                }
                SoundCommand::StopAll => {
                    self.voices.clear();
                }
            }
        }

        if self.voices.is_empty() {
            return 0.0;
        }

        let mut mix = 0.0_f32;
        let mut i = 0;
        while i < self.voices.len() {
            let v = &mut self.voices[i];
            if v.cursor < v.samples.len() {
                mix += v.samples[v.cursor] * v.volume;
                v.cursor += 1;
                i += 1;
            } else {
                self.voices.swap_remove(i);
            }
        }
        mix * master_gain
    }
}

/// Decodes WAV/MP3/OGG/FLAC file into mono `f32` samples resampled to `target_sr`.
pub fn decode_audio_file(path: &Path, target_sr: u32) -> Result<(Vec<f32>, f32), String> {
    let file = File::open(path).map_err(|e| format!("No se pudo abrir el audio: {e}"))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let ext = path.extension().and_then(|e| e.to_str());
    decode_audio_stream(mss, ext, target_sr)
}

/// Decodes in-memory WAV/MP3/OGG/FLAC bytes (e.g. from neural TTS) into mono `f32` samples.
pub fn decode_audio_bytes(bytes: Vec<u8>, ext: &str, target_sr: u32) -> Result<(Vec<f32>, f32), String> {
    let mss = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
    decode_audio_stream(mss, Some(ext), target_sr)
}

fn decode_audio_stream(
    mss: MediaSourceStream,
    ext: Option<&str>,
    target_sr: u32,
) -> Result<(Vec<f32>, f32), String> {
    let mut hint = Hint::new();
    if let Some(ext) = ext {
        hint.with_extension(ext);
    }

    let probed = symphonia::default::get_probe()
        .format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default())
        .map_err(|e| format!("Formato de audio no soportado: {e}"))?;

    let mut format = probed.format;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or_else(|| "El archivo no contiene pista de audio valida".to_string())?;

    let track_id = track.id;
    let src_sr = track.codec_params.sample_rate.unwrap_or(48_000);
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| format!("No se pudo inicializar el decodificador: {e}"))?;

    let mut mono = Vec::<f32>::new();
    let mut sample_buf: Option<SampleBuffer<f32>> = None;

    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(SymphoniaError::IoError(_)) => break,
            Err(SymphoniaError::ResetRequired) => {
                decoder.reset();
                continue;
            }
            Err(e) => return Err(format!("Error leyendo paquetes de audio: {e}")),
        };
        if packet.track_id() != track_id {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(decoded) => {
                let spec = *decoded.spec();
                let ch = spec.channels.count().max(1);
                let sbuf = sample_buf.get_or_insert_with(|| {
                    SampleBuffer::<f32>::new(decoded.capacity() as u64, spec)
                });
                sbuf.copy_interleaved_ref(decoded);
                for frame in sbuf.samples().chunks(ch) {
                    let sum: f32 = frame.iter().copied().sum();
                    mono.push(sum / ch as f32);
                }
            }
            Err(SymphoniaError::DecodeError(_)) => continue,
            Err(e) => return Err(format!("Error decodificando audio: {e}")),
        }
    }

    if mono.is_empty() {
        return Err("El archivo de audio esta vacio".into());
    }

    let resampled = linear_resample(&mono, src_sr, target_sr);
    let duration_sec = resampled.len() as f32 / target_sr.max(1) as f32;
    Ok((resampled, duration_sec))
}

pub fn linear_resample(input: &[f32], src_sr: u32, dst_sr: u32) -> Vec<f32> {
    if src_sr == dst_sr || input.len() < 2 {
        return input.to_vec();
    }
    let ratio = src_sr as f64 / dst_sr as f64;
    let out_len = ((input.len() as f64) / ratio).round() as usize;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let pos = i as f64 * ratio;
        let idx = (pos.floor() as usize).min(input.len() - 1);
        let next = (idx + 1).min(input.len() - 1);
        let frac = (pos - idx as f64) as f32;
        out.push(input[idx] * (1.0 - frac) + input[next] * frac);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use ringbuf::traits::Producer;

    #[test]
    fn mixer_blends_and_stops_cleanly() {
        let (mut tx, mut mixer) = SoundboardMixer::pair();
        let clip = Arc::new(vec![0.5, 0.5, 0.5]);
        tx.try_push(SoundCommand::Play {
            samples: clip.clone(),
            volume: 0.5,
        })
        .ok();
        assert!((mixer.next_sample(1.0) - 0.25).abs() < 1e-5);
        tx.try_push(SoundCommand::StopAll).ok();
        assert_eq!(mixer.next_sample(1.0), 0.0);
    }

    #[test]
    fn resampler_preserves_length_ratio() {
        let input = vec![0.25_f32; 44_100];
        let out = linear_resample(&input, 44_100, 48_000);
        assert!((out.len() as i64 - 48_000).abs() <= 2);
    }
}
