use crate::audio::dsp::{
    soft_limit, AcousticCleaner, AtomicCleanupConfig, AtomicDspParams, DspChain,
};
use crate::audio::recorder::{
    delete_recording_in_dir, resolve_recordings_dir, scan_recordings, write_pcm16_wav,
};
use crate::audio::soundboard::{decode_audio_file, SoundCommand, SoundboardMixer};
use crate::models::{
    builtin_presets, AudioCleanupConfig, AudioDeviceInfo, AudioDevicesResponse, AudioMeterEvent,
    DspParams, EngineStatus, RecordingItem, SoundItem, StopRecordingResult,
};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, SampleFormat, Stream, StreamConfig};
use ringbuf::{
    traits::{Consumer, Observer, Producer, Split},
    HeapProd, HeapRb,
};
use std::collections::{HashMap, HashSet};
use std::f32::consts::PI;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const MAX_RECORDING_SAMPLES: usize = 48_000 * 60 * 30; // 30 min safety cap (~345 MB max)

struct SharedAudioState {
    dsp: AtomicDspParams,
    cleanup: AtomicCleanupConfig,
    hear_myself: AtomicBool,
    mic_muted: AtomicBool,
    mic_gain: AtomicU32,
    soundboard_gain: AtomicU32,
    input_peak: AtomicU32,
    output_peak: AtomicU32,
    vad_prob: AtomicU32,
    gate_open: AtomicBool,
    recording: AtomicBool,
    recorded_samples: AtomicU64,
    sample_rate: AtomicU32,
}

impl SharedAudioState {
    fn new() -> Self {
        Self {
            dsp: AtomicDspParams::new(DspParams::default()),
            cleanup: AtomicCleanupConfig::new(AudioCleanupConfig::default()),
            hear_myself: AtomicBool::new(true),
            mic_muted: AtomicBool::new(false),
            mic_gain: AtomicU32::new(1.0_f32.to_bits()),
            soundboard_gain: AtomicU32::new(0.85_f32.to_bits()),
            input_peak: AtomicU32::new(0.0_f32.to_bits()),
            output_peak: AtomicU32::new(0.0_f32.to_bits()),
            vad_prob: AtomicU32::new(0.0_f32.to_bits()),
            gate_open: AtomicBool::new(true),
            recording: AtomicBool::new(false),
            recorded_samples: AtomicU64::new(0),
            sample_rate: AtomicU32::new(48_000),
        }
    }

    fn recording_sec(&self) -> f32 {
        let sr = self.sample_rate.load(Ordering::Relaxed).max(1) as f32;
        self.recorded_samples.load(Ordering::Relaxed) as f32 / sr
    }
}

struct RunningStreams {
    _input: Stream,
    _primary_out: Stream,
    _secondary_monitor: Option<Stream>,
    rec_alive: Arc<AtomicBool>,
    sound_tx: HeapProd<SoundCommand>,
    sample_rate: u32,
    warning: Option<String>,
}

impl Drop for RunningStreams {
    fn drop(&mut self) {
        self.rec_alive.store(false, Ordering::Relaxed);
    }
}

enum EngineCmd {
    Start {
        input_name: String,
        virtual_out_name: Option<String>,
        monitor_name: Option<String>,
        reply: mpsc::SyncSender<Result<(u32, Option<String>), String>>,
    },
    Stop {
        reply: mpsc::SyncSender<()>,
    },
    PlaySound {
        samples: Arc<Vec<f32>>,
        volume: f32,
    },
    StopAllSounds,
}

struct SoundEntry {
    item: SoundItem,
    samples: Arc<Vec<f32>>,
}

/// Thread-safe handle managed by Tauri. Owns no `!Send` CPAL streams directly;
/// delegates stream lifecycle to a pinned OS controller thread.
pub struct AudioEngineHandle {
    cmd_tx: Mutex<mpsc::Sender<EngineCmd>>,
    shared: Arc<SharedAudioState>,
    recorded_pcm: Arc<Mutex<Vec<f32>>>,
    meta: Mutex<EngineMeta>,
    sounds: Mutex<HashMap<String, SoundEntry>>,
    next_sound_id: AtomicU32,
}

struct EngineMeta {
    running: bool,
    input_device: Option<String>,
    virtual_output_device: Option<String>,
    monitor_device: Option<String>,
    sample_rate: u32,
    active_preset_id: String,
    active_ai_model: Option<String>,
    warning: Option<String>,
}

