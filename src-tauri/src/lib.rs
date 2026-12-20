mod audio;
mod models;

use audio::elevenlabs::ElevenLabsClient;
use audio::engine::AudioEngineHandle;
use audio::recorder::resolve_recordings_dir;
use audio::tts::{curated_tts_voices, synthesize_tts};
use models::{
    builtin_presets, resolve_models_dir, scan_ai_models, AiModelInfo, AudioCleanupConfig,
    AudioDevicesResponse, DspParams, ElevenLabsStatus, ElevenLabsVoice, EngineStatus,
    OverlayConfig, RecordingItem, ShortcutInfo, SoundItem, StopRecordingResult, TtsSpeakResult,
    TtsVoiceInfo, VoicePreset,
};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, State, WebviewUrl, WebviewWindowBuilder,
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

struct AppState {
    engine: Arc<AudioEngineHandle>,
    elevenlabs: Arc<ElevenLabsClient>,
    overlay: Mutex<OverlayConfig>,
    shortcuts: Mutex<Vec<ShortcutInfo>>,
    favorite_presets: Mutex<Vec<String>>,
}

fn broadcast_status(app: &AppHandle, status: &EngineStatus) {
    let _ = app.emit("engine-status", status);
}

fn position_overlay_window(app: &AppHandle, cfg: &OverlayConfig) -> Result<(), String> {
    let win = if let Some(existing) = app.get_webview_window("overlay") {
        existing
    } else {
        WebviewWindowBuilder::new(
            app,
            "overlay",
            WebviewUrl::App("index.html?mode=overlay".into()),
        )
        .title("VoiceHispano Overlay")
        .inner_size(310.0, 66.0)
        .resizable(false)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .shadow(false)
        .focused(false)
        .visible(false)
        .build()
        .map_err(|e| format!("No se pudo crear la ventana de superposición: {e}"))?
    };

    let _ = win.set_always_on_top(true);
    let _ = win.set_ignore_cursor_events(cfg.click_through);

    if let Ok(Some(monitor)) = win.current_monitor().or_else(|_| app.primary_monitor()) {
        let size = monitor.size();
        let pos = monitor.position();
        let scale = monitor.scale_factor();
        let w = (310.0 * scale) as i32;
        let h = (66.0 * scale) as i32;
        let margin = (22.0 * scale) as i32;
        let bottom_margin = (68.0 * scale) as i32;

        let (x, y) = match cfg.position.as_str() {
            "top-right" => (pos.x + size.width as i32 - w - margin, pos.y + margin),
            "bottom-left" => (pos.x + margin, pos.y + size.height as i32 - h - bottom_margin),
            "bottom-right" => (
                pos.x + size.width as i32 - w - margin,
                pos.y + size.height as i32 - h - bottom_margin,
            ),
            _ => (pos.x + margin, pos.y + margin),
        };
        let _ = win.set_position(PhysicalPosition::new(x, y));
    }

    if cfg.enabled {
        let _ = win.show();
    } else {
        let _ = win.hide();
    }
    Ok(())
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
    app: AppHandle,
    state: State<'_, AppState>,
    input_device: String,
    virtual_output_device: Option<String>,
    monitor_device: Option<String>,
) -> Result<EngineStatus, String> {
    let st = state
        .engine
        .start(input_device, virtual_output_device, monitor_device)?;
    broadcast_status(&app, &st);
    Ok(st)
}

#[tauri::command]
fn stop_engine(app: AppHandle, state: State<'_, AppState>) -> Result<EngineStatus, String> {
    let st = state.engine.stop()?;
    broadcast_status(&app, &st);
    Ok(st)
}

#[tauri::command]
fn apply_preset(
    app: AppHandle,
    state: State<'_, AppState>,
    preset_id: String,
) -> Result<EngineStatus, String> {
    let st = state.engine.apply_preset(&preset_id)?;
    broadcast_status(&app, &st);
    Ok(st)
}

