use crate::audio::dsp::{soft_limit, DspChain};
use crate::audio::soundboard::{decode_audio_bytes, decode_audio_file};
use crate::models::{builtin_presets, TtsVoiceInfo};
use msedge_tts::tts::{client::connect, SpeechConfig};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

pub fn curated_tts_voices() -> Vec<TtsVoiceInfo> {
    vec![
        TtsVoiceInfo {
            id: "es-PE-AlexNeural".into(),
            name: "Alex (Perú)".into(),
            locale: "es-PE".into(),
            region: "Perú".into(),
            gender: "Masculino".into(),
            style: "Natural / Conversacional".into(),
            engine: "Edge Neural IA".into(),
        },
        TtsVoiceInfo {
            id: "es-PE-CamilaNeural".into(),
            name: "Camila (Perú)".into(),
            locale: "es-PE".into(),
            region: "Perú".into(),
            gender: "Femenino".into(),
            style: "Natural / Clara".into(),
            engine: "Edge Neural IA".into(),
        },
        TtsVoiceInfo {
            id: "es-MX-JorgeNeural".into(),
            name: "Jorge (México)".into(),
            locale: "es-MX".into(),
            region: "México".into(),
            gender: "Masculino".into(),
            style: "Narrador / Streamer".into(),
            engine: "Edge Neural IA".into(),
        },
        TtsVoiceInfo {
            id: "es-MX-DaliaNeural".into(),
            name: "Dalia (México)".into(),
            locale: "es-MX".into(),
            region: "México".into(),
            gender: "Femenino".into(),
            style: "Expresiva / Locución".into(),
            engine: "Edge Neural IA".into(),
        },
        TtsVoiceInfo {
            id: "es-MX-LibertoNeural".into(),
            name: "Liberto (México Grave)".into(),
            locale: "es-MX".into(),
            region: "México".into(),
            gender: "Masculino".into(),
            style: "Locutor Profundo".into(),
            engine: "Edge Neural IA".into(),
        },
        TtsVoiceInfo {
            id: "es-ES-AlvaroNeural".into(),
            name: "Álvaro (España)".into(),
            locale: "es-ES".into(),
            region: "España".into(),
            gender: "Masculino".into(),
            style: "Documental / Loquendo Pro".into(),
            engine: "Edge Neural IA".into(),
        },
        TtsVoiceInfo {
            id: "es-ES-ElviraNeural".into(),
            name: "Elvira (España)".into(),
            locale: "es-ES".into(),
            region: "España".into(),
            gender: "Femenino".into(),
            style: "Asistente / Clara".into(),
            engine: "Edge Neural IA".into(),
        },
        TtsVoiceInfo {
            id: "es-AR-TomasNeural".into(),
            name: "Tomás (Argentina)".into(),
            locale: "es-AR".into(),
            region: "Argentina".into(),
            gender: "Masculino".into(),
            style: "Río de la Plata".into(),
            engine: "Edge Neural IA".into(),
        },
        TtsVoiceInfo {
            id: "es-AR-ElenaNeural".into(),
            name: "Elena (Argentina)".into(),
            locale: "es-AR".into(),
            region: "Argentina".into(),
            gender: "Femenino".into(),
            style: "Natural / Dinámica".into(),
            engine: "Edge Neural IA".into(),
        },
        TtsVoiceInfo {
            id: "es-CO-GonzaloNeural".into(),
            name: "Gonzalo (Colombia)".into(),
            locale: "es-CO".into(),
            region: "Colombia".into(),
            gender: "Masculino".into(),
            style: "Podcast / Presentador".into(),
            engine: "Edge Neural IA".into(),
        },
        TtsVoiceInfo {
            id: "es-CO-SalomeNeural".into(),
            name: "Salomé (Colombia)".into(),
            locale: "es-CO".into(),
            region: "Colombia".into(),
            gender: "Femenino".into(),
            style: "Amigable / Natural".into(),
            engine: "Edge Neural IA".into(),
        },
        TtsVoiceInfo {
            id: "es-CL-LorenzoNeural".into(),
            name: "Lorenzo (Chile)".into(),
            locale: "es-CL".into(),
            region: "Chile".into(),
            gender: "Masculino".into(),
            style: "Natural / Directo".into(),
            engine: "Edge Neural IA".into(),
        },
        TtsVoiceInfo {
            id: "es-CL-CatalinaNeural".into(),
            name: "Catalina (Chile)".into(),
            locale: "es-CL".into(),
            region: "Chile".into(),
            gender: "Femenino".into(),
            style: "Joven / Clara".into(),
            engine: "Edge Neural IA".into(),
        },
        TtsVoiceInfo {
            id: "es-VE-SebastianNeural".into(),
            name: "Sebastián (Venezuela)".into(),
            locale: "es-VE".into(),
            region: "Venezuela".into(),
            gender: "Masculino".into(),
            style: "Cálido / Natural".into(),
            engine: "Edge Neural IA".into(),
        },
        TtsVoiceInfo {
            id: "es-VE-PaolaNeural".into(),
            name: "Paola (Venezuela)".into(),
            locale: "es-VE".into(),
            region: "Venezuela".into(),
            gender: "Femenino".into(),
            style: "Expresiva".into(),
            engine: "Edge Neural IA".into(),
        },
        TtsVoiceInfo {
            id: "es-EC-LuisNeural".into(),
            name: "Luis (Ecuador)".into(),
            locale: "es-EC".into(),
            region: "Ecuador".into(),
            gender: "Masculino".into(),
            style: "Claro / Neutral".into(),
            engine: "Edge Neural IA".into(),
        },
        TtsVoiceInfo {
            id: "es-BO-MarceloNeural".into(),
            name: "Marcelo (Bolivia)".into(),
            locale: "es-BO".into(),
            region: "Bolivia".into(),
            gender: "Masculino".into(),
            style: "Pausado / Serio".into(),
            engine: "Edge Neural IA".into(),
        },
        TtsVoiceInfo {
            id: "es-UY-MateoNeural".into(),
            name: "Mateo (Uruguay)".into(),
            locale: "es-UY".into(),
            region: "Uruguay".into(),
            gender: "Masculino".into(),
            style: "Río de la Plata".into(),
            engine: "Edge Neural IA".into(),
        },
        TtsVoiceInfo {
            id: "es-DO-EmilioNeural".into(),
            name: "Emilio (R. Dominicana)".into(),
            locale: "es-DO".into(),
            region: "Caribe".into(),
            gender: "Masculino".into(),
            style: "Caribeño / Dinámico".into(),
            engine: "Edge Neural IA".into(),
        },
        TtsVoiceInfo {
            id: "es-PR-VictorNeural".into(),
            name: "Víctor (Puerto Rico)".into(),
            locale: "es-PR".into(),
            region: "Caribe".into(),
            gender: "Masculino".into(),
            style: "Urbano / Natural".into(),
            engine: "Edge Neural IA".into(),
        },
        TtsVoiceInfo {
            id: "es-US-AlonsoNeural".into(),
            name: "Alonso (Latino US)".into(),
            locale: "es-US".into(),
            region: "EE.UU. Latino".into(),
            gender: "Masculino".into(),
            style: "Comercial / Tráiler".into(),
            engine: "Edge Neural IA".into(),
        },
        TtsVoiceInfo {
            id: "es-US-PalomaNeural".into(),
            name: "Paloma (Latino US)".into(),
            locale: "es-US".into(),
            region: "EE.UU. Latino".into(),
            gender: "Femenino".into(),
            style: "Asistente / Podcast".into(),
            engine: "Edge Neural IA".into(),
        },
        TtsVoiceInfo {
            id: "en-US-AndrewMultilingualNeural".into(),
            name: "Andrew (Multilingüe)".into(),
            locale: "en-US".into(),
            region: "Global".into(),
            gender: "Masculino".into(),
            style: "Bilingüe ES/EN".into(),
            engine: "Edge Neural IA".into(),
        },
        TtsVoiceInfo {
            id: "en-US-AvaMultilingualNeural".into(),
            name: "Ava (Multilingüe)".into(),
            locale: "en-US".into(),
            region: "Global".into(),
            gender: "Femenino".into(),
            style: "Ultra-Natural ES/EN".into(),
            engine: "Edge Neural IA".into(),
        },
        TtsVoiceInfo {
            id: "windows-sapi-offline".into(),
            name: "Voz Local Windows (Offline)".into(),
            locale: "es-ES".into(),
            region: "Sin internet".into(),
            gender: "Sistema".into(),
            style: "Siempre disponible sin conexión".into(),
            engine: "Windows SAPI".into(),
        },
    ]
}