impl AudioEngineHandle {
    pub fn new() -> Self {
        let shared = Arc::new(SharedAudioState::new());
        let recorded_pcm = Arc::new(Mutex::new(Vec::<f32>::new()));
        let (cmd_tx, cmd_rx) = mpsc::channel::<EngineCmd>();
        let worker_shared = Arc::clone(&shared);
        let worker_pcm = Arc::clone(&recorded_pcm);

        // Pin all CPAL/WASAPI stream objects to this single controller thread.
        thread::spawn(move || {
            let mut active: Option<RunningStreams> = None;
            while let Ok(cmd) = cmd_rx.recv() {
                match cmd {
                    EngineCmd::Start {
                        input_name,
                        virtual_out_name,
                        monitor_name,
                        reply,
                    } => {
                        active = None;
                        match start_streams(
                            &input_name,
                            virtual_out_name.as_deref(),
                            monitor_name.as_deref(),
                            Arc::clone(&worker_shared),
                            Arc::clone(&worker_pcm),
                        ) {
                            Ok(streams) => {
                                let sr = streams.sample_rate;
                                worker_shared.sample_rate.store(sr, Ordering::Relaxed);
                                let warn = streams.warning.clone();
                                active = Some(streams);
                                let _ = reply.send(Ok((sr, warn)));
                            }
                            Err(e) => {
                                let _ = reply.send(Err(e));
                            }
                        }
                    }
                    EngineCmd::Stop { reply } => {
                        worker_shared.recording.store(false, Ordering::Relaxed);
                        active = None;
                        worker_shared
                            .input_peak
                            .store(0.0_f32.to_bits(), Ordering::Relaxed);
                        worker_shared
                            .output_peak
                            .store(0.0_f32.to_bits(), Ordering::Relaxed);
                        let _ = reply.send(());
                    }
                    EngineCmd::PlaySound { samples, volume } => {
                        if let Some(st) = active.as_mut() {
                            let _ = st
                                .sound_tx
                                .try_push(SoundCommand::Play { samples, volume });
                        }
                    }
                    EngineCmd::StopAllSounds => {
                        if let Some(st) = active.as_mut() {
                            let _ = st.sound_tx.try_push(SoundCommand::StopAll);
                        }
                    }
                }
            }
        });

        Self {
            cmd_tx: Mutex::new(cmd_tx),
            shared,
            recorded_pcm,
            meta: Mutex::new(EngineMeta {
                running: false,
                input_device: None,
                virtual_output_device: None,
                monitor_device: None,
                sample_rate: 48_000,
                active_preset_id: "clean".into(),
                active_ai_model: None,
                warning: None,
            }),
            sounds: Mutex::new(HashMap::new()),
            next_sound_id: AtomicU32::new(1),
        }
    }

    pub fn list_devices(&self) -> Result<AudioDevicesResponse, String> {
        let host = cpal::default_host();
        let def_in = host.default_input_device().and_then(|d| device_name(&d));
        let def_out = host.default_output_device().and_then(|d| device_name(&d));

        let mut inputs = Vec::new();
        let mut seen_in = HashSet::new();
        for dev in collect_all_devices(&host, true) {
            if let (Some(name), Ok(cfg)) = (device_name(&dev), dev.default_input_config()) {
                if seen_in.insert(name.clone()) {
                    inputs.push(AudioDeviceInfo {
                        id: name.clone(),
                        is_default: def_in.as_deref() == Some(name.as_str()),
                        is_virtual: is_virtual_audio_name(&name),
                        sample_rate: cfg.sample_rate(),
                        channels: cfg.channels(),
                        name,
                    });
                }
            }
        }

        let mut outputs = Vec::new();
        let mut seen_out = HashSet::new();
        for dev in collect_all_devices(&host, false) {
            if let (Some(name), Ok(cfg)) = (device_name(&dev), dev.default_output_config()) {
                if seen_out.insert(name.clone()) {
                    outputs.push(AudioDeviceInfo {
                        id: name.clone(),
                        is_default: def_out.as_deref() == Some(name.as_str()),
                        is_virtual: is_virtual_audio_name(&name),
                        sample_rate: cfg.sample_rate(),
                        channels: cfg.channels(),
                        name,
                    });
                }
            }
        }

        Ok(AudioDevicesResponse { inputs, outputs })
    }

    pub fn start(
        &self,
        input_name: String,
        virtual_output_device: Option<String>,
        monitor_device: Option<String>,
    ) -> Result<EngineStatus, String> {
        let vout = virtual_output_device.filter(|s| !s.trim().is_empty());
        let mon = monitor_device.filter(|s| !s.trim().is_empty());
        if vout.is_none() && mon.is_none() {
            return Err("Selecciona al menos una salida virtual o un monitor (auriculares/altavoces).".into());
        }

        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        self.cmd_tx
            .lock()
            .map_err(|_| "Engine lock poisoned".to_string())?
            .send(EngineCmd::Start {
                input_name: input_name.clone(),
                virtual_out_name: vout.clone(),
                monitor_name: mon.clone(),
                reply: reply_tx,
            })
            .map_err(|_| "Audio controller thread unavailable".to_string())?;

        let (sr, warning) = reply_rx
            .recv()
            .map_err(|_| "No response from audio controller".to_string())??;

        {
            let mut m = self.meta.lock().unwrap();
            m.running = true;
            m.input_device = Some(input_name);
            m.virtual_output_device = vout;
            m.monitor_device = mon;
            m.sample_rate = sr;
            m.warning = warning;
        }
        Ok(self.status())
    }

    pub fn stop(&self) -> Result<EngineStatus, String> {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        self.cmd_tx
            .lock()
            .map_err(|_| "Engine lock poisoned".to_string())?
            .send(EngineCmd::Stop { reply: reply_tx })
            .map_err(|_| "Audio controller thread unavailable".to_string())?;
        let _ = reply_rx.recv();
        {
            let mut m = self.meta.lock().unwrap();
            m.running = false;
            m.warning = None;
        }
        Ok(self.status())
    }

    pub fn apply_preset(&self, preset_id: &str) -> Result<EngineStatus, String> {
        let preset = builtin_presets()
            .into_iter()
            .find(|p| p.id == preset_id)
            .ok_or_else(|| format!("Preset no encontrado: {preset_id}"))?;
        self.shared.dsp.store(preset.params);
        self.meta.lock().unwrap().active_preset_id = preset.id;
        Ok(self.status())
    }