#[tauri::command]
fn set_dsp_params(app: AppHandle, state: State<'_, AppState>, params: DspParams) -> EngineStatus {
    let st = state.engine.set_dsp_params(params);
    broadcast_status(&app, &st);
    st
}

#[tauri::command]
fn set_cleanup_config(
    app: AppHandle,
    state: State<'_, AppState>,
    cleanup: AudioCleanupConfig,
) -> EngineStatus {
    let st = state.engine.set_cleanup_config(cleanup);
    broadcast_status(&app, &st);
    st
}

#[tauri::command]
fn set_hear_myself(app: AppHandle, state: State<'_, AppState>, enabled: bool) -> EngineStatus {
    let st = state.engine.set_hear_myself(enabled);
    broadcast_status(&app, &st);
    st
}

#[tauri::command]
fn set_mic_muted(app: AppHandle, state: State<'_, AppState>, muted: bool) -> EngineStatus {
    let st = state.engine.set_mic_muted(muted);
    broadcast_status(&app, &st);
    st
}

#[tauri::command]
fn set_volumes(
    app: AppHandle,
    state: State<'_, AppState>,
    mic_gain: f32,
    soundboard_gain: f32,
) -> EngineStatus {
    let st = state.engine.set_volumes(mic_gain, soundboard_gain);
    broadcast_status(&app, &st);
    st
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
        Some(engine.insert_sound_samples(
            label,
            "tts://generado".into(),
            samples.clone(),
            duration_sec,
        ))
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
fn elevenlabs_status(state: State<'_, AppState>) -> ElevenLabsStatus {
    state.elevenlabs.status()
}

#[tauri::command]
async fn elevenlabs_set_key(
    state: State<'_, AppState>,
    api_key: String,
) -> Result<Vec<ElevenLabsVoice>, String> {
    let el = Arc::clone(&state.elevenlabs);
    tauri::async_runtime::spawn_blocking(move || el.set_api_key(&api_key))
        .await
        .map_err(|e| format!("Error interno conectando con ElevenLabs: {e}"))?
}

#[tauri::command]
fn elevenlabs_clear_key(state: State<'_, AppState>) -> ElevenLabsStatus {
    state.elevenlabs.clear_api_key()
}

#[tauri::command]
async fn elevenlabs_list_voices(
    state: State<'_, AppState>,
    force_refresh: bool,
) -> Result<Vec<ElevenLabsVoice>, String> {
    let el = Arc::clone(&state.elevenlabs);
    tauri::async_runtime::spawn_blocking(move || el.list_voices(force_refresh))
        .await
        .map_err(|e| format!("Error interno listando voces de ElevenLabs: {e}"))?
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn speak_elevenlabs(
    state: State<'_, AppState>,
    text: String,
    voice_id: String,
    voice_name: Option<String>,
    model_id: String,
    preset_id: Option<String>,
    save_to_soundboard: bool,
    fallback_output: Option<String>,
) -> Result<TtsSpeakResult, String> {
    let engine = Arc::clone(&state.engine);
    let el = Arc::clone(&state.elevenlabs);
    let sr = engine.current_sample_rate();
    let text_clone = text.clone();
    let model_label = if model_id == "eleven_multilingual_v2" {
        "ElevenLabs Multilingual v2"
    } else {
        "ElevenLabs Flash v2.5"
    };

    let (samples, duration_sec) = tauri::async_runtime::spawn_blocking(move || {
        el.synthesize(&voice_id, &model_id, &text_clone, preset_id.as_deref(), sr)
    })
    .await
    .map_err(|e| format!("Error interno en ElevenLabs TTS: {e}"))??;

    let saved_sound = if save_to_soundboard {
        let short_name: String = text.trim().chars().take(24).collect();
        let label = match voice_name {
            Some(ref n) if !n.trim().is_empty() => format!("EL ({n}): {short_name}"),
            _ => format!("ElevenLabs: {short_name}"),
        };
        Some(engine.insert_sound_samples(
            label,
            "elevenlabs://generado".into(),
            samples.clone(),
            duration_sec,
        ))
    } else {
        None
    };

    engine.play_samples(Arc::new(samples), 1.0, fallback_output)?;

    Ok(TtsSpeakResult {
        duration_sec,
        engine_used: model_label.into(),
        saved_sound,
    })
}

#[tauri::command]
fn list_ai_models() -> Vec<AiModelInfo> {
    let dir = resolve_models_dir();
    scan_ai_models(&dir)
}

#[tauri::command]
fn import_ai_model(source_path: String) -> Result<AiModelInfo, String> {
    let src = std::path::Path::new(&source_path);
    let is_onnx = src
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("onnx"))
        .unwrap_or(false);
    if !is_onnx {
        return Err("Solo se admiten modelos en formato .onnx.".into());
    }
    let file_name = src
        .file_name()
        .ok_or_else(|| "Nombre de archivo inválido.".to_string())?;
    let models_dir = resolve_models_dir();
    std::fs::create_dir_all(&models_dir)
        .map_err(|e| format!("No se pudo preparar la carpeta models/: {e}"))?;
    let dest = models_dir.join(file_name);
    if src != dest {
        std::fs::copy(src, &dest)
            .map_err(|e| format!("No se pudo copiar el modelo .onnx: {e}"))?;
    }
    let size_bytes = std::fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);
    let name = dest
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Modelo ONNX")
        .to_string();
    let path_str = dest.to_string_lossy().to_string();
    Ok(AiModelInfo {
        id: path_str.clone(),
        name,
        path: path_str,
        size_bytes,
        backend_compiled: cfg!(feature = "ai-onnx"),
    })
}

