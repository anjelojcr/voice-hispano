use crate::audio::dsp::{soft_limit, DspChain};
use crate::audio::soundboard::decode_audio_bytes;
use crate::models::{builtin_presets, FakeYouSessionInfo, FakeYouVoice};
use serde::Deserialize;
use serde_json::json;
use std::io::Read;
use std::sync::Mutex;
use std::thread;
use std::time::Duration;
use uuid::Uuid;

const API_BASE: &str = "https://api.fakeyou.com";
const USER_AGENT: &str = "VoiceHispano/0.5 (Desktop TTS Studio)";
const CDN_BASES: [&str; 2] = [
    "https://cdn-2.fakeyou.com",
    "https://storage.googleapis.com/vocodes-public",
];

pub struct FakeYouClient {
    cached_voices: Mutex<Vec<FakeYouVoice>>,
    session_cookie: Mutex<Option<String>>,
    username: Mutex<Option<String>>,
}

impl FakeYouClient {
    pub fn new() -> Self {
        Self {
            cached_voices: Mutex::new(Vec::new()),
            session_cookie: Mutex::new(None),
            username: Mutex::new(None),
        }
    }

    pub fn session_info(&self) -> FakeYouSessionInfo {
        let logged_in = self.session_cookie.lock().unwrap().is_some();
        let username = self.username.lock().unwrap().clone();
        FakeYouSessionInfo {
            logged_in,
            username,
        }
    }

    pub fn logout(&self) -> FakeYouSessionInfo {
        *self.session_cookie.lock().unwrap() = None;
        *self.username.lock().unwrap() = None;
        self.session_info()
    }

    /// Authenticates directly against FakeYou's `/v1/login` using the user's own account.
    /// The session cookie stays in RAM only and is never written to disk or logs.
    pub fn login(&self, username_or_email: &str, password: &str) -> Result<FakeYouSessionInfo, String> {
        let user_trimmed = username_or_email.trim();
        if user_trimmed.is_empty() || password.is_empty() {
            return Err("Ingresa tu usuario/correo y contraseña de FakeYou.com.".into());
        }

        let agent = make_agent();
        let mut resp = agent
            .post(&format!("{API_BASE}/v1/login"))
            .header("User-Agent", USER_AGENT)
            .header("Accept", "application/json")
            .send_json(json!({
                "username_or_email": user_trimmed,
                "password": password,
            }))
            .map_err(|e| format!("No se pudo conectar con FakeYou: {e}"))?;

        let status = resp.status().as_u16();
        let mut cookie_val: Option<String> = None;
        for val in resp.headers().get_all("set-cookie") {
            if let Ok(s) = val.to_str() {
                if let Some(c) = extract_session_cookie(s) {
                    cookie_val = Some(c);
                    break;
                }
            }
        }

        let body_str = resp.body_mut().read_to_string().unwrap_or_default();
        if status >= 400 {
            let reason = serde_json::from_str::<serde_json::Value>(&body_str)
                .ok()
                .and_then(|v| v.get("error_reason").and_then(|r| r.as_str()).map(String::from))
                .unwrap_or_else(|| format!("HTTP {status}"));
            return Err(format!("FakeYou rechazó el inicio de sesión: {reason}"));
        }

        let session = cookie_val.ok_or_else(|| {
            "FakeYou respondió sin cookie de sesión; verifica tus credenciales o inicia sesión en fakeyou.com.".to_string()
        })?;

        let display_name = fetch_session_username(&agent, &session)
            .unwrap_or_else(|| user_trimmed.to_string());

        *self.session_cookie.lock().unwrap() = Some(session);
        *self.username.lock().unwrap() = Some(display_name);
        Ok(self.session_info())
    }