    pub fn set_dsp_params(&self, params: DspParams) -> EngineStatus {
        self.shared.dsp.store(params);
        self.meta.lock().unwrap().active_preset_id = "custom".into();
        self.status()
    }

    pub fn set_cleanup_config(&self, cleanup: AudioCleanupConfig) -> EngineStatus {
        self.shared.cleanup.store(cleanup);
        self.status()
    }

    pub fn set_hear_myself(&self, enabled: bool) -> EngineStatus {
        self.shared.hear_myself.store(enabled, Ordering::Relaxed);
        self.status()
    }

    pub fn set_mic_muted(&self, muted: bool) -> EngineStatus {
        self.shared.mic_muted.store(muted, Ordering::Relaxed);
        self.status()
    }

    pub fn set_volumes(&self, mic_gain: f32, soundboard_gain: f32) -> EngineStatus {
        self.shared
            .mic_gain
            .store(mic_gain.clamp(0.0, 2.5).to_bits(), Ordering::Relaxed);
        self.shared
            .soundboard_gain
            .store(soundboard_gain.clamp(0.0, 2.0).to_bits(), Ordering::Relaxed);
        self.status()
    }

    pub fn select_ai_model(&self, model_id: Option<String>) -> EngineStatus {
        self.meta.lock().unwrap().active_ai_model = model_id;
        self.status()
    }

    pub fn current_sample_rate(&self) -> u32 {
        self.meta.lock().unwrap().sample_rate
    }

    pub fn add_sound(&self, path_str: &str) -> Result<SoundItem, String> {
        let path = Path::new(path_str);
        let sr = self.current_sample_rate();
        let (samples, duration_sec) = decode_audio_file(path, sr)?;
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Sonido")
            .to_string();
        Ok(self.insert_sound_samples(name, path_str.to_string(), samples, duration_sec))
    }

    pub fn insert_sound_samples(
        &self,
        name: String,
        source_label: String,
        samples: Vec<f32>,
        duration_sec: f32,
    ) -> SoundItem {
        let id = format!(
            "snd_{}",
            self.next_sound_id.fetch_add(1, Ordering::Relaxed)
        );
        let item = SoundItem {
            id: id.clone(),
            name,
            path: source_label,
            duration_sec,
            volume: 1.0,
        };
        self.sounds.lock().unwrap().insert(
            id,
            SoundEntry {
                item: item.clone(),
                samples: Arc::new(samples),
            },
        );
        item
    }

    pub fn list_sounds(&self) -> Vec<SoundItem> {
        let map = self.sounds.lock().unwrap();
        let mut items: Vec<SoundItem> = map.values().map(|e| e.item.clone()).collect();
        items.sort_by(|a, b| a.id.cmp(&b.id));
        items
    }

    pub fn remove_sound(&self, id: &str) {
        self.sounds.lock().unwrap().remove(id);
    }

    pub fn play_sound(&self, id: &str) -> Result<(), String> {
        let (samples, volume) = {
            let map = self.sounds.lock().unwrap();
            let entry = map
                .get(id)
                .ok_or_else(|| format!("Sonido no encontrado: {id}"))?;
            (Arc::clone(&entry.samples), entry.item.volume)
        };
        self.play_samples(samples, volume, None)
    }

    /// Plays PCM mono samples into the running audio engine (virtual mic + monitor),
    /// or falls back to a clean one-shot output playback if the mic engine is currently stopped.
    pub fn play_samples(
        &self,
        samples: Arc<Vec<f32>>,
        volume: f32,
        fallback_output: Option<String>,
    ) -> Result<(), String> {
        let (is_running, sr) = {
            let m = self.meta.lock().unwrap();
            (m.running, m.sample_rate)
        };

        if is_running {
            self.cmd_tx
                .lock()
                .map_err(|_| "Engine lock poisoned".to_string())?
                .send(EngineCmd::PlaySound { samples, volume })
                .map_err(|_| "Audio controller thread unavailable".to_string())?;
            return Ok(());
        }

        // One-shot preview/playback so TTS and Soundboard still speak even if mic engine is OFF.
        let gain = f32::from_bits(self.shared.soundboard_gain.load(Ordering::Relaxed)) * volume;
        thread::spawn(move || {
            let _ = play_oneshot_output(&samples, sr, gain, fallback_output.as_deref());
        });
        Ok(())
    }

    /// Plays a short pleasant chime so the user can verify speakers/headphones immediately.
    pub fn play_test_tone(&self, output_device: Option<String>) -> Result<(), String> {
        let sr = self.current_sample_rate();
        let total = (sr as f32 * 0.38) as usize;
        let mut tone = Vec::with_capacity(total);
        for i in 0..total {
            let t = i as f32 / sr as f32;
            let freq = if t < 0.18 { 523.25 } else { 659.25 };
            let env = (t / 0.015).min(1.0) * ((0.38 - t) / 0.06).clamp(0.0, 1.0);
            tone.push((2.0 * PI * freq * t).sin() * 0.28 * env);
        }
        self.play_samples(Arc::new(tone), 1.0, output_device)
    }

