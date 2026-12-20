mod audio;
mod models;

use audio::engine::AudioEngineHandle;
use audio::tts::{curated_tts_voices, synthesize_tts};
use models::{
    builtin_presets, resolve_models_dir, scan_ai_models, AiModelInfo, AudioDevicesResponse,
    DspParams, EngineStatus, SoundItem, TtsSpeakResult, TtsVoiceInfo, VoicePreset,
};
use std::sync::Arc;
use std::time::Duration;
use tauri::{Emitter, State};

struct AppState {
    engine: Arc<AudioEngineHandle>,
}

#[tauri::command]
fn list_audio_devices(state: State<'_, AppState>) -> Result<AudioDevicesResponse, String> {
    state.engine.list_devices()
}

#[tauri::command]
fn get_presets() -> Vec<VoicePreset> {
    builtin_presets()
}

#[tauri::command]
fn get_engine_status(state: State<'_, AppState>) -> EngineStatus {
    state.engine.status()
}

#[tauri::command]
fn start_engine(
    state: State<'_, AppState>,
    input_device: String,
    virtual_output_device: Option<String>,
    monitor_device: Option<String>,
) -> Result<EngineStatus, String> {
    state
        .engine
        .start(input_device, virtual_output_device, monitor_device)
}

#[tauri::command]
fn stop_engine(state: State<'_, AppState>) -> Result<EngineStatus, String> {
    state.engine.stop()
}

#[tauri::command]
fn apply_preset(state: State<'_, AppState>, preset_id: String) -> Result<EngineStatus, String> {
    state.engine.apply_preset(&preset_id)
}

#[tauri::command]
fn set_dsp_params(state: State<'_, AppState>, params: DspParams) -> EngineStatus {
    state.engine.set_dsp_params(params)
}

#[tauri::command]
fn set_hear_myself(state: State<'_, AppState>, enabled: bool) -> EngineStatus {
    state.engine.set_hear_myself(enabled)
}

#[tauri::command]
fn set_mic_muted(state: State<'_, AppState>, muted: bool) -> EngineStatus {
    state.engine.set_mic_muted(muted)
}

#[tauri::command]
fn set_volumes(
    state: State<'_, AppState>,
    mic_gain: f32,
    soundboard_gain: f32,
) -> EngineStatus {
    state.engine.set_volumes(mic_gain, soundboard_gain)
}

#[tauri::command]
fn list_sounds(state: State<'_, AppState>) -> Vec<SoundItem> {
    state.engine.list_sounds()
}

#[tauri::command]
fn add_sound(state: State<'_, AppState>, path: String) -> Result<SoundItem, String> {
    state.engine.add_sound(&path)
}

#[tauri::command]
fn play_sound(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.engine.play_sound(&id)
}

#[tauri::command]
fn stop_all_sounds(state: State<'_, AppState>) {
    state.engine.stop_all_sounds();
}

#[tauri::command]
fn remove_sound(state: State<'_, AppState>, id: String) {
    state.engine.remove_sound(&id);
}

#[tauri::command]
fn play_test_tone(state: State<'_, AppState>, output_device: Option<String>) -> Result<(), String> {
    state.engine.play_test_tone(output_device)
}

#[tauri::command]
fn list_tts_voices() -> Vec<TtsVoiceInfo> {
    curated_tts_voices()
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn speak_tts(
    state: State<'_, AppState>,
    text: String,
    voice_id: String,
    rate: i32,
    pitch: i32,
    preset_id: Option<String>,
    save_to_soundboard: bool,
    fallback_output: Option<String>,
) -> Result<TtsSpeakResult, String> {
    let engine = Arc::clone(&state.engine);
    let sr = engine.current_sample_rate();
    let text_clone = text.clone();

    let (samples, duration_sec, engine_used) = tauri::async_runtime::spawn_blocking(move || {
        synthesize_tts(&text_clone, &voice_id, rate, pitch, preset_id.as_deref(), sr)
    })
    .await
    .map_err(|e| format!("Error interno de hilo TTS: {e}"))??;

    let saved_sound = if save_to_soundboard {
        let short_name: String = text.trim().chars().take(28).collect();
        let label = format!("TTS: {short_name}");
        Some(engine.insert_sound_samples(label, "tts://generado".into(), samples.clone(), duration_sec))
    } else {
        None
    };

    engine.play_samples(Arc::new(samples), 1.0, fallback_output)?;

    Ok(TtsSpeakResult {
        duration_sec,
        engine_used,
        saved_sound,
    })
}

#[tauri::command]
fn list_ai_models() -> Vec<AiModelInfo> {
    let dir = resolve_models_dir();
    scan_ai_models(&dir)
}

#[tauri::command]
fn select_ai_model(state: State<'_, AppState>, model_id: Option<String>) -> EngineStatus {
    state.engine.select_ai_model(model_id)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let engine = Arc::new(AudioEngineHandle::new());
    let meter_engine = Arc::clone(&engine);

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(AppState { engine })
        .setup(move |app| {
            let handle = app.handle().clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_millis(50));
                let _ = handle.emit("audio-meter", meter_engine.meter_snapshot());
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_audio_devices,
            get_presets,
            get_engine_status,
            start_engine,
            stop_engine,
            apply_preset,
            set_dsp_params,
            set_hear_myself,
            set_mic_muted,
            set_volumes,
            list_sounds,
            add_sound,
            play_sound,
            stop_all_sounds,
            remove_sound,
            play_test_tone,
            list_tts_voices,
            speak_tts,
            list_ai_models,
            select_ai_model
        ])
        .run(tauri::generate_context!())
        .expect("error while running VoiceHispano Tauri application");
}
