mod audio;
mod models;

use audio::engine::AudioEngineHandle;
use audio::tts::{curated_tts_voices, synthesize_tts};
use models::{
    builtin_presets, resolve_models_dir, scan_ai_models, AiModelInfo, AudioDevicesResponse,
    DspParams, EngineStatus, OverlayConfig, ShortcutInfo, SoundItem, TtsSpeakResult, TtsVoiceInfo,
    VoicePreset,
};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, State, WebviewUrl, WebviewWindowBuilder,
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

struct AppState {
    engine: Arc<AudioEngineHandle>,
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
fn list_ai_models() -> Vec<AiModelInfo> {
    let dir = resolve_models_dir();
    scan_ai_models(&dir)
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
            select_ai_model,
            get_overlay_config,
            set_overlay_config,
            get_shortcuts,
            set_favorite_presets
        ])
        .run(tauri::generate_context!())
        .expect("error while running VoiceHispano Tauri application");
}