    pub fn stop_all_sounds(&self) {
        if let Ok(tx) = self.cmd_tx.lock() {
            let _ = tx.send(EngineCmd::StopAllSounds);
        }
    }

    pub fn start_recording(&self) -> Result<EngineStatus, String> {
        if !self.meta.lock().unwrap().running {
            return Err("Inicia primero el motor de audio («Iniciar Audio») antes de grabar.".into());
        }
        self.recorded_pcm.lock().unwrap().clear();
        self.shared.recorded_samples.store(0, Ordering::Relaxed);
        self.shared.recording.store(true, Ordering::Relaxed);
        Ok(self.status())
    }

    pub fn stop_recording(
        &self,
        save_to_soundboard: bool,
        custom_name: Option<String>,
    ) -> Result<StopRecordingResult, String> {
        if !self.shared.recording.swap(false, Ordering::Relaxed) {
            return Err("No hay ninguna grabación activa.".into());
        }
        // Let the background ring-buffer drainer flush the trailing ~25 ms of audio.
        thread::sleep(Duration::from_millis(45));

        let samples = {
            let mut buf = self.recorded_pcm.lock().unwrap();
            std::mem::take(&mut *buf)
        };
        self.shared.recorded_samples.store(0, Ordering::Relaxed);
        if samples.is_empty() {
            return Err("No se capturó audio durante la grabación.".into());
        }

        let (sr, preset_id) = {
            let m = self.meta.lock().unwrap();
            (m.sample_rate.max(8_000), m.active_preset_id.clone())
        };
        let duration_sec = samples.len() as f32 / sr as f32;
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let safe_base: String = custom_name
            .unwrap_or_else(|| format!("voz_{}_{}", preset_id, now_ms / 1000))
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let trimmed = safe_base.trim();
        let stem = if trimmed.is_empty() {
            format!("grabacion_{}", now_ms / 1000)
        } else {
            trimmed.to_string()
        };

        let dir = resolve_recordings_dir();
        let path = dir.join(format!("{stem}.wav"));
        write_pcm16_wav(&path, &samples, sr)?;
        let size_bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        let path_str = path.to_string_lossy().to_string();

        let saved_sound = if save_to_soundboard {
            Some(self.insert_sound_samples(
                format!("REC: {stem}"),
                path_str.clone(),
                samples,
                duration_sec,
            ))
        } else {
            None
        };

        let recording = RecordingItem {
            id: path_str.clone(),
            name: stem,
            path: path_str,
            duration_sec,
            sample_rate: sr,
            size_bytes,
            created_ms: now_ms,
        };

        Ok(StopRecordingResult {
            recording,
            saved_sound,
        })
    }

    pub fn list_recordings(&self) -> Vec<RecordingItem> {
        scan_recordings(&resolve_recordings_dir())
    }

    pub fn play_recording(&self, path_str: &str, fallback_output: Option<String>) -> Result<(), String> {
        let sr = self.current_sample_rate();
        let (samples, _) = decode_audio_file(Path::new(path_str), sr)?;
        self.play_samples(Arc::new(samples), 1.0, fallback_output)
    }

    pub fn delete_recording(&self, path_str: &str) -> Result<(), String> {
        delete_recording_in_dir(&resolve_recordings_dir(), Path::new(path_str))
    }

    pub fn meter_snapshot(&self) -> AudioMeterEvent {
        AudioMeterEvent {
            input_peak: f32::from_bits(self.shared.input_peak.load(Ordering::Relaxed)),
            output_peak: f32::from_bits(self.shared.output_peak.load(Ordering::Relaxed)),
            gate_open: self.shared.gate_open.load(Ordering::Relaxed),
            vad_prob: f32::from_bits(self.shared.vad_prob.load(Ordering::Relaxed)),
            recording: self.shared.recording.load(Ordering::Relaxed),
            recording_sec: self.shared.recording_sec(),
        }
    }

    pub fn status(&self) -> EngineStatus {
        let m = self.meta.lock().unwrap();
        EngineStatus {
            running: m.running,
            input_device: m.input_device.clone(),
            virtual_output_device: m.virtual_output_device.clone(),
            monitor_device: m.monitor_device.clone(),
            sample_rate: m.sample_rate,
            hear_myself: self.shared.hear_myself.load(Ordering::Relaxed),
            mic_muted: self.shared.mic_muted.load(Ordering::Relaxed),
            mic_gain: f32::from_bits(self.shared.mic_gain.load(Ordering::Relaxed)),
            soundboard_gain: f32::from_bits(self.shared.soundboard_gain.load(Ordering::Relaxed)),
            active_preset_id: m.active_preset_id.clone(),
            dsp_params: self.shared.dsp.load(),
            cleanup: self.shared.cleanup.load(),
            active_ai_model: m.active_ai_model.clone(),
            ai_backend_compiled: cfg!(feature = "ai-onnx"),
            warning: m.warning.clone(),
            recording: self.shared.recording.load(Ordering::Relaxed),
            recording_sec: self.shared.recording_sec(),
        }
    }
}

fn device_name(dev: &Device) -> Option<String> {
    dev.description().ok().map(|d| d.name().to_string())
}

