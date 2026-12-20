use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioDeviceInfo {
    pub id: String,
    pub name: String,
    pub is_default: bool,
    pub is_virtual: bool,
    pub sample_rate: u32,
    pub channels: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioDevicesResponse {
    pub inputs: Vec<AudioDeviceInfo>,
    pub outputs: Vec<AudioDeviceInfo>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DspParams {
    pub enabled: bool,
    /// Pitch shift in semitones (-12.0 to +12.0).
    pub pitch_semitones: f32,
    /// Tone/formant brightness tilt (-1.0 dark/deep to +1.0 bright/cartoon).
    pub tone_tilt: f32,
    /// High-pass / band-pass radio mode intensity (0.0 = off, 1.0 = full radio/megaphone).
    pub radio_mix: f32,
    /// Ring modulator frequency in Hz (20..600) for robot/vocoder voices.
    pub robot_freq_hz: f32,
    /// Ring modulator wet mix (0.0..1.0).
    pub robot_mix: f32,
    /// Soft overdrive/distortion amount (0.0..1.0).
    pub drive: f32,
    /// Schroeder reverb wet mix (0.0..1.0).
    pub reverb_mix: f32,
    /// Noise gate threshold in dBFS (-80.0 = off, -35.0 = aggressive).
    pub gate_threshold_db: f32,
    /// Secondary pitch layer (sub-octave / celestial harmony) in semitones (-12.0..12.0).
    #[serde(default)]
    pub double_pitch_semitones: f32,
    /// Secondary pitch layer mix (0.0..1.0).
    #[serde(default)]
    pub double_pitch_mix: f32,
    /// LFO chorus / vibrato / alien wobble wet mix (0.0..1.0).
    #[serde(default)]
    pub chorus_mix: f32,
    /// LFO modulation rate in Hz (0.2..12.0).
    #[serde(default = "default_chorus_rate")]
    pub chorus_rate_hz: f32,
    /// Slapback / feedback echo delay mix (0.0..1.0).
    #[serde(default)]
    pub echo_mix: f32,
    /// Echo delay time in ms (40.0..480.0).
    #[serde(default = "default_echo_ms")]
    pub echo_ms: f32,
    /// Lo-fi bitcrusher & sample-rate decimation (0.0..1.0).
    #[serde(default)]
    pub bitcrush: f32,
    /// Deep muffled low-pass filter mix for underwater/wall/space helmet (0.0..1.0).
    #[serde(default)]
    pub lowpass_mix: f32,
}

fn default_chorus_rate() -> f32 {
    1.8
}

fn default_echo_ms() -> f32 {
    210.0
}

impl Default for DspParams {
    fn default() -> Self {
        Self {
            enabled: true,
            pitch_semitones: 0.0,
            tone_tilt: 0.0,
            radio_mix: 0.0,
            robot_freq_hz: 90.0,
            robot_mix: 0.0,
            drive: 0.0,
            reverb_mix: 0.0,
            gate_threshold_db: -65.0,
            double_pitch_semitones: -12.0,
            double_pitch_mix: 0.0,
            chorus_mix: 0.0,
            chorus_rate_hz: 1.8,
            echo_mix: 0.0,
            echo_ms: 210.0,
            bitcrush: 0.0,
            lowpass_mix: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VoicePreset {
    pub id: String,
    pub name: String,
    pub category: String,
    pub description: String,
    pub accent: String,
    pub params: DspParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SoundItem {
    pub id: String,
    pub name: String,
    pub path: String,
    pub duration_sec: f32,
    pub volume: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiModelInfo {
    pub id: String,
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
    pub backend_compiled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TtsVoiceInfo {
    pub id: String,
    pub name: String,
    pub locale: String,
    pub region: String,
    pub gender: String,
    pub style: String,
    pub engine: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TtsSpeakResult {
    pub duration_sec: f32,
    pub engine_used: String,
    pub saved_sound: Option<SoundItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FakeYouVoice {
    pub token: String,
    pub title: String,
    pub language: String,
    pub lang_primary: String,
    pub creator: String,
    pub positive_ratings: u64,
    pub total_ratings: u64,
    pub featured: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FakeYouSessionInfo {
    pub logged_in: bool,
    pub username: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayConfig {
    pub enabled: bool,
    /// "top-left" | "top-right" | "bottom-left" | "bottom-right"
    pub position: String,
    pub click_through: bool,
}

impl Default for OverlayConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            position: "top-left".into(),
            click_through: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortcutInfo {
    pub id: String,
    pub label: String,
    pub keys: String,
    pub description: String,
    pub registered: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordingItem {
    pub id: String,
    pub name: String,
    pub path: String,
    pub duration_sec: f32,
    pub sample_rate: u32,
    pub size_bytes: u64,
    pub created_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StopRecordingResult {
    pub recording: RecordingItem,
    pub saved_sound: Option<SoundItem>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AudioCleanupConfig {
    /// Neural RNNoise background noise cancellation (fans, keyboard, street, room chatter).
    pub noise_suppression: bool,
    /// Wet intensity of RNNoise suppression (0.0..1.0).
    pub noise_suppression_mix: f32,
    /// Acoustic echo / laptop speaker feedback suppressor + room reverb tail gating.
    pub echo_suppression: bool,
    /// Echo & feedback suppression aggressiveness (0.0..1.0).
    pub echo_suppression_strength: f32,
    /// Smooth studio vocal compressor/leveler for Zoom, Discord and Meet.
    pub vocal_compressor: bool,
}

impl Default for AudioCleanupConfig {
    fn default() -> Self {
        Self {
            noise_suppression: true,
            noise_suppression_mix: 0.85,
            echo_suppression: true,
            echo_suppression_strength: 0.65,
            vocal_compressor: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatus {
    pub running: bool,
    pub input_device: Option<String>,
    pub virtual_output_device: Option<String>,
    pub monitor_device: Option<String>,
    pub sample_rate: u32,
    pub hear_myself: bool,
    pub mic_muted: bool,
    pub mic_gain: f32,
    pub soundboard_gain: f32,
    pub active_preset_id: String,
    pub dsp_params: DspParams,
    pub cleanup: AudioCleanupConfig,
    pub active_ai_model: Option<String>,
    pub ai_backend_compiled: bool,
    pub warning: Option<String>,
    pub recording: bool,
    pub recording_sec: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioMeterEvent {
    pub input_peak: f32,
    pub output_peak: f32,
    pub gate_open: bool,
    pub vad_prob: f32,
    pub recording: bool,
    pub recording_sec: f32,
}

fn preset(
    id: &str,
    name: &str,
    category: &str,
    description: &str,
    accent: &str,
    params: DspParams,
) -> VoicePreset {
    VoicePreset {
        id: id.into(),
        name: name.into(),
        category: category.into(),
        description: description.into(),
        accent: accent.into(),
        params,
    }
}

/// 28 original clean-room DSP voices covering Studio, Characters, Horror, Sci-Fi, Devices & Retro/Memes.
pub fn builtin_presets() -> Vec<VoicePreset> {
    let base = DspParams::default();
    vec![
        // ==================== ESTUDIO & MICS ====================
        preset(
            "clean",
            "Voz Limpia",
            "Estudio",
            "Tu voz natural con puerta de ruido suave y limitador de estudio.",
            "#10d9a3",
            base,
        ),
        preset(
            "broadcaster",
            "Locutor Podcast",
            "Estudio",
            "Cuerpo cálido y presencia clara ideal para Zoom, Discord y streams.",
            "#f97316",
            DspParams {
                pitch_semitones: -1.0,
                tone_tilt: -0.25,
                drive: 0.14,
                reverb_mix: 0.05,
                gate_threshold_db: -60.0,
                ..base
            },
        ),
        preset(
            "streamer_pro",
            "Micrófono Streamer",
            "Estudio",
            "Presencia cristalina con realce de brillo y control dinámico.",
            "#38bdf8",
            DspParams {
                tone_tilt: 0.35,
                drive: 0.1,
                reverb_mix: 0.03,
                gate_threshold_db: -58.0,
                ..base
            },
        ),
        preset(
            "narrator_epic",
            "Narrador de Tráiler",
            "Estudio",
            "Voz cinematográfica profunda con sub-octava sutil y sala amplia.",
            "#6366f1",
            DspParams {
                pitch_semitones: -3.5,
                tone_tilt: -0.5,
                drive: 0.16,
                reverb_mix: 0.24,
                double_pitch_semitones: -12.0,
                double_pitch_mix: 0.22,
                gate_threshold_db: -58.0,
                ..base
            },
        ),
        preset(
            "trash_mic",
            "Micrófono Roto",
            "Estudio",
            "Clásico meme de micrófono barato saturado y comprimido.",
            "#ef4444",
            DspParams {
                tone_tilt: 0.5,
                radio_mix: 0.85,
                drive: 0.92,
                bitcrush: 0.58,
                gate_threshold_db: -52.0,
                ..base
            },
        ),
        // ==================== PERSONAJES ====================
        preset(
            "cartoon_high",
            "Caricatura Clásica",
            "Personajes",
            "Tono agudo y expresivo estilo dibujo animado clásico.",
            "#facc15",
            DspParams {
                pitch_semitones: 5.5,
                tone_tilt: 0.65,
                drive: 0.08,
                reverb_mix: 0.06,
                gate_threshold_db: -58.0,
                ..base
            },
        ),
        preset(
            "anime_bright",
            "Voz Aguda / Anime",
            "Personajes",
            "Subida de pitch limpia (+4 st) con brillo suave y aire ligero.",
            "#ec4899",
            DspParams {
                pitch_semitones: 4.0,
                tone_tilt: 0.48,
                chorus_mix: 0.14,
                chorus_rate_hz: 1.4,
                reverb_mix: 0.09,
                gate_threshold_db: -58.0,
                ..base
            },
        ),
        preset(
            "kawaii_chibi",
            "Chibi / Mini",
            "Personajes",
            "Voz diminuta y brillante (+6.5 st) con chispa armónica.",
            "#f472b6",
            DspParams {
                pitch_semitones: 6.5,
                tone_tilt: 0.78,
                double_pitch_semitones: 12.0,
                double_pitch_mix: 0.15,
                echo_mix: 0.12,
                echo_ms: 95.0,
                gate_threshold_db: -58.0,
                ..base
            },
        ),
        preset(
            "chipmunk",
            "Ardilla / Helio",
            "Personajes",
            "Pitch muy agudo (+9 semitonos) como globo de helio.",
            "#fb923c",
            DspParams {
                pitch_semitones: 9.0,
                tone_tilt: 0.85,
                gate_threshold_db: -58.0,
                ..base
            },
        ),
        preset(
            "giant_deep",
            "Gigante / Coloso",
            "Personajes",
            "Voz masiva y profunda con doble capa grave y eco de montaña.",
            "#818cf8",
            DspParams {
                pitch_semitones: -5.0,
                tone_tilt: -0.65,
                drive: 0.16,
                reverb_mix: 0.28,
                double_pitch_semitones: -10.0,
                double_pitch_mix: 0.34,
                echo_mix: 0.16,
                echo_ms: 190.0,
                gate_threshold_db: -58.0,
                ..base
            },
        ),
        preset(
            "celestial",
            "Narrador Celestial",
            "Personajes",
            "Coro armónico divino con chorus ancho y reverberación etérea.",
            "#fcd34d",
            DspParams {
                pitch_semitones: -1.5,
                tone_tilt: 0.25,
                double_pitch_semitones: 7.0,
                double_pitch_mix: 0.32,
                chorus_mix: 0.45,
                chorus_rate_hz: 0.9,
                reverb_mix: 0.62,
                echo_mix: 0.22,
                echo_ms: 280.0,
                gate_threshold_db: -58.0,
                ..base
            },
        ),
        preset(
            "elder_sage",
            "Sabio / Anciano",
            "Personajes",
            "Timbre rasgado cálido con vibrato trémulo estilo mago antiguo.",
            "#d97706",
            DspParams {
                pitch_semitones: -2.0,
                tone_tilt: -0.4,
                drive: 0.22,
                chorus_mix: 0.35,
                chorus_rate_hz: 5.4,
                reverb_mix: 0.14,
                gate_threshold_db: -58.0,
                ..base
            },
        ),
        // ==================== TERROR ====================
        preset(
            "demon",
            "Demonio / Titán",
            "Terror",
            "Subgrave infernal con octava abajo, saturación y eco oscuro.",
            "#f43f5e",
            DspParams {
                pitch_semitones: -7.0,
                tone_tilt: -0.8,
                robot_freq_hz: 42.0,
                robot_mix: 0.18,
                drive: 0.48,
                reverb_mix: 0.45,
                double_pitch_semitones: -12.0,
                double_pitch_mix: 0.42,
                gate_threshold_db: -55.0,
                ..base
            },
        ),
        preset(
            "ghost_ethereal",
            "Fantasma Etéreo",
            "Terror",
            "Espectro flotante con chorus lento, eco largo y reverb fantasmal.",
            "#a78bfa",
            DspParams {
                pitch_semitones: 2.0,
                tone_tilt: 0.3,
                chorus_mix: 0.6,
                chorus_rate_hz: 1.3,
                echo_mix: 0.45,
                echo_ms: 270.0,
                reverb_mix: 0.68,
                gate_threshold_db: -58.0,
                ..base
            },
        ),
        preset(
            "abyss_monster",
            "Monstruo Abisal",
            "Terror",
            "Criatura ultra-grave amortiguada con modulación metálica oscura.",
            "#be123c",
            DspParams {
                pitch_semitones: -9.5,
                tone_tilt: -0.9,
                robot_freq_hz: 36.0,
                robot_mix: 0.3,
                drive: 0.4,
                lowpass_mix: 0.55,
                reverb_mix: 0.5,
                gate_threshold_db: -55.0,
                ..base
            },
        ),
        preset(
            "dark_whisper",
            "Sombra / Susurro",
            "Terror",
            "Voz oscura y envolvente con filtro opaco y eco cavernoso.",
            "#94a3b8",
            DspParams {
                pitch_semitones: -3.0,
                tone_tilt: -0.5,
                lowpass_mix: 0.62,
                chorus_mix: 0.38,
                chorus_rate_hz: 0.8,
                echo_mix: 0.35,
                echo_ms: 230.0,
                reverb_mix: 0.58,
                gate_threshold_db: -60.0,
                ..base
            },
        ),
        // ==================== SCI-FI ====================
        preset(
            "robot_vocoder",
            "Androide / Cyborg",
            "Sci-Fi",
            "Modulación en anillo metálica estilo robot de ciencia ficción.",
            "#14b8a6",
            DspParams {
                pitch_semitones: -1.5,
                tone_tilt: 0.25,
                radio_mix: 0.28,
                robot_freq_hz: 115.0,
                robot_mix: 0.72,
                drive: 0.24,
                reverb_mix: 0.14,
                gate_threshold_db: -55.0,
                ..base
            },
        ),
        preset(
            "alien_cosmic",
            "Alienígena Cósmico",
            "Sci-Fi",
            "Voz extraterrestre vibrante con modulación rápida y eco espacial.",
            "#22c55e",
            DspParams {
                pitch_semitones: 3.0,
                tone_tilt: 0.4,
                robot_freq_hz: 68.0,
                robot_mix: 0.35,
                chorus_mix: 0.78,
                chorus_rate_hz: 7.8,
                echo_mix: 0.3,
                echo_ms: 175.0,
                reverb_mix: 0.28,
                gate_threshold_db: -56.0,
                ..base
            },
        ),
        preset(
            "futuristic_ai",
            "IA Futurista",
            "Sci-Fi",
            "Sintetizador vocal limpio con doblaje estéreo y brillo holográfico.",
            "#06b6d4",
            DspParams {
                tone_tilt: 0.55,
                double_pitch_semitones: 0.4,
                double_pitch_mix: 0.38,
                chorus_mix: 0.42,
                chorus_rate_hz: 2.1,
                reverb_mix: 0.22,
                gate_threshold_db: -58.0,
                ..base
            },
        ),
        preset(
            "space_suit",
            "Astronauta / Casco",
            "Sci-Fi",
            "Comunicaciones orbitales filtradas dentro de casco presurizado.",
            "#60a5fa",
            DspParams {
                tone_tilt: 0.1,
                radio_mix: 0.72,
                lowpass_mix: 0.3,
                drive: 0.2,
                echo_mix: 0.25,
                echo_ms: 115.0,
                reverb_mix: 0.18,
                gate_threshold_db: -54.0,
                ..base
            },
        ),
        // ==================== DISPOSITIVOS ====================
        preset(
            "radio_megaphone",
            "Radio / Táctico",
            "Dispositivos",
            "Filtro pasa-banda (300-3400 Hz) + saturación estilo walkie-talkie.",
            "#a3e635",
            DspParams {
                tone_tilt: 0.2,
                radio_mix: 1.0,
                drive: 0.55,
                reverb_mix: 0.05,
                gate_threshold_db: -54.0,
                ..base
            },
        ),
        preset(
            "old_phone",
            "Teléfono Antiguo",
            "Dispositivos",
            "Línea analógica retro estrecha con textura lo-fi crujiente.",
            "#eab308",
            DspParams {
                tone_tilt: 0.3,
                radio_mix: 0.95,
                drive: 0.34,
                bitcrush: 0.34,
                gate_threshold_db: -54.0,
                ..base
            },
        ),
        preset(
            "stadium_pa",
            "Megáfono / Estadio",
            "Dispositivos",
            "Altavoz de arena gigante con eco de rebote y reverberación masiva.",
            "#fb7185",
            DspParams {
                tone_tilt: 0.35,
                radio_mix: 0.65,
                drive: 0.38,
                echo_mix: 0.42,
                echo_ms: 230.0,
                reverb_mix: 0.55,
                gate_threshold_db: -55.0,
                ..base
            },
        ),
        preset(
            "underwater",
            "Bajo el Agua",
            "Dispositivos",
            "Voz sumergida y amortiguada con ondas lentas subacuáticas.",
            "#0ea5e9",
            DspParams {
                pitch_semitones: -1.5,
                tone_tilt: -0.8,
                lowpass_mix: 0.94,
                chorus_mix: 0.55,
                chorus_rate_hz: 1.7,
                reverb_mix: 0.32,
                gate_threshold_db: -58.0,
                ..base
            },
        ),
        // ==================== RETRO & MEMES ====================
        preset(
            "retro_8bit",
            "Consola 8-Bit",
            "Retro & Memes",
            "Audio pixelado estilo videojuego retro de los años 80.",
            "#d946ef",
            DspParams {
                pitch_semitones: 2.0,
                tone_tilt: 0.4,
                robot_freq_hz: 150.0,
                robot_mix: 0.2,
                bitcrush: 0.78,
                drive: 0.25,
                gate_threshold_db: -55.0,
                ..base
            },
        ),
        preset(
            "glitch_corrupt",
            "Glitch / Señal Rota",
            "Retro & Memes",
            "Transmisión corrupta con saltos de modulación rápida y bitcrush.",
            "#f43f5e",
            DspParams {
                robot_freq_hz: 210.0,
                robot_mix: 0.32,
                chorus_mix: 0.85,
                chorus_rate_hz: 10.5,
                bitcrush: 0.82,
                echo_mix: 0.32,
                echo_ms: 85.0,
                gate_threshold_db: -54.0,
                ..base
            },
        ),
        preset(
            "drunk_wobble",
            "Voz Mareada / Wobble",
            "Retro & Memes",
            "Oscilación de tono estilo meme cámara lenta / mareo.",
            "#f59e0b",
            DspParams {
                pitch_semitones: -1.5,
                tone_tilt: -0.2,
                chorus_mix: 0.95,
                chorus_rate_hz: 3.1,
                reverb_mix: 0.16,
                gate_threshold_db: -58.0,
                ..base
            },
        ),
        preset(
            "cave_reverb",
            "Cueva / Catedral",
            "Retro & Memes",
            "Reverberación monumental con eco largo de caverna profunda.",
            "#c084fc",
            DspParams {
                pitch_semitones: -1.0,
                tone_tilt: -0.15,
                drive: 0.05,
                echo_mix: 0.38,
                echo_ms: 320.0,
                reverb_mix: 0.72,
                gate_threshold_db: -58.0,
                ..base
            },
        ),
    ]
}

pub fn resolve_models_dir() -> PathBuf {
    let candidates = [
        PathBuf::from("models"),
        PathBuf::from("../models"),
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("models")))
            .unwrap_or_else(|| PathBuf::from("models")),
    ];
    for c in &candidates {
        if c.is_dir() {
            return c.clone();
        }
    }
    candidates[0].clone()
}

pub fn scan_ai_models(dir: &Path) -> Vec<AiModelInfo> {
    let backend_compiled = cfg!(feature = "ai-onnx");
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut models = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("onnx"))
            .unwrap_or(false)
        {
            let size_bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);
            let name = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Modelo ONNX")
                .to_string();
            let id = path.to_string_lossy().to_string();
            models.push(AiModelInfo {
                id,
                name,
                path: path.to_string_lossy().to_string(),
                size_bytes,
                backend_compiled,
            });
        }
    }
    models.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    models
}