#[tauri::command]
fn select_ai_model(
    app: AppHandle,
    state: State<'_, AppState>,
    model_id: Option<String>,
) -> EngineStatus {
    let st = state.engine.select_ai_model(model_id);
    broadcast_status(&app, &st);
    st
}

#[tauri::command]
fn get_overlay_config(state: State<'_, AppState>) -> OverlayConfig {
    state.overlay.lock().unwrap().clone()
}

#[tauri::command]
fn set_overlay_config(
    app: AppHandle,
    state: State<'_, AppState>,
    config: OverlayConfig,
) -> Result<OverlayConfig, String> {
    position_overlay_window(&app, &config)?;
    *state.overlay.lock().unwrap() = config.clone();
    let _ = app.emit("overlay-config", &config);
    Ok(config)
}

#[tauri::command]
fn get_shortcuts(state: State<'_, AppState>) -> Vec<ShortcutInfo> {
    state.shortcuts.lock().unwrap().clone()
}

#[tauri::command]
fn set_favorite_presets(state: State<'_, AppState>, ids: Vec<String>) {
    *state.favorite_presets.lock().unwrap() = ids;
}

#[tauri::command]
fn start_recording(app: AppHandle, state: State<'_, AppState>) -> Result<EngineStatus, String> {
    let st = state.engine.start_recording()?;
    broadcast_status(&app, &st);
    Ok(st)
}

#[tauri::command]
fn stop_recording(
    app: AppHandle,
    state: State<'_, AppState>,
    save_to_soundboard: bool,
    custom_name: Option<String>,
) -> Result<StopRecordingResult, String> {
    let res = state.engine.stop_recording(save_to_soundboard, custom_name)?;
    let st = state.engine.status();
    broadcast_status(&app, &st);
    let _ = app.emit("recording-saved", &res);
    Ok(res)
}

#[tauri::command]
fn list_recordings(state: State<'_, AppState>) -> Vec<RecordingItem> {
    state.engine.list_recordings()
}

#[tauri::command]
fn play_recording(
    state: State<'_, AppState>,
    path: String,
    fallback_output: Option<String>,
) -> Result<(), String> {
    state.engine.play_recording(&path, fallback_output)
}

#[tauri::command]
fn delete_recording(state: State<'_, AppState>, path: String) -> Result<(), String> {
    state.engine.delete_recording(&path)
}