fn collect_all_devices(host: &cpal::Host, is_input: bool) -> Vec<Device> {
    let mut list = Vec::new();
    if is_input {
        if let Some(d) = host.default_input_device() {
            list.push(d);
        }
        if let Ok(devs) = host.input_devices() {
            list.extend(devs);
        }
    } else {
        if let Some(d) = host.default_output_device() {
            list.push(d);
        }
        if let Ok(devs) = host.output_devices() {
            list.extend(devs);
        }
    }
    if let Ok(all) = host.devices() {
        for d in all {
            let ok = if is_input {
                d.default_input_config().is_ok()
            } else {
                d.default_output_config().is_ok()
            };
            if ok {
                list.push(d);
            }
        }
    }
    list
}

fn is_virtual_audio_name(name: &str) -> bool {
    let low = name.to_lowercase();
    [
        "vb-audio",
        "cable input",
        "cable output",
        "voicemod",
        "dummy output",
        "virtual",
    ]
    .iter()
    .any(|k| low.contains(k))
}

fn find_input_device(name: &str) -> Result<Device, String> {
    let host = cpal::default_host();
    collect_all_devices(&host, true)
        .into_iter()
        .find(|d| device_name(d).as_deref() == Some(name))
        .ok_or_else(|| format!("Micrófono no encontrado: {name}"))
}

fn find_output_device(name: &str) -> Result<Device, String> {
    let host = cpal::default_host();
    collect_all_devices(&host, false)
        .into_iter()
        .find(|d| device_name(d).as_deref() == Some(name))
        .ok_or_else(|| format!("Dispositivo de salida no encontrado: {name}"))
}

