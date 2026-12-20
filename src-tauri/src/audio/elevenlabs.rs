use crate::audio::dsp::{soft_limit, DspChain};
use crate::audio::soundboard::decode_audio_bytes;
use crate::models::{builtin_presets, ElevenLabsStatus, ElevenLabsVoice};
use serde::Deserialize;
use serde_json::json;
use std::collections::HashMap;
use std::io::Read;
use std::sync::Mutex;
use std::time::Duration;

const API_BASE: &str = "https://api.elevenlabs.io/v1";

pub struct ElevenLabsClient {
    api_key: Mutex<Option<String>>,
    cached_voices: Mutex<Vec<ElevenLabsVoice>>,
}

impl ElevenLabsClient {
    pub fn new() -> Self {
        Self {
            api_key: Mutex::new(None),
            cached_voices: Mutex::new(Vec::new()),
        }
    }

    pub fn status(&self) -> ElevenLabsStatus {
        let key = self.api_key.lock().unwrap();
        let count = self.cached_voices.lock().unwrap().len();
        ElevenLabsStatus {
            configured: key.is_some(),
            voices_count: count,
        }
    }

    /// Saves the user's ElevenLabs API key in memory only (never written to disk/logs)
    /// and validates it immediately by fetching their ElevenLabs voice library.
    pub fn set_api_key(&self, raw_key: &str) -> Result<Vec<ElevenLabsVoice>, String> {
        let trimmed = raw_key.trim();
        if trimmed.is_empty() {
            *self.api_key.lock().unwrap() = None;
            self.cached_voices.lock().unwrap().clear();
            return Ok(Vec::new());
        }
        let voices = fetch_voices_with_key(trimmed)?;
        *self.api_key.lock().unwrap() = Some(trimmed.to_string());
        *self.cached_voices.lock().unwrap() = voices.clone();
        Ok(voices)
    }

    pub fn clear_api_key(&self) -> ElevenLabsStatus {
        *self.api_key.lock().unwrap() = None;
        self.cached_voices.lock().unwrap().clear();
        self.status()
    }

    pub fn list_voices(&self, force_refresh: bool) -> Result<Vec<ElevenLabsVoice>, String> {
        let key = self
            .api_key
            .lock()
            .unwrap()
            .clone()
            .ok_or_else(|| "Ingresa tu API Key gratuita de ElevenLabs.io para cargar tus voces.".to_string())?;
        if !force_refresh {
            let guard = self.cached_voices.lock().unwrap();
            if !guard.is_empty() {
                return Ok(guard.clone());
            }
        }
        let voices = fetch_voices_with_key(&key)?;
        *self.cached_voices.lock().unwrap() = voices.clone();
        Ok(voices)
    }

    pub fn synthesize(
        &self,
        voice_id: &str,
        model_id: &str,
        text: &str,
        preset_id: Option<&str>,
        target_sr: u32,
    ) -> Result<(Vec<f32>, f32), String> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return Err("Escribe un texto antes de generar la voz con ElevenLabs.".into());
        }
        if trimmed.chars().count() > 600 {
            return Err("Máximo 600 caracteres por frase.".into());
        }
        if voice_id.trim().is_empty() {
            return Err("Selecciona una voz de ElevenLabs primero.".into());
        }
        let key = self
            .api_key
            .lock()
            .unwrap()
            .clone()
            .ok_or_else(|| "Conecta tu API Key de ElevenLabs arriba primero.".to_string())?;

        let selected_model = match model_id {
            "eleven_multilingual_v2" => "eleven_multilingual_v2",
            _ => "eleven_flash_v2_5",
        };

        let agent = make_agent();
        let url = format!("{API_BASE}/text-to-speech/{voice_id}?output_format=mp3_44100_128");
        let mut resp = agent
            .post(&url)
            .header("xi-api-key", &key)
            .header("Accept", "audio/mpeg")
            .send_json(json!({
                "text": trimmed,
                "model_id": selected_model,
                "voice_settings": {
                    "stability": 0.45,
                    "similarity_boost": 0.78,
                    "style": 0.25,
                    "use_speaker_boost": true
                }
            }))
            .map_err(|e| format!("Error conectando con ElevenLabs: {e}"))?;

        let status = resp.status().as_u16();
        if status >= 400 {
            let body = resp.body_mut().read_to_string().unwrap_or_default();
            return Err(parse_elevenlabs_error(status, &body));
        }

        let mut mp3_bytes = Vec::new();
        resp.body_mut()
            .as_reader()
            .take(16 * 1024 * 1024)
            .read_to_end(&mut mp3_bytes)
            .map_err(|e| format!("Error leyendo audio de ElevenLabs: {e}"))?;

        if mp3_bytes.is_empty() {
            return Err("ElevenLabs devolvió un archivo de audio vacío.".into());
        }

        let (mut samples, duration_sec) = decode_audio_bytes(mp3_bytes, "mp3", target_sr)?;

        if let Some(pid) = preset_id {
            if pid != "clean" && !pid.is_empty() {
                if let Some(preset) = builtin_presets().into_iter().find(|p| p.id == pid) {
                    let mut chain = DspChain::new(target_sr);
                    let mut p = preset.params;
                    p.gate_threshold_db = -80.0;
                    for s in &mut samples {
                        let (y, _) = chain.process_sample(*s, &p);
                        *s = soft_limit(y);
                    }
                }
            }
        }

        Ok((samples, duration_sec))
    }
}