    pub fn list_voices(&self, force_refresh: bool) -> Result<Vec<FakeYouVoice>, String> {
        if !force_refresh {
            let guard = self.cached_voices.lock().unwrap();
            if !guard.is_empty() {
                return Ok(guard.clone());
            }
        }

        let agent = make_agent();
        let mut resp = agent
            .get(&format!("{API_BASE}/tts/list"))
            .header("User-Agent", USER_AGENT)
            .header("Accept", "application/json")
            .call()
            .map_err(|e| format!("No se pudo descargar el catálogo de FakeYou: {e}"))?;

        let status = resp.status().as_u16();
        if status >= 400 {
            return Err(format!("FakeYou devolvió HTTP {status} al listar voces."));
        }

        let parsed: FyListResponse = resp
            .body_mut()
            .read_json()
            .map_err(|e| format!("Error leyendo catálogo JSON de FakeYou: {e}"))?;

        let mut voices: Vec<FakeYouVoice> = parsed
            .models
            .into_iter()
            .map(|m| {
                let lang = m.ietf_language_tag.unwrap_or_else(|| "en".into());
                let primary = m
                    .ietf_primary_language_subtag
                    .unwrap_or_else(|| lang.split('-').next().unwrap_or("en").to_string())
                    .to_lowercase();
                let (pos, tot) = m
                    .user_ratings
                    .map(|r| (r.positive_count.unwrap_or(0), r.total_count.unwrap_or(0)))
                    .unwrap_or((0, 0));
                FakeYouVoice {
                    token: m.model_token,
                    title: m.title,
                    language: lang,
                    lang_primary: primary,
                    creator: m
                        .creator_display_name
                        .or(m.creator_username)
                        .unwrap_or_else(|| "Comunidad".into()),
                    positive_ratings: pos,
                    total_ratings: tot,
                    featured: m.is_front_page_featured.unwrap_or(false),
                }
            })
            .collect();

        // Sort featured & highest-rated voices first for instant discovery.
        voices.sort_by(|a, b| {
            b.featured
                .cmp(&a.featured)
                .then_with(|| b.positive_ratings.cmp(&a.positive_ratings))
                .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
        });

        *self.cached_voices.lock().unwrap() = voices.clone();
        Ok(voices)
    }

    pub fn synthesize(
        &self,
        model_token: &str,
        text: &str,
        preset_id: Option<&str>,
        target_sr: u32,
    ) -> Result<(Vec<f32>, f32), String> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return Err("Escribe un texto antes de generar la voz con FakeYou.".into());
        }
        if trimmed.chars().count() > 450 {
            return Err("FakeYou admite hasta 450 caracteres por frase.".into());
        }
        if model_token.trim().is_empty() {
            return Err("Selecciona una voz de FakeYou primero.".into());
        }

        let cookie = self.session_cookie.lock().unwrap().clone();
        let agent = make_agent();

        let mut req = agent
            .post(&format!("{API_BASE}/tts/inference"))
            .header("User-Agent", USER_AGENT)
            .header("Accept", "application/json");
        if let Some(ref c) = cookie {
            req = req.header("Cookie", &format!("session={c}"));
        }

        let mut resp = req
            .send_json(json!({
                "uuid_idempotency_token": Uuid::new_v4().to_string(),
                "tts_model_token": model_token,
                "inference_text": trimmed,
            }))
            .map_err(|e| format!("Error enviando solicitud a FakeYou: {e}"))?;

        let status = resp.status().as_u16();
        let body_str = resp.body_mut().read_to_string().unwrap_or_default();
        if status == 429 {
            return Err(
                "FakeYou limitó las solicitudes (HTTP 429). Inicia sesión con tu cuenta de FakeYou.com arriba o espera unos segundos."
                    .into(),
            );
        }
        if status >= 400 {
            return Err(format!("FakeYou devolvió HTTP {status}: {body_str}"));
        }

        let inf: FyInferenceResponse = serde_json::from_str(&body_str)
            .map_err(|e| format!("Respuesta inválida de FakeYou: {e}"))?;

        let job_token = inf
            .inference_job_token
            .ok_or_else(|| "FakeYou no devolvió un token de trabajo.".to_string())?;

        if job_token == "synthetic_too_many_requests" {
            return Err(
                "FakeYou limitó la cola gratuita anónima (too_many_requests). Inicia sesión arriba con tu cuenta gratuita de FakeYou.com o usa el proveedor Edge Neural IA."
                    .into(),
            );
        }

        // Poll FakeYou queue up to ~48s (40 attempts x 1.2s).
        let mut wav_rel_path: Option<String> = None;
        for _ in 0..40 {
            thread::sleep(Duration::from_millis(1200));
            let mut jreq = agent
                .get(&format!("{API_BASE}/tts/job/{job_token}"))
                .header("User-Agent", USER_AGENT)
                .header("Accept", "application/json");
            if let Some(ref c) = cookie {
                jreq = jreq.header("Cookie", &format!("session={c}"));
            }
            let Ok(mut jresp) = jreq.call() else {
                continue;
            };
            let Ok(job) = jresp.body_mut().read_json::<FyJobResponse>() else {
                continue;
            };
            let st = job.state.status.as_str();
            match st {
                "complete_success" => {
                    wav_rel_path = job.state.maybe_public_bucket_wav_audio_path;
                    break;
                }
                "complete_failure" | "dead" => {
                    let detail = job
                        .state
                        .maybe_extra_status_description
                        .unwrap_or_else(|| "El servidor de FakeYou no pudo completar la voz.".into());
                    return Err(format!("FakeYou falló la generación: {detail}"));
                }
                _ => continue,
            }
        }

        let rel_path = wav_rel_path.ok_or_else(|| {
            "Tiempo agotado esperando la cola de FakeYou (48 s). Intenta de nuevo o usa una voz con menos espera.".to_string()
        })?;

        let wav_bytes = download_wav_from_cdn(&agent, &rel_path)?;
        let (mut samples, duration_sec) = decode_audio_bytes(wav_bytes, "wav", target_sr)?;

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
    let config = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(20)))
        .build();
    config.into()
}