#[tauri::command]
fn get_recordings_dir() -> String {
    resolve_recordings_dir().to_string_lossy().to_string()
}

#[tauri::command]
fn open_recordings_folder() -> Result<(), String> {
    let dir = resolve_recordings_dir();
    #[cfg(windows)]
    {
        std::process::Command::new("explorer")
            .arg(&dir)
            .spawn()
            .map_err(|e| format!("No se pudo abrir la carpeta: {e}"))?;
    }
    Ok(())
}

fn register_default_shortcuts(app: &AppHandle) -> Vec<ShortcutInfo> {
    let defs: Vec<(&str, &str, &str, &str, Shortcut)> = vec![
        (
            "mute",
            "Silenciar / Reactivar micrófono",
            "Ctrl + Shift + M",
            "Corta o reactiva tu micrófono sin salir de Zoom, Discord o tu juego.",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyM),
        ),
        (
            "bypass",
            "Activar / Pausar efectos DSP",
            "Ctrl + Shift + B",
            "Alterna entre la voz modificada y tu voz natural limpia.",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyB),
        ),
        (
            "hear",
            "Escucharme (Hear Myself)",
            "Ctrl + Shift + H",
            "Enciende o apaga el retorno de tu voz en auriculares.",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyH),
        ),
        (
            "overlay",
            "Mostrar / Ocultar Superposición",
            "Ctrl + Shift + O",
            "Muestra u oculta el indicador flotante siempre encima.",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyO),
        ),
        (
            "wheel",
            "Abrir Rueda Rápida de Voces",
            "Ctrl + Shift + R",
            "Abre el selector radial rápido de tus voces favoritas.",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyR),
        ),
        (
            "stop_sounds",
            "Detener Soundboard / TTS",
            "Ctrl + Shift + S",
            "Detiene al instante cualquier audio del Soundboard o Texto a Voz.",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyS),
        ),
        (
            "record",
            "Iniciar / Detener Grabación (.WAV)",
            "Ctrl + Shift + G",
            "Graba tu voz modificada en WAV desde cualquier llamada o juego.",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyG),
        ),
        (
            "noise",
            "Anulación de Ruido IA (RNNoise)",
            "Ctrl + Shift + N",
            "Activa o desactiva la cancelación neuronal de ruido de fondo en vivo.",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyN),
        ),
        (
            "fav_1",
            "Voz Favorita #1",
            "Ctrl + Shift + 1",
            "Activa inmediatamente tu primera voz marcada con estrella.",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::Digit1),
        ),
        (
            "fav_2",
            "Voz Favorita #2",
            "Ctrl + Shift + 2",
            "Activa inmediatamente tu segunda voz favorita.",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::Digit2),
        ),
        (
            "fav_3",
            "Voz Favorita #3",
            "Ctrl + Shift + 3",
            "Activa inmediatamente tu tercera voz favorita.",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::Digit3),
        ),
        (
            "fav_4",
            "Voz Favorita #4",
            "Ctrl + Shift + 4",
            "Activa inmediatamente tu cuarta voz favorita.",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::Digit4),
        ),
    ];

    let mut out = Vec::with_capacity(defs.len());
    for (id, label, keys, desc, sc) in defs {
        let ok = app.global_shortcut().register(sc).is_ok();
        out.push(ShortcutInfo {
            id: id.into(),
            label: label.into(),
            keys: keys.into(),
            description: desc.into(),
            registered: ok,
        });
    }
    out
}