/// Synthesizes text to mono PCM `f32` samples at `target_sr`.
/// Uses Edge Neural TTS first (high-quality Spanish/LatAm voices), falling back cleanly
/// to offline Windows SAPI if requested or if network is unavailable.
pub fn synthesize_tts(
    text: &str,
    voice_id: &str,
    rate: i32,
    pitch: i32,
    preset_id: Option<&str>,
    target_sr: u32,
) -> Result<(Vec<f32>, f32, String), String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err("Escribe un texto antes de generar la voz.".into());
    }
    if trimmed.chars().count() > 600 {
        return Err("El texto es demasiado largo (máximo 600 caracteres por frase).".into());
    }

    let (mut samples, duration_sec, engine_used) = if voice_id == "windows-sapi-offline" {
        let (s, d) = synthesize_windows_sapi(trimmed, rate, target_sr)?;
        (s, d, "Windows SAPI (Offline)".to_string())
    } else {
        match synthesize_edge_neural(trimmed, voice_id, rate, pitch, target_sr) {
            Ok((s, d)) => (s, d, "Edge Neural IA".to_string()),
            Err(edge_err) => {
                // Automatic resilience: if offline or Microsoft endpoint rejects, fall back to local Windows voice.
                match synthesize_windows_sapi(trimmed, rate, target_sr) {
                    Ok((s, d)) => (
                        s,
                        d,
                        format!("Windows SAPI (fallback offline; Edge: {edge_err})"),
                    ),
                    Err(sapi_err) => {
                        return Err(format!(
                            "Error generando voz IA ({edge_err}) y fallback local ({sapi_err})"
                        ));
                    }
                }
            }
        }
    };

    if let Some(pid) = preset_id {
        if pid != "clean" && !pid.is_empty() {
            if let Some(preset) = builtin_presets().into_iter().find(|p| p.id == pid) {
                apply_dsp_offline(&mut samples, target_sr, &preset.params);
            }
        }
    }

    Ok((samples, duration_sec, engine_used))
}