fn fetch_session_username(agent: &ureq::Agent, cookie: &str) -> Option<String> {
    let mut resp = agent
        .get(&format!("{API_BASE}/v1/session"))
        .header("User-Agent", USER_AGENT)
        .header("Accept", "application/json")
        .header("Cookie", &format!("session={cookie}"))
        .call()
        .ok()?;
    let val: serde_json::Value = resp.body_mut().read_json().ok()?;
    val.get("user")
        .and_then(|u| u.get("display_name").or_else(|| u.get("username")))
        .and_then(|s| s.as_str())
        .map(String::from)
}

fn download_wav_from_cdn(agent: &ureq::Agent, rel_path: &str) -> Result<Vec<u8>, String> {
    let urls = build_cdn_urls(rel_path);
    let mut last_err = String::new();
    for url in urls {
        match agent.get(&url).header("User-Agent", USER_AGENT).call() {
            Ok(mut resp) if resp.status().as_u16() < 400 => {
                let mut bytes = Vec::new();
                if resp
                    .body_mut()
                    .as_reader()
                    .take(25 * 1024 * 1024)
                    .read_to_end(&mut bytes)
                    .is_ok()
                    && !bytes.is_empty()
                {
                    return Ok(bytes);
                }
            }
            Ok(resp) => last_err = format!("HTTP {} en {url}", resp.status().as_u16()),
            Err(e) => last_err = format!("{e}"),
        }
    }
    Err(format!("No se pudo descargar el audio WAV de FakeYou ({last_err})"))
}

fn build_cdn_urls(rel_path: &str) -> Vec<String> {
    if rel_path.starts_with("http://") || rel_path.starts_with("https://") {
        return vec![rel_path.to_string()];
    }
    let normalized = if rel_path.starts_with('/') {
        rel_path.to_string()
    } else {
        format!("/{rel_path}")
    };
    CDN_BASES
        .iter()
        .map(|base| format!("{base}{normalized}"))
        .collect()
}

fn extract_session_cookie(set_cookie_header: &str) -> Option<String> {
    for part in set_cookie_header.split(';') {
        let trimmed = part.trim();
        if let Some(val) = trimmed.strip_prefix("session=") {
            if !val.is_empty() {
                return Some(val.to_string());
            }
        }
    }
    None
}

#[derive(Deserialize)]
struct FyListResponse {
    models: Vec<FyRawModel>,
}

#[derive(Deserialize)]
struct FyRawModel {
    model_token: String,
    title: String,
    ietf_language_tag: Option<String>,
    ietf_primary_language_subtag: Option<String>,
    creator_display_name: Option<String>,
    creator_username: Option<String>,
    is_front_page_featured: Option<bool>,
    user_ratings: Option<FyRatings>,
}

#[derive(Deserialize)]
struct FyRatings {
    positive_count: Option<u64>,
    total_count: Option<u64>,
}

#[derive(Deserialize)]
struct FyInferenceResponse {
    inference_job_token: Option<String>,
}

#[derive(Deserialize)]
struct FyJobResponse {
    state: FyJobState,
}

#[derive(Deserialize)]
struct FyJobState {
    status: String,
    maybe_public_bucket_wav_audio_path: Option<String>,
    maybe_extra_status_description: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_session_cookie_parses_header() {
        let h = "session=eyJhbGciOi.abc123; Path=/; HttpOnly; Secure";
        assert_eq!(
            extract_session_cookie(h).as_deref(),
            Some("eyJhbGciOi.abc123")
        );
        assert_eq!(extract_session_cookie("other=123; Path=/"), None);
    }

    #[test]
    fn rejects_empty_fakeyou_text() {
        let client = FakeYouClient::new();
        let err = client
            .synthesize("weight_123", "   ", None, 48_000)
            .unwrap_err();
        assert!(err.contains("texto"));
    }

    #[test]
    fn formats_cdn_urls_cleanly() {
        let urls = build_cdn_urls("/media/foo.wav");
        assert_eq!(urls.len(), 2);
        assert_eq!(urls[0], "https://cdn-2.fakeyou.com/media/foo.wav");
        assert_eq!(
            urls[1],
            "https://storage.googleapis.com/vocodes-public/media/foo.wav"
        );
    }
}