fn handle_global_shortcut(app: &AppHandle, shortcut: &Shortcut) {
    let state = app.state::<AppState>();
    let cs = Some(Modifiers::CONTROL | Modifiers::SHIFT);

    if *shortcut == Shortcut::new(cs, Code::KeyM) {
        let muted = !state.engine.status().mic_muted;
        let st = state.engine.set_mic_muted(muted);
        broadcast_status(app, &st);
    } else if *shortcut == Shortcut::new(cs, Code::KeyB) {
        let mut p = state.engine.status().dsp_params;
        p.enabled = !p.enabled;
        let st = state.engine.set_dsp_params(p);
        broadcast_status(app, &st);
    } else if *shortcut == Shortcut::new(cs, Code::KeyH) {
        let hear = !state.engine.status().hear_myself;
        let st = state.engine.set_hear_myself(hear);
        broadcast_status(app, &st);
    } else if *shortcut == Shortcut::new(cs, Code::KeyO) {
        let mut cfg = state.overlay.lock().unwrap().clone();
        cfg.enabled = !cfg.enabled;
        if position_overlay_window(app, &cfg).is_ok() {
            *state.overlay.lock().unwrap() = cfg.clone();
            let _ = app.emit("overlay-config", &cfg);
        }
    } else if *shortcut == Shortcut::new(cs, Code::KeyR) {
        if let Some(main_win) = app.get_webview_window("main") {
            let _ = main_win.unminimize();
            let _ = main_win.show();
            let _ = main_win.set_focus();
        }
        let _ = app.emit("toggle-wheel", ());
    } else if *shortcut == Shortcut::new(cs, Code::KeyS) {
        state.engine.stop_all_sounds();
    } else if *shortcut == Shortcut::new(cs, Code::KeyG) {
        if state.engine.status().recording {
            if let Ok(res) = state.engine.stop_recording(false, None) {
                let st = state.engine.status();
                broadcast_status(app, &st);
                let _ = app.emit("recording-saved", &res);
            }
        } else if let Ok(st) = state.engine.start_recording() {
            broadcast_status(app, &st);
        }
    } else if *shortcut == Shortcut::new(cs, Code::KeyN) {
        let mut c = state.engine.status().cleanup;
        c.noise_suppression = !c.noise_suppression;
        let st = state.engine.set_cleanup_config(c);
        broadcast_status(app, &st);
    } else {
        let idx = if *shortcut == Shortcut::new(cs, Code::Digit1) {
            Some(0)
        } else if *shortcut == Shortcut::new(cs, Code::Digit2) {
            Some(1)
        } else if *shortcut == Shortcut::new(cs, Code::Digit3) {
            Some(2)
        } else if *shortcut == Shortcut::new(cs, Code::Digit4) {
            Some(3)
        } else {
            None
        };
        if let Some(i) = idx {
            let fav_id = state.favorite_presets.lock().unwrap().get(i).cloned();
            if let Some(pid) = fav_id {
                if let Ok(st) = state.engine.apply_preset(&pid) {
                    broadcast_status(app, &st);
                }
            }
        }
    }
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
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        handle_global_shortcut(app, shortcut);
                    }
                })
                .build(),
        )
        .manage(AppState {
            engine,
            elevenlabs: Arc::new(ElevenLabsClient::new()),
            overlay: Mutex::new(OverlayConfig::default()),
            shortcuts: Mutex::new(Vec::new()),
            favorite_presets: Mutex::new(vec![
                "clean".into(),
                "broadcaster".into(),
                "giant_deep".into(),
                "robot_vocoder".into(),
            ]),
        })
        .setup(move |app| {
            let registered = register_default_shortcuts(app.handle());
            *app.state::<AppState>().shortcuts.lock().unwrap() = registered;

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
            set_cleanup_config,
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
            elevenlabs_status,
            elevenlabs_set_key,
            elevenlabs_clear_key,
            elevenlabs_list_voices,
            speak_elevenlabs,
            list_ai_models,
            import_ai_model,
            select_ai_model,
            get_overlay_config,
            set_overlay_config,
            get_shortcuts,
            set_favorite_presets,
            start_recording,
            stop_recording,
            list_recordings,
            play_recording,
            delete_recording,
            get_recordings_dir,
            open_recordings_folder
        ])
        .run(tauri::generate_context!())
        .expect("error while running VoiceHispano Tauri application");
}