fn make_agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(25)))
        .build()
        .into()
}

fn fetch_voices_with_key(api_key: &str) -> Result<Vec<ElevenLabsVoice>, String> {
    let agent = make_agent();
    let mut resp = agent
        .get(&format!("{API_BASE}/voices"))
        .header("xi-api-key", api_key)
        .header("Accept", "application/json")
        .call()
        .map_err(|e| format!("Error conectando con ElevenLabs: {e}"))?;

    let status = resp.status().as_u16();
    let body = resp.body_mut().read_to_string().unwrap_or_default();
    if status >= 400 {
        return Err(parse_elevenlabs_error(status, &body));
    }

    let parsed: ElVoicesResponse = serde_json::from_str(&body)
        .map_err(|e| format!("Error interpretando voces de ElevenLabs: {e}"))?;

    let mut voices: Vec<ElevenLabsVoice> = parsed
        .voices
        .into_iter()
        .map(|v| {
            let labels = v.labels.unwrap_or_default();
            let accent = labels
                .get("accent")
                .or_else(|| labels.get("language"))
                .cloned()
                .unwrap_or_else(|| "Multilingüe".into());
            let gender = labels
                .get("gender")
                .cloned()
                .unwrap_or_else(|| "Voz IA".into());
            let description = v
                .description
                .filter(|d| !d.trim().is_empty())
                .or_else(|| labels.get("description").cloned())
                .or_else(|| labels.get("use_case").cloned())
                .unwrap_or_else(|| "Voz neuronal realista".into());
            ElevenLabsVoice {
                voice_id: v.voice_id,
                name: v.name,
                category: v.category.unwrap_or_else(|| "premade".into()),
                accent,
                gender,
                description,
            }
        })
        .collect();

    // Put user's own cloned/generated/library voices first, then premade.
    voices.sort_by(|a, b| {
        let a_custom = a.category != "premade";
        let b_custom = b.category != "premade";
        b_custom
            .cmp(&a_custom)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(voices)
}

fn parse_elevenlabs_error(status: u16, body: &str) -> String {
    if status == 401 {
        return "API Key de ElevenLabs inválida o expirada (HTTP 401). Verifica tu clave en elevenlabs.io.".into();
    }
    if status == 429 {
        return "Límite de cuota o velocidad alcanzado en tu cuenta de ElevenLabs (HTTP 429).".into();
    }
    let detail = serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|v| {
            v.get("detail")
                .and_then(|d| d.get("message").or(Some(d)))
                .and_then(|m| m.as_str())
                .map(String::from)
        })
        .unwrap_or_else(|| format!("HTTP {status}"));
    format!("ElevenLabs respondió error: {detail}")
}

#[derive(Deserialize)]
struct ElVoicesResponse {
    voices: Vec<ElRawVoice>,
}

#[derive(Deserialize)]
struct ElRawVoice {
    voice_id: String,
    name: String,
    category: Option<String>,
    description: Option<String>,
    labels: Option<HashMap<String, String>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_text_without_network() {
        let c = ElevenLabsClient::new();
        let err = c
            .synthesize("voice1", "eleven_flash_v2_5", "   ", None, 48_000)
            .unwrap_err();
        assert!(err.contains("texto"));
    }

    #[test]
    fn parses_elevenlabs_401_and_json_errors() {
        assert!(parse_elevenlabs_error(401, "{}").contains("inválida"));
        let msg = parse_elevenlabs_error(
            400,
            r#"{"detail":{"status":"quota_exceeded","message":"Not enough credits"}}"#,
        );
        assert!(msg.contains("Not enough credits"));
    }
}