fn synthesize_edge_neural(
    text: &str,
    voice_id: &str,
    rate: i32,
    pitch: i32,
    target_sr: u32,
) -> Result<(Vec<f32>, f32), String> {
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let voice_name = format!(
        "Microsoft Server Speech Text to Speech Voice ({}, {})",
        voice_id.split('-').take(2).collect::<Vec<_>>().join("-"),
        voice_id.split('-').nth(2).unwrap_or("JorgeNeural")
    );
    let config = SpeechConfig {
        voice_name,
        audio_format: "audio-24khz-48kbitrate-mono-mp3".to_owned(),
        pitch: pitch.clamp(-50, 50),
        rate: rate.clamp(-50, 100),
        volume: 0,
    };

    let mut client = connect().map_err(|e| format!("Sin conexión a Edge TTS: {e}"))?;
    let synthesized = client
        .synthesize(text, &config)
        .map_err(|e| format!("Fallo en síntesis neural: {e}"))?;

    if synthesized.audio_bytes.is_empty() {
        return Err("Edge TTS devolvió audio vacío.".into());
    }

    decode_audio_bytes(synthesized.audio_bytes, "mp3", target_sr)
}

#[cfg(windows)]
fn synthesize_windows_sapi(text: &str, rate: i32, target_sr: u32) -> Result<(Vec<f32>, f32), String> {
    use std::process::Command;
    use std::time::{SystemTime, UNIX_EPOCH};

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let wav_path = std::env::temp_dir().join(format!("voicehispano_tts_{stamp}.wav"));
    let txt_path = std::env::temp_dir().join(format!("voicehispano_tts_{stamp}.txt"));
    std::fs::write(&txt_path, text)
        .map_err(|e| format!("No se pudo preparar texto temporal: {e}"))?;

    // Map percentage rate (-50..100) into SAPI Rate (-10..10) safely.
    let sapi_rate = ((rate as f32) / 15.0).round().clamp(-8.0, 8.0) as i32;
    let script = format!(
        "Add-Type -AssemblyName System.Speech; \
         $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; \
         $es = $s.GetInstalledVoices() | Where-Object {{ $_.VoiceInfo.Culture.Name -like 'es*' }} | Select-Object -First 1; \
         if ($es) {{ $s.SelectVoice($es.VoiceInfo.Name) }}; \
         $s.Rate = {sapi_rate}; \
         $s.SetOutputToWaveFile($env:VH_WAV); \
         $t = Get-Content -Raw -Encoding UTF8 $env:VH_TXT; \
         $s.Speak($t); \
         $s.Dispose()"
    );

    let out = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .env("VH_WAV", &wav_path)
        .env("VH_TXT", &txt_path)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("No se pudo invocar Windows SAPI: {e}"))?;

    let _ = std::fs::remove_file(&txt_path);
    if !out.status.success() {
        let _ = std::fs::remove_file(&wav_path);
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(format!("SAPI fallo: {}", stderr.trim()));
    }

    let decoded = decode_audio_file(&wav_path, target_sr);
    let _ = std::fs::remove_file(&wav_path);
    decoded
}

#[cfg(not(windows))]
fn synthesize_windows_sapi(_text: &str, _rate: i32, _target_sr: u32) -> Result<(Vec<f32>, f32), String> {
    Err("Windows SAPI solo está disponible en Windows.".into())
}

fn apply_dsp_offline(samples: &mut [f32], sample_rate: u32, params: &crate::models::DspParams) {
    let mut chain = DspChain::new(sample_rate);
    let mut p = *params;
    // Keep noise gate fully open during TTS synthesis so quiet syllables are never clipped.
    p.gate_threshold_db = -80.0;
    for s in samples.iter_mut() {
        let (y, _) = chain.process_sample(*s, &p);
        *s = soft_limit(y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_text() {
        let err = synthesize_tts("   ", "es-PE-AlexNeural", 0, 0, None, 48_000).unwrap_err();
        assert!(err.contains("texto"));
    }

    #[test]
    fn curated_voices_include_spanish_regions() {
        let voices = curated_tts_voices();
        assert!(voices.iter().any(|v| v.locale == "es-PE"));
        assert!(voices.iter().any(|v| v.locale == "es-MX"));
        assert!(voices.iter().any(|v| v.id == "windows-sapi-offline"));
    }
}