fn build_render_stream<F>(
    dev: &Device,
    label: &str,
    mut next_sample: F,
) -> Result<(Stream, u32), String>
where
    F: FnMut() -> f32 + Send + 'static,
{
    let sup = dev
        .default_output_config()
        .map_err(|e| format!("Config de {label} inválida: {e}"))?;
    let sr = sup.sample_rate();
    let channels = sup.channels() as usize;
    let fmt = sup.sample_format();
    let cfg: StreamConfig = sup.into();
    let lbl = label.to_string();
    let err_cb = move |e| eprintln!("[VoiceHispano] {lbl} error: {e}");

    let stream = match fmt {
        SampleFormat::F32 => dev
            .build_output_stream(
                cfg,
                move |data: &mut [f32], _| {
                    for frame in data.chunks_mut(channels) {
                        let s = next_sample();
                        for ch in frame.iter_mut() {
                            *ch = s;
                        }
                    }
                },
                err_cb,
                None,
            )
            .map_err(|e| format!("No se pudo abrir {label}: {e}"))?,
        SampleFormat::I16 => dev
            .build_output_stream(
                cfg,
                move |data: &mut [i16], _| {
                    for frame in data.chunks_mut(channels) {
                        let s = (next_sample().clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
                        for ch in frame.iter_mut() {
                            *ch = s;
                        }
                    }
                },
                err_cb,
                None,
            )
            .map_err(|e| format!("No se pudo abrir {label} (I16): {e}"))?,
        SampleFormat::U16 => dev
            .build_output_stream(
                cfg,
                move |data: &mut [u16], _| {
                    for frame in data.chunks_mut(channels) {
                        let s = ((next_sample().clamp(-1.0, 1.0) * 0.5 + 0.5) * u16::MAX as f32)
                            as u16;
                        for ch in frame.iter_mut() {
                            *ch = s;
                        }
                    }
                },
                err_cb,
                None,
            )
            .map_err(|e| format!("No se pudo abrir {label} (U16): {e}"))?,
        SampleFormat::I32 => dev
            .build_output_stream(
                cfg,
                move |data: &mut [i32], _| {
                    for frame in data.chunks_mut(channels) {
                        let s = (next_sample().clamp(-1.0, 1.0) * i32::MAX as f32) as i32;
                        for ch in frame.iter_mut() {
                            *ch = s;
                        }
                    }
                },
                err_cb,
                None,
            )
            .map_err(|e| format!("No se pudo abrir {label} (I32): {e}"))?,
        other => return Err(format!("Formato de {label} no soportado: {other:?}")),
    };

    Ok((stream, sr))
}

fn play_oneshot_output(
    samples: &[f32],
    src_sr: u32,
    gain: f32,
    preferred_name: Option<&str>,
) -> Result<(), String> {
    let host = cpal::default_host();
    let dev = preferred_name
        .and_then(|n| find_output_device(n).ok())
        .or_else(|| host.default_output_device())
        .ok_or_else(|| "No se encontró salida de audio para reproducir.".to_string())?;

    let sup = dev
        .default_output_config()
        .map_err(|e| format!("Config de salida inválida: {e}"))?;
    let dst_sr = sup.sample_rate();
    let resampled = crate::audio::soundboard::linear_resample(samples, src_sr, dst_sr);
    let duration_ms = ((resampled.len() as f64 / dst_sr.max(1) as f64) * 1000.0) as u64 + 180;
    let total = resampled.len();
    let mut cursor = 0usize;

    let (stream, _) = build_render_stream(&dev, "reproducción directa", move || {
        if cursor < total {
            let s = soft_limit(resampled[cursor] * gain);
            cursor += 1;
            s
        } else {
            0.0
        }
    })?;
    stream
        .play()
        .map_err(|e| format!("No se pudo reproducir audio: {e}"))?;
    thread::sleep(Duration::from_millis(duration_ms.min(60_000)));
    Ok(())
}

/// Resilient 2-or-3-stream topology:
/// 1) Physical Mic (Capture) -> SPSC RingBuffer
/// 2) Primary Render Output (Virtual Cable if available & healthy; falls back cleanly to Monitor so the user always hears themselves)
/// 3) Optional Secondary Monitor Output (Headphones/Speakers) with independent sample-rate resampling for "Hear Myself"
fn start_streams(
    input_name: &str,
    virtual_out_name: Option<&str>,
    monitor_name: Option<&str>,
    shared: Arc<SharedAudioState>,
    recorded_pcm: Arc<Mutex<Vec<f32>>>,
) -> Result<RunningStreams, String> {
    let in_dev = find_input_device(input_name)?;

    // Determine primary & optional secondary render devices.
    let (primary_name, secondary_name, mut warning): (String, Option<String>, Option<String>) =
        match (virtual_out_name, monitor_name) {
            (Some(v), Some(m)) if v != m => (v.to_string(), Some(m.to_string()), None),
            (Some(v), _) => (v.to_string(), None, None),
            (None, Some(m)) => (
                m.to_string(),
                None,
                Some("Modo Monitor directo (sin cable virtual): te escucharás aquí, pero para Discord/Zoom/Meet selecciona una Salida Virtual.".into()),
            ),
            (None, None) => {
                return Err("Selecciona una salida virtual o un monitor.".into());
            }
        };

    // Verify if the primary output device can actually be probed/opened; if it fails and we have a monitor, fall back!
    let (primary_dev, secondary_dev, primary_is_monitor_only) = match find_output_device(&primary_name)
    {
        Ok(pdev) => {
            let sdev = secondary_name
                .as_deref()
                .and_then(|m| find_output_device(m).ok());
            (pdev, sdev, secondary_name.is_none() && monitor_name == Some(primary_name.as_str()))
        }
        Err(err) => {
            if let Some(mname) = secondary_name.as_deref() {
                let mdev = find_output_device(mname)?;
                warning = Some(format!(
                    "No se pudo abrir '{primary_name}' ({err}). Activado monitor directo en '{mname}'."
                ));
                (mdev, None, true)
            } else {
                return Err(err);
            }
        }
    };

    let in_sup = in_dev
        .default_input_config()
        .map_err(|e| format!("Config de entrada inválida: {e}"))?;
    let primary_sup = primary_dev
        .default_output_config()
        .map_err(|e| format!("Config de salida inválida: {e}"))?;

    let in_sr = in_sup.sample_rate();
    let mut out_sr = primary_sup.sample_rate();
    let in_channels = in_sup.channels() as usize;
    let in_fmt = in_sup.sample_format();
    let in_cfg: StreamConfig = in_sup.into();

    let cap_samples = ((out_sr as usize) / 6).max(4096);
    let (mut mic_tx, mic_rx) = HeapRb::<f32>::new(cap_samples).split();
    let (mon_tx, mut mon_rx) = HeapRb::<f32>::new(cap_samples).split();
    let (sound_tx, sound_mixer) = SoundboardMixer::pair();

    let spawn_rec_drainer = |sr: u32,
                             shared_ref: Arc<SharedAudioState>,
                             pcm_ref: Arc<Mutex<Vec<f32>>>|
     -> (HeapProd<f32>, Arc<AtomicBool>) {
        let (rtx, mut rrx) = HeapRb::<f32>::new((sr as usize * 2).max(16_384)).split();
        let alive = Arc::new(AtomicBool::new(true));
        let alive_bg = Arc::clone(&alive);
        thread::spawn(move || {
            let mut chunk = Vec::<f32>::with_capacity(4096);
            while alive_bg.load(Ordering::Relaxed) {
                chunk.clear();
                while let Some(s) = rrx.try_pop() {
                    chunk.push(s);
                    if chunk.len() >= 4096 {
                        break;
                    }
                }
                if !chunk.is_empty() {
                    if let Ok(mut guard) = pcm_ref.lock() {
                        if guard.len() + chunk.len() <= MAX_RECORDING_SAMPLES {
                            guard.extend_from_slice(&chunk);
                            shared_ref
                                .recorded_samples
                                .store(guard.len() as u64, Ordering::Relaxed);
                        } else {
                            shared_ref.recording.store(false, Ordering::Relaxed);
                        }
                    }
                } else {
                    thread::sleep(Duration::from_millis(20));
                }
            }
        });
        (rtx, alive)
    };

    // Build Primary Render Stream (if virtual cable rejects build_output_stream e.g. Voicemod closed, fall back to Monitor!).
    let make_processor = |sr: u32,
                          shared_ref: Arc<SharedAudioState>,
                          mut rx: ringbuf::HeapCons<f32>,
                          mut mtx: Option<ringbuf::HeapProd<f32>>,
                          mut rec_q: ringbuf::HeapProd<f32>,
                          mut s_mixer: SoundboardMixer,
                          direct_monitor_only: bool| {
        let mut cleaner = AcousticCleaner::new(sr);
        let mut dsp = DspChain::new(sr);
        let mut last_speaker_out = 0.0_f32;
        let target_drift_max = ((sr as usize) / 25).max(1024);
        move || -> f32 {
            let occ = rx.occupied_len();
            if occ > target_drift_max {
                rx.skip(occ - (target_drift_max / 2));
            }

            let raw = rx.try_pop().unwrap_or(0.0);
            let mic_muted = shared_ref.mic_muted.load(Ordering::Relaxed);
            let mic_gain = f32::from_bits(shared_ref.mic_gain.load(Ordering::Relaxed));
            let sb_gain = f32::from_bits(shared_ref.soundboard_gain.load(Ordering::Relaxed));
            let params = shared_ref.dsp.load();
            let cleanup = shared_ref.cleanup.load();

            let (voice_out, gate_open) = if mic_muted {
                shared_ref.vad_prob.store(0.0_f32.to_bits(), Ordering::Relaxed);
                (0.0, false)
            } else {
                let speaker_ref = if shared_ref.hear_myself.load(Ordering::Relaxed) {
                    last_speaker_out
                } else {
                    0.0
                };
                let (cleaned, vad) = cleaner.process_sample(raw * mic_gain, speaker_ref, &cleanup);
                shared_ref.vad_prob.store(vad.to_bits(), Ordering::Relaxed);
                dsp.process_sample(cleaned, &params)
            };
            shared_ref.gate_open.store(gate_open, Ordering::Relaxed);

            let sb_out = s_mixer.next_sample(sb_gain);
            let mixed = soft_limit(voice_out + sb_out);
            last_speaker_out = mixed;

            let mut peak = f32::from_bits(shared_ref.output_peak.load(Ordering::Relaxed));
            peak = (peak * 0.9995).max(mixed.abs());
            shared_ref
                .output_peak
                .store(peak.to_bits(), Ordering::Relaxed);

            if shared_ref.recording.load(Ordering::Relaxed) {
                let _ = rec_q.try_push(mixed);
            }

            if let Some(mon_q) = mtx.as_mut() {
                if shared_ref.hear_myself.load(Ordering::Relaxed) {
                    let _ = mon_q.try_push(mixed);
                }
            }

            if direct_monitor_only && !shared_ref.hear_myself.load(Ordering::Relaxed) {
                // In direct-monitor-only mode, still allow Soundboard/TTS through even if mic monitoring is toggled off.
                soft_limit(sb_out)
            } else {
                mixed
            }
        }
    };

    let has_secondary = secondary_dev.is_some();
    let (rec_tx, rec_alive) = spawn_rec_drainer(out_sr, Arc::clone(&shared), Arc::clone(&recorded_pcm));
    let proc_fn = make_processor(
        out_sr,
        Arc::clone(&shared),
        mic_rx,
        if has_secondary { Some(mon_tx) } else { None },
        rec_tx,
        sound_mixer,
        primary_is_monitor_only,
    );

    let (primary_stream, secondary_stream) = match build_render_stream(
        &primary_dev,
        "salida principal",
        proc_fn,
    ) {
        Ok((pstream, psr)) => {
            out_sr = psr;
            // Open optional secondary monitor stream with independent SR resampling.
            let sstream = if let Some(mdev) = secondary_dev {
                let msup = mdev
                    .default_output_config()
                    .map_err(|e| format!("Config de monitor inválida: {e}"))?;
                let mon_sr = msup.sample_rate();
                let mon_shared = Arc::clone(&shared);
                let mon_drift_max = ((out_sr as usize) / 20).max(1024);
                let step = (out_sr as f64) / (mon_sr.max(1) as f64);
                let mut acc = 0.0_f64;
                let mut last_s = 0.0_f32;
                let (st, _) = build_render_stream(&mdev, "monitor", move || {
                    if !mon_shared.hear_myself.load(Ordering::Relaxed) {
                        mon_rx.skip(mon_rx.occupied_len());
                        last_s = 0.0;
                        return 0.0;
                    }
                    if mon_rx.occupied_len() > mon_drift_max {
                        mon_rx.skip(mon_rx.occupied_len() - mon_drift_max / 2);
                    }
                    if out_sr == mon_sr {
                        mon_rx.try_pop().unwrap_or(0.0)
                    } else {
                        acc += step;
                        while acc >= 1.0 {
                            last_s = mon_rx.try_pop().unwrap_or(last_s * 0.98);
                            acc -= 1.0;
                        }
                        last_s
                    }
                })?;
                st.play()
                    .map_err(|e| format!("No se pudo iniciar el monitor: {e}"))?;
                Some(st)
            } else {
                None
            };
            (pstream, sstream)
        }
        Err(primary_err) => {
            // Fallback path: if virtual output rejected WASAPI (e.g. Voicemod VAD without Voicemod app)
            // re-create cleanly directly on the monitor device so the user ALWAYS hears themselves!
            let Some(mdev) = secondary_dev else {
                return Err(primary_err);
            };
            let mname = device_name(&mdev).unwrap_or_else(|| "Monitor".into());
            let msup = mdev
                .default_output_config()
                .map_err(|e| format!("Config de monitor inválida: {e}"))?;
            out_sr = msup.sample_rate();

            rec_alive.store(false, Ordering::Relaxed);
            let (new_mic_tx, new_mic_rx) = HeapRb::<f32>::new(cap_samples).split();
            let (new_sound_tx, new_sound_mixer) = SoundboardMixer::pair();
            let (fb_rec_tx, fb_rec_alive) =
                spawn_rec_drainer(out_sr, Arc::clone(&shared), Arc::clone(&recorded_pcm));
            mic_tx = new_mic_tx;
            let fb_proc = make_processor(
                out_sr,
                Arc::clone(&shared),
                new_mic_rx,
                None,
                fb_rec_tx,
                new_sound_mixer,
                true,
            );
            let (mstream, msr) = build_render_stream(&mdev, "monitor (fallback)", fb_proc)?;
            out_sr = msr;
            shared.hear_myself.store(true, Ordering::Relaxed);
            warning = Some(format!(
                "La salida virtual '{primary_name}' no permitió abrir stream ({primary_err}). Modo Monitor directo activado en '{mname}' para que te escuches; para Discord/Zoom/Meet instala VB-Audio Virtual Cable."
            ));

            // Rebuild input stream targeting `out_sr` and return early with new_sound_tx.
            let input_stream = build_input_stream(
                &in_dev,
                &in_cfg,
                in_fmt,
                in_channels,
                in_sr,
                out_sr,
                mic_tx,
                Arc::clone(&shared),
            )?;
            input_stream
                .play()
                .map_err(|e| format!("No se pudo iniciar la captura del micrófono: {e}"))?;
            mstream
                .play()
                .map_err(|e| format!("No se pudo iniciar el monitor: {e}"))?;

            return Ok(RunningStreams {
                _input: input_stream,
                _primary_out: mstream,
                _secondary_monitor: None,
                rec_alive: fb_rec_alive,
                sound_tx: new_sound_tx,
                sample_rate: out_sr,
                warning,
            });
        }
    };

    let input_stream = build_input_stream(
        &in_dev,
        &in_cfg,
        in_fmt,
        in_channels,
        in_sr,
        out_sr,
        mic_tx,
        Arc::clone(&shared),
    )?;

    input_stream
        .play()
        .map_err(|e| format!("No se pudo iniciar la captura del micrófono: {e}"))?;
    primary_stream
        .play()
        .map_err(|e| format!("No se pudo iniciar la salida de audio: {e}"))?;

    Ok(RunningStreams {
        _input: input_stream,
        _primary_out: primary_stream,
        _secondary_monitor: secondary_stream,
        rec_alive,
        sound_tx,
        sample_rate: out_sr,
        warning,
    })
}

#[allow(clippy::too_many_arguments)]
fn build_input_stream(
    in_dev: &Device,
    in_cfg: &StreamConfig,
    in_fmt: SampleFormat,
    in_channels: usize,
    in_sr: u32,
    out_sr: u32,
    mut mic_tx: ringbuf::HeapProd<f32>,
    in_shared: Arc<SharedAudioState>,
) -> Result<Stream, String> {
    let sr_ratio = (in_sr as f64) / (out_sr.max(1) as f64);
    let mut resample_acc = 0.0_f64;

    let mut push_mono = move |sample: f32| {
        let mut peak = f32::from_bits(in_shared.input_peak.load(Ordering::Relaxed));
        peak = (peak * 0.9995).max(sample.abs());
        in_shared.input_peak.store(peak.to_bits(), Ordering::Relaxed);

        if in_sr == out_sr {
            let _ = mic_tx.try_push(sample);
        } else {
            resample_acc += 1.0 / sr_ratio;
            while resample_acc >= 1.0 {
                let _ = mic_tx.try_push(sample);
                resample_acc -= 1.0;
            }
        }
    };

    let err_in = |e| eprintln!("[VoiceHispano] Input stream error: {e}");
    match in_fmt {
        SampleFormat::F32 => in_dev
            .build_input_stream(
                *in_cfg,
                move |data: &[f32], _| {
                    for frame in data.chunks(in_channels) {
                        let mono: f32 = frame.iter().copied().sum::<f32>() / in_channels as f32;
                        push_mono(mono);
                    }
                },
                err_in,
                None,
            )
            .map_err(|e| format!("No se pudo abrir el micrófono: {e}")),
        SampleFormat::I16 => in_dev
            .build_input_stream(
                *in_cfg,
                move |data: &[i16], _| {
                    for frame in data.chunks(in_channels) {
                        let mono: f32 = frame
                            .iter()
                            .map(|&s| s as f32 / i16::MAX as f32)
                            .sum::<f32>()
                            / in_channels as f32;
                        push_mono(mono);
                    }
                },
                err_in,
                None,
            )
            .map_err(|e| format!("No se pudo abrir el micrófono (I16): {e}")),
        SampleFormat::U16 => in_dev
            .build_input_stream(
                *in_cfg,
                move |data: &[u16], _| {
                    for frame in data.chunks(in_channels) {
                        let mono: f32 = frame
                            .iter()
                            .map(|&s| (s as f32 / u16::MAX as f32) * 2.0 - 1.0)
                            .sum::<f32>()
                            / in_channels as f32;
                        push_mono(mono);
                    }
                },
                err_in,
                None,
            )
            .map_err(|e| format!("No se pudo abrir el micrófono (U16): {e}")),
        SampleFormat::I32 => in_dev
            .build_input_stream(
                *in_cfg,
                move |data: &[i32], _| {
                    for frame in data.chunks(in_channels) {
                        let mono: f32 = frame
                            .iter()
                            .map(|&s| s as f32 / i32::MAX as f32)
                            .sum::<f32>()
                            / in_channels as f32;
                        push_mono(mono);
                    }
                },
                err_in,
                None,
            )
            .map_err(|e| format!("No se pudo abrir el micrófono (I32): {e}")),
        other => Err(format!("Formato de entrada no soportado: {other:?}")),
    }
}
