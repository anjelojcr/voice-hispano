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
    pub active_ai_model: Option<String>,
    pub ai_backend_compiled: bool,
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioMeterEvent {
    pub input_peak: f32,
    pub output_peak: f32,
    pub gate_open: bool,
}

pub fn builtin_presets() -> Vec<VoicePreset> {
    vec![
        VoicePreset {
            id: "clean".into(),
            name: "Voz Limpia".into(),
            category: "Estudio".into(),
            description: "Tu voz natural con puerta de ruido suave y limitador de estudio.".into(),
            accent: "#22d3a6".into(),
            params: DspParams::default(),
        },
        VoicePreset {
            id: "broadcaster".into(),
            name: "Locutor Podcast".into(),
            category: "Estudio".into(),
            description: "Cuerpo cálido y presencia clara ideal para Zoom, Discord y streams.".into(),
            accent: "#f97316".into(),
            params: DspParams {
                enabled: true,
                pitch_semitones: -1.0,
                tone_tilt: -0.25,
                radio_mix: 0.0,
                robot_freq_hz: 90.0,
                robot_mix: 0.0,
                drive: 0.14,
                reverb_mix: 0.05,
                gate_threshold_db: -60.0,
            },
        },
        VoicePreset {
            id: "cartoon_high".into(),
            name: "Caricatura Aguda".into(),
            category: "Personajes".into(),
            description: "Tono agudo y expresivo estilo dibujo animado clásico.".into(),
            accent: "#facc15".into(),
            params: DspParams {
                enabled: true,
                pitch_semitones: 5.5,
                tone_tilt: 0.65,
                radio_mix: 0.0,
                robot_freq_hz: 90.0,
                robot_mix: 0.0,
                drive: 0.08,
                reverb_mix: 0.06,
                gate_threshold_db: -58.0,
            },
        },
        VoicePreset {
            id: "anime_bright".into(),
            name: "Voz Aguda / Anime".into(),
            category: "Personajes".into(),
            description: "Subida de pitch limpia (+4 st) con brillo suave y eco mínimo.".into(),
            accent: "#ec4899".into(),
            params: DspParams {
                enabled: true,
                pitch_semitones: 4.0,
                tone_tilt: 0.45,
                radio_mix: 0.0,
                robot_freq_hz: 90.0,
                robot_mix: 0.0,
                drive: 0.04,
                reverb_mix: 0.08,
                gate_threshold_db: -58.0,
            },
        },
        VoicePreset {
            id: "chipmunk".into(),
            name: "Ardilla / Helio".into(),
            category: "Personajes".into(),
            description: "Pitch muy agudo (+9 semitonos) con brillo alto.".into(),
            accent: "#fb923c".into(),
            params: DspParams {
                enabled: true,
                pitch_semitones: 9.0,
                tone_tilt: 0.85,
                radio_mix: 0.0,
                robot_freq_hz: 100.0,
                robot_mix: 0.0,
                drive: 0.0,
                reverb_mix: 0.0,
                gate_threshold_db: -58.0,
            },
        },
        VoicePreset {
            id: "giant_deep".into(),
            name: "Gigante / Tráiler".into(),
            category: "Personajes".into(),
            description: "Voz profunda y grave de cine con cuerpo y eco sutil.".into(),
            accent: "#818cf8".into(),
            params: DspParams {
                enabled: true,
                pitch_semitones: -4.5,
                tone_tilt: -0.6,
                radio_mix: 0.0,
                robot_freq_hz: 70.0,
                robot_mix: 0.0,
                drive: 0.12,
                reverb_mix: 0.18,
                gate_threshold_db: -58.0,
            },
        },
        VoicePreset {
            id: "demon".into(),
            name: "Demonio / Titán".into(),
            category: "Terror".into(),
            description: "Subgrave extremo con saturación y reverberación oscura.".into(),
            accent: "#f43f5e".into(),
            params: DspParams {
                enabled: true,
                pitch_semitones: -7.5,
                tone_tilt: -0.8,
                radio_mix: 0.0,
                robot_freq_hz: 45.0,
                robot_mix: 0.22,
                drive: 0.45,
                reverb_mix: 0.42,
                gate_threshold_db: -55.0,
            },
        },
        VoicePreset {
            id: "robot_vocoder".into(),
            name: "Androide / Cyborg".into(),
            category: "Sci-Fi".into(),
            description: "Modulación en anillo metálica estilo androide futurista.".into(),
            accent: "#14b8a6".into(),
            params: DspParams {
                enabled: true,
                pitch_semitones: -1.5,
                tone_tilt: 0.25,
                radio_mix: 0.25,
                robot_freq_hz: 115.0,
                robot_mix: 0.72,
                drive: 0.25,
                reverb_mix: 0.15,
                gate_threshold_db: -55.0,
            },
        },
        VoicePreset {
            id: "radio_megaphone".into(),
            name: "Radio / Táctico".into(),
            category: "Efectos".into(),
            description: "Filtro pasa-banda (300-3400 Hz) + saturación estilo walkie.".into(),
            accent: "#a3e635".into(),
            params: DspParams {
                enabled: true,
                pitch_semitones: 0.0,
                tone_tilt: 0.2,
                radio_mix: 1.0,
                robot_freq_hz: 90.0,
                robot_mix: 0.0,
                drive: 0.55,
                reverb_mix: 0.05,
                gate_threshold_db: -55.0,
            },
        },
        VoicePreset {
            id: "cave_reverb".into(),
            name: "Cueva / Estadio".into(),
            category: "Efectos".into(),
            description: "Reverberación amplia de Schroeder para efecto épico.".into(),
            accent: "#c084fc".into(),
            params: DspParams {
                enabled: true,
                pitch_semitones: -1.0,
                tone_tilt: -0.15,
                radio_mix: 0.0,
                robot_freq_hz: 90.0,
                robot_mix: 0.0,
                drive: 0.05,
                reverb_mix: 0.65,
                gate_threshold_db: -58.0,
            },
        },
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
