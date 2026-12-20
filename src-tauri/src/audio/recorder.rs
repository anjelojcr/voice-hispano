use crate::models::RecordingItem;
use std::fs::File;
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

pub fn resolve_recordings_dir() -> PathBuf {
    let base = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("Documents").join("VoiceHispano").join("Grabaciones");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// Writes mono `f32` samples (-1.0..1.0) as a standard 16-bit PCM RIFF WAV file.
pub fn write_pcm16_wav(path: &Path, samples: &[f32], sample_rate: u32) -> Result<(), String> {
    if samples.is_empty() {
        return Err("La grabación está vacía.".into());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("No se pudo crear la carpeta de grabaciones: {e}"))?;
    }

    let file = File::create(path).map_err(|e| format!("No se pudo crear el archivo WAV: {e}"))?;
    let mut w = BufWriter::new(file);

    let num_channels: u16 = 1;
    let bits_per_sample: u16 = 16;
    let byte_rate = sample_rate * (num_channels as u32) * (bits_per_sample as u32 / 8);
    let block_align = num_channels * (bits_per_sample / 8);
    let data_bytes = (samples.len() as u32).saturating_mul(2);
    let riff_chunk_size = 36u32.saturating_add(data_bytes);

    let write_err = |e: std::io::Error| format!("Error escribiendo WAV: {e}");
    w.write_all(b"RIFF").map_err(write_err)?;
    w.write_all(&riff_chunk_size.to_le_bytes()).map_err(write_err)?;
    w.write_all(b"WAVE").map_err(write_err)?;
    w.write_all(b"fmt ").map_err(write_err)?;
    w.write_all(&16u32.to_le_bytes()).map_err(write_err)?; // PCM fmt chunk size
    w.write_all(&1u16.to_le_bytes()).map_err(write_err)?; // PCM format = 1
    w.write_all(&num_channels.to_le_bytes()).map_err(write_err)?;
    w.write_all(&sample_rate.to_le_bytes()).map_err(write_err)?;
    w.write_all(&byte_rate.to_le_bytes()).map_err(write_err)?;
    w.write_all(&block_align.to_le_bytes()).map_err(write_err)?;
    w.write_all(&bits_per_sample.to_le_bytes()).map_err(write_err)?;
    w.write_all(b"data").map_err(write_err)?;
    w.write_all(&data_bytes.to_le_bytes()).map_err(write_err)?;

    for &s in samples {
        let clamped = if s.is_finite() { s.clamp(-1.0, 1.0) } else { 0.0 };
        let pcm = (clamped * i16::MAX as f32).round() as i16;
        w.write_all(&pcm.to_le_bytes()).map_err(write_err)?;
    }
    w.flush().map_err(write_err)?;
    Ok(())
}

/// Reads sample_rate and duration quickly from a standard 44-byte PCM WAV header.
fn probe_wav_meta(path: &Path, file_size: u64) -> (u32, f32) {
    let mut header = [0u8; 44];
    if let Ok(mut f) = File::open(path) {
        if f.read_exact(&mut header).is_ok() && &header[0..4] == b"RIFF" && &header[8..12] == b"WAVE" {
            let sr = u32::from_le_bytes([header[24], header[25], header[26], header[27]]);
            let byte_rate = u32::from_le_bytes([header[28], header[29], header[30], header[31]]);
            let data_bytes = file_size.saturating_sub(44);
            let dur = if byte_rate > 0 {
                data_bytes as f32 / byte_rate as f32
            } else {
                0.0
            };
            return (sr.max(8_000), dur);
        }
    }
    (48_000, 0.0)
}

pub fn scan_recordings(dir: &Path) -> Vec<RecordingItem> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut items = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let is_wav = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("wav"))
            .unwrap_or(false);
        if !is_wav {
            continue;
        }
        let meta = entry.metadata().ok();
        let size_bytes = meta.as_ref().map(|m| m.len()).unwrap_or(0);
        let created_ms = meta
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let (sample_rate, duration_sec) = probe_wav_meta(&path, size_bytes);
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Grabación")
            .to_string();
        let path_str = path.to_string_lossy().to_string();
        items.push(RecordingItem {
            id: path_str.clone(),
            name,
            path: path_str,
            duration_sec,
            sample_rate,
            size_bytes,
            created_ms,
        });
    }
    items.sort_by(|a, b| b.created_ms.cmp(&a.created_ms));
    items
}

/// Safely deletes a `.wav` file only if it resides strictly inside the recordings directory.
pub fn delete_recording_in_dir(dir: &Path, target: &Path) -> Result<(), String> {
    let canon_dir = std::fs::canonicalize(dir)
        .map_err(|e| format!("Carpeta de grabaciones inválida: {e}"))?;
    let canon_target = std::fs::canonicalize(target)
        .map_err(|e| format!("Archivo de grabación no encontrado: {e}"))?;
    if !canon_target.starts_with(&canon_dir) {
        return Err("Ruta fuera de la carpeta de grabaciones no permitida.".into());
    }
    if !canon_target
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("wav"))
        .unwrap_or(false)
    {
        return Err("Solo se permite eliminar grabaciones .wav.".into());
    }
    std::fs::remove_file(&canon_target)
        .map_err(|e| format!("No se pudo eliminar la grabación: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::soundboard::decode_audio_file;
    use std::f32::consts::PI;

    #[test]
    fn wav_write_and_decode_round_trip() {
        let sr = 48_000;
        let samples: Vec<f32> = (0..4800)
            .map(|i| (2.0 * PI * 440.0 * i as f32 / sr as f32).sin() * 0.5)
            .collect();
        let tmp = std::env::temp_dir().join("voicehispano_test_roundtrip.wav");
        write_pcm16_wav(&tmp, &samples, sr).expect("wav write");
        let (decoded, dur) = decode_audio_file(&tmp, sr).expect("wav decode");
        let _ = std::fs::remove_file(&tmp);

        assert_eq!(decoded.len(), samples.len());
        assert!((dur - 0.1).abs() < 0.01);
        assert!((decoded[100] - samples[100]).abs() < 1e-3);
    }
}
