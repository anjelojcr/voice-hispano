import { useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import {
  BrandMark,
  getPresetIcon,
  IconBell,
  IconCpu,
  IconDownload,
  IconEar,
  IconFlask,
  IconFolder,
  IconHeadphones,
  IconKeyboard,
  IconMessage,
  IconMic,
  IconMicOff,
  IconMonitor,
  IconPanelClose,
  IconPanelLeft,
  IconPlay,
  IconPlus,
  IconPower,
  IconRecord,
  IconRefresh,
  IconReset,
  IconSave,
  IconSearch,
  IconSend,
  IconSettings,
  IconShield,
  IconSparkles,
  IconStar,
  IconStop,
  IconTrash,
  IconVideo,
  IconVolume,
  IconWheel,
  IconZap,
} from "./icons";
import VoiceWheel from "./VoiceWheel";
import type {
  AiModelInfo,
  AudioCleanupConfig,
  AudioDevicesResponse,
  AudioMeterEvent,
  DspParams,
  ElevenLabsStatus,
  ElevenLabsVoice,
  EngineStatus,
  OverlayConfig,
  RecordingItem,
  ShortcutInfo,
  SoundItem,
  StopRecordingResult,
  TtsSpeakResult,
  TtsVoiceInfo,
  VoicePreset,
} from "./types";

type MainTab = "voices" | "tts" | "recorder" | "soundboard" | "lab" | "ai" | "settings";
type SettingsSubTab = "audio" | "overlay" | "shortcuts" | "apps" | "updates";
type TtsProvider = "edge" | "elevenlabs";

const APP_VERSION = "0.6.0";
const FAVORITES_KEY = "voicehispano_favs_v1";
const SIDEBAR_KEY = "voicehispano_sidebar_open_v1";
const CUSTOM_VOICES_KEY = "voicehispano_custom_voices_v1";

const DEFAULT_CLEANUP: AudioCleanupConfig = {
  noiseSuppression: true,
  noiseSuppressionMix: 0.85,
  echoSuppression: true,
  echoSuppressionStrength: 0.65,
  vocalCompressor: true,
};

const TAB_TITLES: Record<MainTab, string> = {
  voices: "Voces y Efectos",
  tts: "Texto a Voz IA",
  recorder: "Grabadora de Voz",
  soundboard: "Soundboard",
  lab: "VoiceLab Pro",
  ai: "Modelos IA (.onnx)",
  settings: "Ajustes",
};

const DEFAULT_DSP: DspParams = {
  enabled: true,
  pitchSemitones: 0,
  toneTilt: 0,
  radioMix: 0,
  robotFreqHz: 90,
  robotMix: 0,
  drive: 0,
  reverbMix: 0,
  gateThresholdDb: -65,
  doublePitchSemitones: -12,
  doublePitchMix: 0,
  chorusMix: 0,
  chorusRateHz: 1.8,
  echoMix: 0,
  echoMs: 210,
  bitcrush: 0,
  lowpassMix: 0,
  autotune: 0,
  formantShift: 0,
  tremoloMix: 0,
  tremoloHz: 16,
};

const QUICK_TTS_PHRASES = [
  "¡Hola a todos! ¿Me escuchan bien en la llamada?",
  "Un momento por favor, ya regreso al micrófono.",
  "¡Buena partida equipo, nos vemos en la siguiente!",
  "Atención tripulación, iniciando transmisión en vivo.",
];

const GITHUB_ECOSYSTEM = [
  {
    name: "w-okada / voice-changer",
    tag: "RVC v2 / ONNX en tiempo real",
    url: "github.com/w-okada/voice-changer",
    desc: "El cliente open-source más usado para voces de personajes con modelos RVC (.pth/.onnx) en GPU para Discord, Zoom y Meet.",
  },
  {
    name: "IAHispano / Applio",
    tag: "Entrenamiento RVC Hispano",
    url: "github.com/IAHispano/Applio",
    desc: "Herramienta open-source con gran comunidad en español para entrenar tus propios modelos de voz RVC y exportarlos a .onnx.",
  },
  {
    name: "Plachtaa / seed-vc",
    tag: "Zero-Shot (~300 ms)",
    url: "github.com/Plachtaa/seed-vc",
    desc: "Conversión de voz en tiempo real usando solo un audio corto de referencia sin entrenar modelos pesados.",
  },
  {
    name: "Jaivardhan7773 / openvox",
    tag: "Rust + Tauri + ONNX",
    url: "github.com/Jaivardhan7773/openvox",
    desc: "Proyecto hermano en Rust + Tauri con integración ONNX/DirectML y soundboard local.",
  },
];

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

function loadFavorites(): string[] {
  try {
    const raw = localStorage.getItem(FAVORITES_KEY);
    if (!raw) return ["clean", "broadcaster", "giant_deep", "robot_vocoder", "anime_bright", "demon", "alien_cosmic", "retro_8bit"];
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? parsed.filter((x) => typeof x === "string") : [];
  } catch {
    return ["clean", "broadcaster", "giant_deep", "robot_vocoder"];
  }
}

function loadCustomVoices(): VoicePreset[] {
  try {
    const raw = localStorage.getItem(CUSTOM_VOICES_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    return parsed.map((v: VoicePreset) => ({
      ...v,
      params: { ...DEFAULT_DSP, ...(v.params ?? {}) },
    }));
  } catch {
    return [];
  }
}

function formatBytes(bytes: number): string {
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(0)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

function formatTimer(sec: number): string {
  const m = Math.floor(sec / 60);
  const s = Math.floor(sec % 60);
  const tenths = Math.floor((sec % 1) * 10);
  return `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}.${tenths}`;
}

function Switch({
  checked,
  label,
  onChange,
}: {
  checked: boolean;
  label: string;
  onChange: () => void;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      className={`vh-switch ${checked ? "on" : ""}`}
      onClick={onChange}
    >
      <span />
    </button>
  );
}

export default function App() {
  const inTauri = useMemo(() => isTauriRuntime(), []);
  const [tab, setTab] = useState<MainTab>("voices");
  const [sidebarOpen, setSidebarOpen] = useState<boolean>(() => {
    if (typeof window !== "undefined" && window.innerWidth <= 840) return false;
    try {
      const saved = localStorage.getItem(SIDEBAR_KEY);
      return saved === null ? true : saved === "1";
    } catch {
      return true;
    }
  });
  const [settingsTab, setSettingsTab] = useState<SettingsSubTab>("audio");
  const [category, setCategory] = useState("Todas");
  const [search, setSearch] = useState("");
  const [favorites, setFavorites] = useState<string[]>(() => loadFavorites());
  const [wheelOpen, setWheelOpen] = useState(false);

  const [devices, setDevices] = useState<AudioDevicesResponse>({ inputs: [], outputs: [] });
  const [selectedInput, setSelectedInput] = useState("");
  const [selectedVirtualOut, setSelectedVirtualOut] = useState("");
  const [selectedMonitor, setSelectedMonitor] = useState("");

  const [presets, setPresets] = useState<VoicePreset[]>([]);
  const [customVoices, setCustomVoices] = useState<VoicePreset[]>(() => loadCustomVoices());
  const [customVoiceName, setCustomVoiceName] = useState("");
  const [sounds, setSounds] = useState<SoundItem[]>([]);
  const [aiModels, setAiModels] = useState<AiModelInfo[]>([]);
  const [ttsVoices, setTtsVoices] = useState<TtsVoiceInfo[]>([]);
  const [shortcuts, setShortcuts] = useState<ShortcutInfo[]>([]);
  const [recordings, setRecordings] = useState<RecordingItem[]>([]);
  const [recordingsDir, setRecordingsDir] = useState("");
  const [recName, setRecName] = useState("");
  const [recAutoSoundboard, setRecAutoSoundboard] = useState(false);
  const [recNotice, setRecNotice] = useState<string | null>(null);
  const [overlayCfg, setOverlayCfg] = useState<OverlayConfig>({
    enabled: false,
    position: "top-left",
    clickThrough: true,
  });

  // TTS composer state
  const [ttsProvider, setTtsProvider] = useState<TtsProvider>("edge");
  const [ttsText, setTtsText] = useState("¡Hola equipo! Probando la voz de texto a voz en VoiceHispano.");
  const [ttsVoiceId, setTtsVoiceId] = useState("es-PE-AlexNeural");
  const [ttsPresetId, setTtsPresetId] = useState("clean");
  const [ttsRate, setTtsRate] = useState(0);
  const [ttsPitch, setTtsPitch] = useState(0);
  const [ttsBusy, setTtsBusy] = useState(false);
  const [ttsInfo, setTtsInfo] = useState<string | null>(null);

  // ElevenLabs official TTS state (API key stays in Rust RAM only)
  const [elStatus, setElStatus] = useState<ElevenLabsStatus>({ configured: false, voicesCount: 0 });
  const [elVoices, setElVoices] = useState<ElevenLabsVoice[]>([]);
  const [elApiKeyInput, setElApiKeyInput] = useState("");
  const [elModelId, setElModelId] = useState<"eleven_flash_v2_5" | "eleven_multilingual_v2">("eleven_flash_v2_5");
  const [elSearch, setElSearch] = useState("");
  const [elSelectedId, setElSelectedId] = useState("");
  const [elBusy, setElBusy] = useState(false);

  // Auto-updater state
  const [availableUpdate, setAvailableUpdate] = useState<Update | null>(null);
  const [updateMsg, setUpdateMsg] = useState<string>("Listo para comprobar actualizaciones en GitHub Releases.");
  const [checkingUpdate, setCheckingUpdate] = useState(false);
  const [installingUpdate, setInstallingUpdate] = useState(false);

  const [meter, setMeter] = useState<AudioMeterEvent>({
    inputPeak: 0,
    outputPeak: 0,
    gateOpen: false,
    vadProb: 0,
    recording: false,
    recordingSec: 0,
  });
  const [status, setStatus] = useState<EngineStatus>({
    running: false,
    inputDevice: null,
    virtualOutputDevice: null,
    monitorDevice: null,
    sampleRate: 48000,
    hearMyself: true,
    micMuted: false,
    micGain: 1,
    soundboardGain: 0.85,
    activePresetId: "clean",
    dspParams: DEFAULT_DSP,
    cleanup: DEFAULT_CLEANUP,
    activeAiModel: null,
    aiBackendCompiled: false,
    warning: null,
    recording: false,
    recordingSec: 0,
  });
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    try {
      localStorage.setItem(FAVORITES_KEY, JSON.stringify(favorites));
    } catch {
      // Ignore storage failures.
    }
    if (inTauri) {
      void invoke("set_favorite_presets", { ids: favorites });
    }
  }, [favorites, inTauri]);

  useEffect(() => {
    try {
      localStorage.setItem(SIDEBAR_KEY, sidebarOpen ? "1" : "0");
    } catch {
      // Ignore storage failures.
    }
  }, [sidebarOpen]);

  useEffect(() => {
    try {
      localStorage.setItem(CUSTOM_VOICES_KEY, JSON.stringify(customVoices));
    } catch {
      // Ignore storage failures.
    }
  }, [customVoices]);

  const selectTab = (next: MainTab) => {
    setTab(next);
    if (typeof window !== "undefined" && window.innerWidth <= 840) {
      setSidebarOpen(false);
    }
  };

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape" && wheelOpen) setWheelOpen(false);
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [wheelOpen]);

  const refreshDevices = async () => {
    if (!inTauri) return;
    try {
      const res = await invoke<AudioDevicesResponse>("list_audio_devices");
      setDevices(res);
      if (!selectedInput && res.inputs.length > 0) {
        const physical =
          res.inputs.find((d) => !d.isVirtual && d.isDefault) ??
          res.inputs.find((d) => !d.isVirtual) ??
          res.inputs[0];
        setSelectedInput(physical.id);
      }
      if (!selectedMonitor && res.outputs.length > 0) {
        const mon =
          res.outputs.find((d) => !d.isVirtual && d.isDefault) ??
          res.outputs.find((d) => !d.isVirtual) ??
          res.outputs[0];
        setSelectedMonitor(mon ? mon.id : "");
      }
      if (!selectedVirtualOut && res.outputs.length > 0) {
        const vb = res.outputs.find((d) => d.name.toLowerCase().includes("cable"));
        const anyVirtual = res.outputs.find((d) => d.isVirtual);
        setSelectedVirtualOut(vb?.id ?? anyVirtual?.id ?? "");
      }
    } catch (e) {
      setError(String(e));
    }
  };

  const refreshAiModels = async () => {
    if (!inTauri) return;
    try {
      setAiModels(await invoke<AiModelInfo[]>("list_ai_models"));
    } catch (e) {
      setError(String(e));
    }
  };

  const refreshRecordings = async () => {
    if (!inTauri) return;
    try {
      setRecordings(await invoke<RecordingItem[]>("list_recordings"));
    } catch (e) {
      setError(String(e));
    }
  };

  const syncElevenLabsState = async (forceRefresh = false) => {
    if (!inTauri) return;
    setElBusy(true);
    setError(null);
    try {
      const st = await invoke<ElevenLabsStatus>("elevenlabs_status");
      setElStatus(st);
      if (st.configured) {
        const list = await invoke<ElevenLabsVoice[]>("elevenlabs_list_voices", { forceRefresh });
        setElVoices(list);
        setElStatus({ configured: true, voicesCount: list.length });
        if (!elSelectedId && list.length > 0) setElSelectedId(list[0].voiceId);
      }
    } catch (e) {
      setError(String(e));
    } finally {
      setElBusy(false);
    }
  };

  const handleElevenLabsConnect = async () => {
    if (!inTauri) return;
    if (!elApiKeyInput.trim()) {
      setError("Pega tu API Key de ElevenLabs (sk_...) antes de conectar.");
      return;
    }
    setElBusy(true);
    setError(null);
    try {
      const list = await invoke<ElevenLabsVoice[]>("elevenlabs_set_key", { apiKey: elApiKeyInput.trim() });
      setElApiKeyInput("");
      setElVoices(list);
      setElStatus({ configured: true, voicesCount: list.length });
      if (list.length > 0) setElSelectedId(list[0].voiceId);
      setTtsInfo(`ElevenLabs conectado (${list.length} voces disponibles en tu cuenta).`);
    } catch (e) {
      setError(String(e));
    } finally {
      setElBusy(false);
    }
  };

  const handleElevenLabsDisconnect = async () => {
    if (!inTauri) return;
    try {
      const st = await invoke<ElevenLabsStatus>("elevenlabs_clear_key");
      setElStatus(st);
      setElVoices([]);
      setElSelectedId("");
      setTtsInfo("ElevenLabs desconectado (API Key eliminada de la memoria).");
    } catch (e) {
      setError(String(e));
    }
  };

  const checkForUpdates = async (silent = false) => {
    if (!inTauri) {
      if (!silent) setUpdateMsg("Las actualizaciones automáticas funcionan en la app instalada de escritorio.");
      return;
    }
    setCheckingUpdate(true);
    if (!silent) setUpdateMsg("Buscando nuevas versiones en GitHub...");
    try {
      const upd = await check();
      if (upd) {
        setAvailableUpdate(upd);
        setUpdateMsg(`Nueva versión disponible: v${upd.version} (${upd.date ?? "reciente"}).`);
      } else {
        setAvailableUpdate(null);
        if (!silent) setUpdateMsg(`Ya tienes la última versión (v${APP_VERSION}).`);
      }
    } catch (e) {
      if (!silent) {
        setUpdateMsg(`No se pudo comprobar actualizaciones aún (${String(e)}).`);
      }
    } finally {
      setCheckingUpdate(false);
    }
  };

  const installUpdateNow = async () => {
    if (!availableUpdate) return;
    setInstallingUpdate(true);
    setUpdateMsg(`Descargando e instalando VoiceHispano v${availableUpdate.version}...`);
    try {
      await availableUpdate.downloadAndInstall();
      setUpdateMsg("Actualización instalada. Reiniciando VoiceHispano...");
      await relaunch();
    } catch (e) {
      setError(`Error instalando actualización: ${String(e)}`);
      setInstallingUpdate(false);
    }
  };

  useEffect(() => {
    if (!inTauri) return;
    void (async () => {
      try {
        const [p, s, st, voices, ov, sc, recs, rdir] = await Promise.all([
          invoke<VoicePreset[]>("get_presets"),
          invoke<SoundItem[]>("list_sounds"),
          invoke<EngineStatus>("get_engine_status"),
          invoke<TtsVoiceInfo[]>("list_tts_voices"),
          invoke<OverlayConfig>("get_overlay_config"),
          invoke<ShortcutInfo[]>("get_shortcuts"),
          invoke<RecordingItem[]>("list_recordings"),
          invoke<string>("get_recordings_dir"),
        ]);
        setPresets(p);
        setSounds(s);
        setStatus(st);
        setTtsVoices(voices);
        setOverlayCfg(ov);
        setShortcuts(sc);
        setRecordings(recs);
        setRecordingsDir(rdir);
        await refreshDevices();
        await refreshAiModels();
        void checkForUpdates(true);
      } catch (e) {
        setError(String(e));
      }
    })();

    const cleanups: (() => void)[] = [];
    void listen<AudioMeterEvent>("audio-meter", (ev) => setMeter(ev.payload)).then((fn) =>
      cleanups.push(fn),
    );
    void listen<EngineStatus>("engine-status", (ev) => setStatus(ev.payload)).then((fn) =>
      cleanups.push(fn),
    );
    void listen<OverlayConfig>("overlay-config", (ev) => setOverlayCfg(ev.payload)).then((fn) =>
      cleanups.push(fn),
    );
    void listen("toggle-wheel", () => setWheelOpen((w) => !w)).then((fn) => cleanups.push(fn));
    void listen<StopRecordingResult>("recording-saved", (ev) => {
      void refreshRecordings();
      if (ev.payload.savedSound) {
        setSounds((prev) =>
          prev.some((x) => x.id === ev.payload.savedSound!.id)
            ? prev
            : [...prev, ev.payload.savedSound!],
        );
      }
      setRecNotice(`Grabación guardada: ${ev.payload.recording.name}.wav (${ev.payload.recording.durationSec.toFixed(1)} s)`);
    }).then((fn) => cleanups.push(fn));

    return () => {
      cleanups.forEach((fn) => fn());
    };
  }, [inTauri]);

  const updateOverlay = async (patch: Partial<OverlayConfig>) => {
    const next: OverlayConfig = { ...overlayCfg, ...patch };
    setOverlayCfg(next);
    if (!inTauri) return;
    try {
      setOverlayCfg(await invoke<OverlayConfig>("set_overlay_config", { config: next }));
    } catch (e) {
      setError(String(e));
    }
  };

  const toggleEngine = async () => {
    if (!inTauri) {
      setError("Inicia la app nativa con 'npm run tauri dev' para activar el motor WASAPI.");
      return;
    }
    setError(null);
    try {
      if (status.running) {
        setStatus(await invoke<EngineStatus>("stop_engine"));
      } else {
        if (!selectedInput) {
          setTab("settings");
          setSettingsTab("audio");
          setError("Selecciona tu micrófono físico en Ajustes → Audio.");
          return;
        }
        setStatus(
          await invoke<EngineStatus>("start_engine", {
            inputDevice: selectedInput,
            virtualOutputDevice: selectedVirtualOut || null,
            monitorDevice: selectedMonitor || null,
          }),
        );
      }
    } catch (e) {
      setError(String(e));
    }
  };

  const handleApplyPreset = async (preset: VoicePreset) => {
    setError(null);
    if (preset.id.startsWith("user_")) {
      setStatus((prev) => ({ ...prev, activePresetId: preset.id, dspParams: preset.params }));
      if (!inTauri) return;
      try {
        const st = await invoke<EngineStatus>("set_dsp_params", { params: preset.params });
        setStatus({ ...st, activePresetId: preset.id });
      } catch (e) {
        setError(String(e));
      }
      return;
    }
    if (!inTauri) {
      setStatus((prev) => ({ ...prev, activePresetId: preset.id, dspParams: preset.params }));
      return;
    }
    try {
      setStatus(await invoke<EngineStatus>("apply_preset", { presetId: preset.id }));
    } catch (e) {
      setError(String(e));
    }
  };

  const handleSaveCustomVoice = () => {
    const cleanName = customVoiceName.trim();
    if (!cleanName) {
      setError("Escribe un nombre para guardar tu voz personalizada.");
      return;
    }
    const id = `user_${Date.now()}`;
    const created: VoicePreset = {
      id,
      name: cleanName,
      category: "Mis Voces",
      description: `Voz personalizada creada en VoiceLab (${status.dspParams.pitchSemitones >= 0 ? "+" : ""}${status.dspParams.pitchSemitones.toFixed(1)} st).`,
      accent: "#ff5e3a",
      params: { ...status.dspParams, enabled: true },
    };
    setCustomVoices((prev) => [created, ...prev]);
    setCustomVoiceName("");
    setStatus((prev) => ({ ...prev, activePresetId: id }));
    setError(null);
  };

  const handleDeleteCustomVoice = (id: string) => {
    setCustomVoices((prev) => prev.filter((v) => v.id !== id));
    setFavorites((prev) => prev.filter((x) => x !== id));
  };

  const updateCleanup = async (patch: Partial<AudioCleanupConfig>) => {
    const next: AudioCleanupConfig = { ...status.cleanup, ...patch };
    setStatus((prev) => ({ ...prev, cleanup: next }));
    if (!inTauri) return;
    try {
      setStatus(await invoke<EngineStatus>("set_cleanup_config", { cleanup: next }));
    } catch (e) {
      setError(String(e));
    }
  };

  const handleImportAiModel = async () => {
    if (!inTauri) return;
    setError(null);
    try {
      const picked = await open({
        multiple: false,
        filters: [{ name: "Modelo ONNX", extensions: ["onnx"] }],
      });
      if (!picked || Array.isArray(picked)) return;
      await invoke<AiModelInfo>("import_ai_model", { sourcePath: picked });
      await refreshAiModels();
    } catch (e) {
      setError(String(e));
    }
  };

  const updateDsp = async (patch: Partial<DspParams>) => {
    const next: DspParams = { ...status.dspParams, ...patch };
    setStatus((prev) => ({ ...prev, activePresetId: "custom", dspParams: next }));
    if (!inTauri) return;
    try {
      setStatus(await invoke<EngineStatus>("set_dsp_params", { params: next }));
    } catch (e) {
      setError(String(e));
    }
  };

  const toggleDspEnabled = async () => {
    const next: DspParams = { ...status.dspParams, enabled: !status.dspParams.enabled };
    setStatus((prev) => ({ ...prev, dspParams: next }));
    if (!inTauri) return;
    try {
      setStatus(await invoke<EngineStatus>("set_dsp_params", { params: next }));
    } catch (e) {
      setError(String(e));
    }
  };

  const toggleHearMyself = async () => {
    const next = !status.hearMyself;
    setStatus((prev) => ({ ...prev, hearMyself: next }));
    if (!inTauri) return;
    try {
      setStatus(await invoke<EngineStatus>("set_hear_myself", { enabled: next }));
    } catch (e) {
      setError(String(e));
    }
  };

  const toggleMute = async () => {
    const next = !status.micMuted;
    setStatus((prev) => ({ ...prev, micMuted: next }));
    if (!inTauri) return;
    try {
      setStatus(await invoke<EngineStatus>("set_mic_muted", { muted: next }));
    } catch (e) {
      setError(String(e));
    }
  };

  const updateVolumes = async (micGain: number, soundboardGain: number) => {
    setStatus((prev) => ({ ...prev, micGain, soundboardGain }));
    if (!inTauri) return;
    try {
      setStatus(await invoke<EngineStatus>("set_volumes", { micGain, soundboardGain }));
    } catch (e) {
      setError(String(e));
    }
  };

  const handleTestTone = async () => {
    if (!inTauri) return;
    setError(null);
    try {
      await invoke("play_test_tone", { outputDevice: selectedMonitor || selectedVirtualOut || null });
    } catch (e) {
      setError(String(e));
    }
  };

  const handleSpeakTts = async (saveToSoundboard: boolean) => {
    if (!inTauri) return;
    setError(null);
    setTtsInfo(null);
    setTtsBusy(true);
    try {
      let res: TtsSpeakResult;
      if (ttsProvider === "elevenlabs") {
        const chosen = elVoices.find((v) => v.voiceId === elSelectedId);
        setTtsInfo("Generando audio neuronal con ElevenLabs...");
        res = await invoke<TtsSpeakResult>("speak_elevenlabs", {
          text: ttsText,
          voiceId: elSelectedId,
          voiceName: chosen?.name ?? null,
          modelId: elModelId,
          presetId: ttsPresetId === "clean" ? null : ttsPresetId,
          saveToSoundboard,
          fallbackOutput: selectedMonitor || selectedVirtualOut || null,
        });
      } else {
        res = await invoke<TtsSpeakResult>("speak_tts", {
          text: ttsText,
          voiceId: ttsVoiceId,
          rate: ttsRate,
          pitch: ttsPitch,
          presetId: ttsPresetId === "clean" ? null : ttsPresetId,
          saveToSoundboard,
          fallbackOutput: selectedMonitor || selectedVirtualOut || null,
        });
      }
      if (res.savedSound) {
        setSounds((prev) => [...prev, res.savedSound!]);
      }
      setTtsInfo(
        `Reproducido (${res.durationSec.toFixed(1)} s) con ${res.engineUsed}${
          res.savedSound ? " • Guardado en Soundboard" : ""
        }${status.running ? " → enviado al micrófono virtual" : " (inicia el motor para enviarlo a Zoom/Discord/Meet)"}.`,
      );
    } catch (e) {
      setTtsInfo(null);
      setError(String(e));
    } finally {
      setTtsBusy(false);
    }
  };

  const handleAddSound = async () => {
    if (!inTauri) return;
    setError(null);
    try {
      const picked = await open({
        multiple: true,
        filters: [{ name: "Audio", extensions: ["wav", "mp3", "ogg", "flac"] }],
      });
      if (!picked) return;
      const paths = Array.isArray(picked) ? picked : [picked];
      for (const path of paths) {
        const added = await invoke<SoundItem>("add_sound", { path });
        setSounds((prev) => [...prev, added]);
      }
    } catch (e) {
      setError(String(e));
    }
  };

  const handlePlaySound = async (id: string) => {
    if (!inTauri) return;
    try {
      await invoke("play_sound", { id });
    } catch (e) {
      setError(String(e));
    }
  };

  const handleRemoveSound = async (id: string) => {
    if (!inTauri) return;
    try {
      await invoke("remove_sound", { id });
      setSounds((prev) => prev.filter((s) => s.id !== id));
    } catch (e) {
      setError(String(e));
    }
  };

  const handleStopSounds = async () => {
    if (!inTauri) return;
    try {
      await invoke("stop_all_sounds");
    } catch (e) {
      setError(String(e));
    }
  };

  const handleSelectAiModel = async (modelId: string | null) => {
    if (!inTauri) return;
    try {
      setStatus(await invoke<EngineStatus>("select_ai_model", { modelId }));
    } catch (e) {
      setError(String(e));
    }
  };

  const handleToggleRecording = async () => {
    if (!inTauri) return;
    setError(null);
    setRecNotice(null);
    try {
      if (status.recording || meter.recording) {
        const res = await invoke<StopRecordingResult>("stop_recording", {
          saveToSoundboard: recAutoSoundboard,
          customName: recName.trim() || null,
        });
        setRecName("");
        setRecNotice(
          `Guardado: ${res.recording.name}.wav (${res.recording.durationSec.toFixed(1)} s)${
            res.savedSound ? " • Agregado al Soundboard" : ""
          }`,
        );
        await refreshRecordings();
      } else {
        setStatus(await invoke<EngineStatus>("start_recording"));
      }
    } catch (e) {
      setError(String(e));
    }
  };

  const handlePlayRecording = async (path: string) => {
    if (!inTauri) return;
    setError(null);
    try {
      await invoke("play_recording", {
        path,
        fallbackOutput: selectedMonitor || selectedVirtualOut || null,
      });
    } catch (e) {
      setError(String(e));
    }
  };

  const handleRecordingToSoundboard = async (path: string) => {
    if (!inTauri) return;
    setError(null);
    try {
      const added = await invoke<SoundItem>("add_sound", { path });
      setSounds((prev) => [...prev, added]);
      setRecNotice(`"${added.name}" agregado como pad en Soundboard.`);
    } catch (e) {
      setError(String(e));
    }
  };

  const handleDeleteRecording = async (path: string) => {
    if (!inTauri) return;
    setError(null);
    try {
      await invoke("delete_recording", { path });
      setRecordings((prev) => prev.filter((r) => r.path !== path));
    } catch (e) {
      setError(String(e));
    }
  };

  const handleOpenRecordingsFolder = async () => {
    if (!inTauri) return;
    try {
      await invoke("open_recordings_folder");
    } catch (e) {
      setError(String(e));
    }
  };

  const toggleFavorite = (id: string) => {
    setFavorites((prev) => (prev.includes(id) ? prev.filter((x) => x !== id) : [...prev, id]));
  };

  const allPresets = useMemo(() => [...customVoices, ...presets], [customVoices, presets]);

  const categories = useMemo(() => {
    const cats = Array.from(new Set(allPresets.map((p) => p.category)));
    return ["Todas", "Favoritas", ...cats];
  }, [allPresets]);

  const filteredPresets = useMemo(() => {
    const q = search.trim().toLowerCase();
    return allPresets.filter((p) => {
      if (category === "Favoritas" && !favorites.includes(p.id)) return false;
      if (category !== "Todas" && category !== "Favoritas" && p.category !== category) return false;
      if (!q) return true;
      return (
        p.name.toLowerCase().includes(q) ||
        p.description.toLowerCase().includes(q) ||
        p.category.toLowerCase().includes(q)
      );
    });
  }, [allPresets, category, favorites, search]);

  const wheelPresets = useMemo(() => {
    const favList = favorites
      .map((id) => allPresets.find((p) => p.id === id))
      .filter((p): p is VoicePreset => Boolean(p));
    const merged = [...favList];
    for (const p of allPresets) {
      if (merged.length >= 8) break;
      if (!merged.some((m) => m.id === p.id)) merged.push(p);
    }
    return merged.slice(0, 8);
  }, [allPresets, favorites]);

  const activePreset = useMemo(() => {
    return (
      allPresets.find((p) => p.id === status.activePresetId) ?? {
        id: "custom",
        name: "Personalizada (VoiceLab)",
        category: "VoiceLab",
        description: "Configuración manual activa en tiempo real.",
        accent: "#ff5e3a",
        params: status.dspParams,
      }
    );
  }, [allPresets, status.activePresetId, status.dspParams]);

  const filteredElevenLabsVoices = useMemo(() => {
    const q = elSearch.trim().toLowerCase();
    if (!q) return elVoices;
    return elVoices.filter(
      (v) =>
        v.name.toLowerCase().includes(q) ||
        v.category.toLowerCase().includes(q) ||
        v.accent.toLowerCase().includes(q) ||
        v.description.toLowerCase().includes(q),
    );
  }, [elVoices, elSearch]);

  const selectedElVoice = useMemo(
    () => elVoices.find((v) => v.voiceId === elSelectedId) ?? null,
    [elVoices, elSelectedId],
  );

  const inPct = Math.min(100, Math.round(meter.inputPeak * 100));
  const outPct = Math.min(100, Math.round(meter.outputPeak * 100));
  const vadPct = Math.min(100, Math.round(meter.vadProb * 100));

  const activeInName = devices.inputs.find((d) => d.id === selectedInput)?.name ?? "Sin micrófono";
  const activeVirtualName =
    devices.outputs.find((d) => d.id === selectedVirtualOut)?.name ?? "Solo Monitor (Laptop)";
  const activeMonitorName =
    devices.outputs.find((d) => d.id === selectedMonitor)?.name ?? "Sin monitor";

  const isRecording = status.recording || meter.recording;

  return (
    <div className="vh-shell">
      {/* Mobile/narrow backdrop when drawer is open */}
      <div
        className={`vh-sidebar-backdrop ${sidebarOpen ? "open" : ""}`}
        onClick={() => setSidebarOpen(false)}
      />

      {/* ==================== COLLAPSIBLE LEFT SIDEBAR ==================== */}
      <aside
        className={`vh-sidebar ${sidebarOpen ? "" : "collapsed"}`}
        aria-label="Menú lateral"
        aria-hidden={!sidebarOpen}
      >
        <div className="vh-sidebar-inner">
          <div className="vh-sidebar-head">
            <div className="vh-brand">
              <BrandMark size={32} />
              <div className="vh-brand-copy">
                <strong>VoiceHispano</strong>
                <span>v{APP_VERSION} • Studio</span>
              </div>
            </div>
            <button
              type="button"
              className="vh-menu-toggle"
              onClick={() => setSidebarOpen(false)}
              title="Ocultar menú lateral"
              aria-label="Ocultar menú lateral"
            >
              <IconPanelClose size={16} />
            </button>
          </div>

          <nav className="vh-nav-vertical" aria-label="Secciones principales">
            <button
              type="button"
              className={`vh-nav-item ${tab === "voices" ? "active" : ""}`}
              onClick={() => selectTab("voices")}
            >
              <IconMic size={17} />
              <span>Voces</span>
              <span className="vh-nav-badge">{allPresets.length || 28}</span>
            </button>
            <button
              type="button"
              className={`vh-nav-item ${tab === "tts" ? "active" : ""}`}
              onClick={() => selectTab("tts")}
            >
              <IconMessage size={17} />
              <span>Texto a Voz IA</span>
            </button>
            <button
              type="button"
              className={`vh-nav-item ${tab === "recorder" ? "active" : ""}`}
              onClick={() => selectTab("recorder")}
            >
              <IconRecord size={17} />
              <span>Grabadora</span>
              {isRecording && <span className="vh-nav-badge rec">REC</span>}
            </button>
            <button
              type="button"
              className={`vh-nav-item ${tab === "soundboard" ? "active" : ""}`}
              onClick={() => selectTab("soundboard")}
            >
              <IconZap size={17} />
              <span>Soundboard</span>
              {sounds.length > 0 && <span className="vh-nav-badge">{sounds.length}</span>}
            </button>
            <button
              type="button"
              className={`vh-nav-item ${tab === "lab" ? "active" : ""}`}
              onClick={() => selectTab("lab")}
            >
              <IconFlask size={17} />
              <span>VoiceLab</span>
            </button>
            <button
              type="button"
              className={`vh-nav-item ${tab === "ai" ? "active" : ""}`}
              onClick={() => selectTab("ai")}
            >
              <IconSparkles size={17} />
              <span>Modelos IA</span>
            </button>
            <button
              type="button"
              className={`vh-nav-item ${tab === "settings" ? "active" : ""}`}
              onClick={() => selectTab("settings")}
            >
              <IconSettings size={17} />
              <span>Ajustes</span>
            </button>
          </nav>

          <div className="vh-sidebar-foot">
            <button
              type="button"
              className="btn-secondary"
              style={{ width: "100%", justifyContent: "flex-start" }}
              onClick={() => {
                setWheelOpen(true);
                if (typeof window !== "undefined" && window.innerWidth <= 840) {
                  setSidebarOpen(false);
                }
              }}
            >
              <IconWheel size={15} />
              Rueda Rápida
              <span style={{ marginLeft: "auto", fontSize: 10, color: "var(--text-dim)" }}>
                Ctrl+Shift+R
              </span>
            </button>
          </div>
        </div>
      </aside>

      {/* ==================== RIGHT BODY COLUMN ==================== */}
      <div className="vh-body">
        {/* ==================== SLIM RESPONSIVE TOP BAR ==================== */}
        <header className="vh-topbar">
          <div className="vh-top-left">
            <button
              type="button"
              className="vh-menu-toggle"
              onClick={() => setSidebarOpen((v) => !v)}
              title={sidebarOpen ? "Ocultar menú lateral" : "Mostrar menú lateral"}
              aria-label={sidebarOpen ? "Ocultar menú lateral" : "Mostrar menú lateral"}
            >
              {sidebarOpen ? <IconPanelClose size={17} /> : <IconPanelLeft size={17} />}
            </button>
            {!sidebarOpen && <BrandMark size={26} />}
            <h1 className="vh-page-title">{TAB_TITLES[tab]}</h1>
          </div>

          <div className="vh-top-actions">
            {availableUpdate && (
              <button
                type="button"
                className="vh-pill-cta update-ready"
                onClick={() => {
                  selectTab("settings");
                  setSettingsTab("updates");
                }}
                title="Nueva actualización disponible"
              >
                <IconDownload size={14} />
                v{availableUpdate.version}
              </button>
            )}
            <button
              type="button"
              className="vh-pill-cta"
              onClick={() => setWheelOpen(true)}
              title="Rueda rápida de voces (Ctrl+Shift+R)"
            >
              <IconWheel size={15} />
              <span className="vh-pill-label-hide-sm">Rueda</span>
            </button>
            <button
              type="button"
              className={`vh-pill-cta ${status.cleanup.noiseSuppression ? "live" : ""}`}
              onClick={() =>
                void updateCleanup({ noiseSuppression: !status.cleanup.noiseSuppression })
              }
              title="Anulación de ruido IA RNNoise (Ctrl+Shift+N)"
            >
              <IconShield size={15} />
              <span className="vh-pill-label-hide-sm">
                {status.cleanup.noiseSuppression ? "Ruido IA ON" : "Ruido IA"}
              </span>
            </button>
            <button
              type="button"
              className={`vh-pill-cta ${status.hearMyself ? "ear-on" : ""}`}
              onClick={() => void toggleHearMyself()}
              title="Activar/desactivar retorno (Ctrl+Shift+H)"
            >
              <IconEar size={15} />
              <span className="vh-pill-label-hide-sm">
                {status.hearMyself ? "Escuchándome" : "Escucharme"}
              </span>
            </button>
            <button
              type="button"
              className={`vh-pill-cta ${status.running ? "live" : "start"}`}
              onClick={() => void toggleEngine()}
            >
              {status.running ? <span className="pulse-dot" /> : <IconPower size={15} />}
              {status.running ? `EN VIVO • ${(status.sampleRate / 1000).toFixed(0)}k` : "Iniciar Audio"}
            </button>
          </div>
        </header>

        {/* ==================== MAIN WORKSPACE ==================== */}
        <main className="vh-main">
        <div className="vh-container">
          {error && (
            <div className="vh-banner error">
              <span>{error}</span>
              <button type="button" className="btn-secondary" onClick={() => setError(null)}>
                Cerrar
              </button>
            </div>
          )}

          {status.warning && (
            <div className="vh-banner warn">
              <span>{status.warning}</span>
              <button
                type="button"
                className="btn-secondary"
                onClick={() => {
                  setTab("settings");
                  setSettingsTab("apps");
                }}
              >
                Ver guía cable virtual
              </button>
            </div>
          )}

          {/* ==================== TAB: VOICES ==================== */}
          {tab === "voices" && (
            <>
              <section className="vh-status-strip">
                <div className="vh-panel">
                  <div className="vh-panel-head">
                    <div>
                      <h2>Ruta de audio en vivo</h2>
                      <p>
                        {status.running
                          ? "Motor WASAPI activo. Usa Ctrl+Shift+O para la Superposición y Ctrl+Shift+R para la Rueda."
                          : "Pulsa «Iniciar Audio» arriba para encender tu micrófono y escucharte al instante."}
                      </p>
                    </div>
                    <div style={{ display: "flex", gap: 8 }}>
                      <button
                        type="button"
                        className="btn-secondary"
                        onClick={() => void handleTestTone()}
                      >
                        <IconBell size={14} />
                        Probar altavoz
                      </button>
                      <button
                        type="button"
                        className="btn-secondary"
                        onClick={() => {
                          setTab("settings");
                          setSettingsTab("overlay");
                        }}
                      >
                        <IconMonitor size={14} />
                        {overlayCfg.enabled ? "Overlay ON" : "Superposición"}
                      </button>
                    </div>
                  </div>
                  <div className="route-pills">
                    <span className="route-badge">
                      <IconMic size={13} /> <strong>{activeInName}</strong>
                    </span>
                    <span className="route-badge">
                      <IconVideo size={13} /> <strong>{activeVirtualName}</strong>
                    </span>
                    <span className="route-badge">
                      <IconHeadphones size={13} /> <strong>{activeMonitorName}</strong>
                    </span>
                  </div>
                </div>

                <div className="vh-panel">
                  <div className="vh-panel-head">
                    <div>
                      <h2>Ajuste rápido: {activePreset.name}</h2>
                      <p>Tono y timbre inmediatos sin salir de tus llamadas.</p>
                    </div>
                    <button
                      type="button"
                      className="btn-secondary"
                      onClick={() => {
                        const orig = presets.find((p) => p.id === activePreset.id);
                        if (orig) void handleApplyPreset(orig);
                        else void updateDsp(DEFAULT_DSP);
                      }}
                    >
                      <IconReset size={14} />
                      Reset
                    </button>
                  </div>
                  <div className="slider-grid">
                    <div className="studio-fader">
                      <div className="studio-fader-head">
                        <span>Tono (Pitch)</span>
                        <span>
                          {status.dspParams.pitchSemitones > 0 ? "+" : ""}
                          {status.dspParams.pitchSemitones.toFixed(1)} st
                        </span>
                      </div>
                      <input
                        type="range"
                        min={-12}
                        max={12}
                        step={0.5}
                        value={status.dspParams.pitchSemitones}
                        onChange={(e) => void updateDsp({ pitchSemitones: parseFloat(e.target.value) })}
                      />
                    </div>
                    <div className="studio-fader">
                      <div className="studio-fader-head">
                        <span>Timbre / Brillo</span>
                        <span>{Math.round(status.dspParams.toneTilt * 100)}%</span>
                      </div>
                      <input
                        type="range"
                        min={-1}
                        max={1}
                        step={0.05}
                        value={status.dspParams.toneTilt}
                        onChange={(e) => void updateDsp({ toneTilt: parseFloat(e.target.value) })}
                      />
                    </div>
                  </div>
                </div>
              </section>

              <div className="vh-toolbar">
                <div className="chip-row" role="tablist" aria-label="Categorías">
                  {categories.map((cat) => (
                    <button
                      key={cat}
                      type="button"
                      role="tab"
                      aria-selected={category === cat}
                      className={`filter-chip ${category === cat ? "active" : ""}`}
                      onClick={() => setCategory(cat)}
                    >
                      {cat === "Favoritas" && <IconStar size={12} filled={category === cat} />}
                      {cat}
                    </button>
                  ))}
                </div>
                <div className="search-input-wrap">
                  <IconSearch size={15} />
                  <input
                    type="text"
                    placeholder={`Buscar entre ${presets.length} voces...`}
                    value={search}
                    onChange={(e) => setSearch(e.target.value)}
                  />
                </div>
              </div>

              <section className="voice-deck-grid" aria-label="Tarjetas de voz">
                {filteredPresets.map((preset) => {
                  const isActive = status.activePresetId === preset.id;
                  const isFav = favorites.includes(preset.id);
                  return (
                    <div
                      key={preset.id}
                      role="button"
                      tabIndex={0}
                      className={`voice-deck-card ${isActive ? "active" : ""}`}
                      style={{ ["--card-accent" as string]: preset.accent }}
                      onClick={() => void handleApplyPreset(preset)}
                      onKeyDown={(e) => {
                        if (e.key === "Enter" || e.key === " ") {
                          e.preventDefault();
                          void handleApplyPreset(preset);
                        }
                      }}
                    >
                      <div className="deck-card-top">
                        <div
                          className="deck-icon-box"
                          style={{ color: preset.accent, borderColor: `${preset.accent}44` }}
                        >
                          {getPresetIcon(preset.id, 19)}
                        </div>
                        <div style={{ display: "flex", gap: 4 }}>
                          {preset.id.startsWith("user_") && (
                            <button
                              type="button"
                              className="deck-fav-btn"
                              aria-label={`Eliminar ${preset.name}`}
                              onClick={(e) => {
                                e.stopPropagation();
                                handleDeleteCustomVoice(preset.id);
                              }}
                            >
                              <IconTrash size={14} />
                            </button>
                          )}
                          <button
                            type="button"
                            className={`deck-fav-btn ${isFav ? "fav" : ""}`}
                            aria-label={isFav ? `Quitar ${preset.name} de favoritas` : `Marcar ${preset.name} como favorita`}
                            onClick={(e) => {
                              e.stopPropagation();
                              toggleFavorite(preset.id);
                            }}
                          >
                            <IconStar size={15} filled={isFav} />
                          </button>
                        </div>
                      </div>
                      <h3 className="deck-card-title">{preset.name}</h3>
                      <p className="deck-card-desc">{preset.description}</p>
                      <div className="deck-card-tags">
                        {isActive && <span className="mini-tag live">ACTIVA</span>}
                        <span className="mini-tag">{preset.category}</span>
                        {preset.params.pitchSemitones !== 0 && (
                          <span className="mini-tag">
                            {preset.params.pitchSemitones > 0 ? "+" : ""}
                            {preset.params.pitchSemitones} st
                          </span>
                        )}
                        {preset.params.doublePitchMix > 0 && <span className="mini-tag">Doble Voz</span>}
                        {preset.params.autotune > 0 && <span className="mini-tag">Auto-Tune</span>}
                        {Math.abs(preset.params.formantShift) > 0.1 && <span className="mini-tag">Formante</span>}
                        {preset.params.tremoloMix > 0 && <span className="mini-tag">Trémolo</span>}
                        {preset.params.chorusMix > 0 && <span className="mini-tag">Chorus</span>}
                        {preset.params.bitcrush > 0 && <span className="mini-tag">8-Bit</span>}
                        {preset.params.echoMix > 0 && <span className="mini-tag">Eco</span>}
                        {preset.params.robotMix > 0 && <span className="mini-tag">Robot</span>}
                      </div>
                    </div>
                  );
                })}
              </section>
            </>
          )}

          {/* ==================== TAB: TEXTO A VOZ IA ==================== */}
          {tab === "tts" && (
            <>
              <div className="vh-toolbar">
                <div className="chip-row" role="tablist" aria-label="Proveedor de Texto a Voz">
                  <button
                    type="button"
                    role="tab"
                    aria-selected={ttsProvider === "edge"}
                    className={`filter-chip ${ttsProvider === "edge" ? "active" : ""}`}
                    onClick={() => setTtsProvider("edge")}
                  >
                    <IconSparkles size={13} />
                    Edge Neural IA (Gratis • {ttsVoices.length || 25} voces)
                  </button>
                  <button
                    type="button"
                    role="tab"
                    aria-selected={ttsProvider === "elevenlabs"}
                    className={`filter-chip ${ttsProvider === "elevenlabs" ? "active" : ""}`}
                    onClick={() => {
                      setTtsProvider("elevenlabs");
                      if (!elBusy && elVoices.length === 0) {
                        void syncElevenLabsState(false);
                      }
                    }}
                  >
                    <IconMessage size={13} />
                    ElevenLabs IA ({elStatus.configured ? `${elVoices.length} voces` : "API Key propia"})
                  </button>
                </div>

                {ttsProvider === "elevenlabs" && elStatus.configured && (
                  <div style={{ display: "flex", gap: 8, alignItems: "center", flexWrap: "wrap" }}>
                    <span className="mini-tag live">ElevenLabs conectado</span>
                    <button
                      type="button"
                      className="btn-secondary"
                      disabled={elBusy}
                      onClick={() => void syncElevenLabsState(true)}
                    >
                      <IconRefresh size={14} />
                      {elBusy ? "Cargando..." : "Actualizar voces"}
                    </button>
                    <button
                      type="button"
                      className="btn-secondary"
                      onClick={() => void handleElevenLabsDisconnect()}
                    >
                      Desconectar
                    </button>
                  </div>
                )}
              </div>

              {ttsProvider === "elevenlabs" && !elStatus.configured && (
                <div className="vh-panel">
                  <div className="vh-panel-head">
                    <div>
                      <h2>Conectar tu API Key de ElevenLabs.io</h2>
                      <p>
                        Obtén una API Key gratuita (10,000 caracteres/mes) en{" "}
                        <strong>elevenlabs.io → Profile → API Keys</strong>. Tu clave vive solo en memoria RAM y nunca se guarda en disco.
                      </p>
                    </div>
                  </div>
                  <div style={{ display: "flex", gap: 10, flexWrap: "wrap", alignItems: "center" }}>
                    <input
                      type="password"
                      className="rec-input"
                      placeholder="Pega tu ElevenLabs xi-api-key (sk_...)"
                      value={elApiKeyInput}
                      onChange={(e) => setElApiKeyInput(e.target.value)}
                      onKeyDown={(e) => {
                        if (e.key === "Enter" && !elBusy) void handleElevenLabsConnect();
                      }}
                    />
                    <button
                      type="button"
                      className="btn-primary"
                      disabled={elBusy}
                      onClick={() => void handleElevenLabsConnect()}
                    >
                      {elBusy ? "Conectando..." : "Conectar ElevenLabs"}
                    </button>
                  </div>
                </div>
              )}

              <div className="tts-layout">
                <div className="vh-panel">
                  <div className="vh-panel-head">
                    <div>
                      <h2>
                        {ttsProvider === "elevenlabs"
                          ? `ElevenLabs IA${selectedElVoice ? ` • ${selectedElVoice.name}` : ""}`
                          : "Texto a Voz IA (Directo a Zoom / Discord / Meet)"}
                      </h2>
                      <p>
                        {ttsProvider === "elevenlabs"
                          ? "Voces ultrarrealistas de tu cuenta ElevenLabs (incluyendo tus voces clonadas o de Voice Library) directo al micrófono virtual o Soundboard."
                          : `Escribe cualquier frase y envíala con ${ttsVoices.length || 25} voces neuronales hispanas gratis + cualquiera de las ${allPresets.length} voces DSP encima.`}
                      </p>
                    </div>
                    <button
                      type="button"
                      className="btn-secondary danger"
                      onClick={() => void handleStopSounds()}
                    >
                      <IconStop size={14} />
                      Detener voz
                    </button>
                  </div>

                  <textarea
                    className="tts-textarea"
                    value={ttsText}
                    maxLength={ttsProvider === "elevenlabs" ? 1000 : 600}
                    placeholder="Escribe aquí lo que quieres decir en la llamada... (Ctrl + Enter para hablar)"
                    onChange={(e) => setTtsText(e.target.value)}
                    onKeyDown={(e) => {
                      if ((e.ctrlKey || e.metaKey) && e.key === "Enter" && !ttsBusy) {
                        e.preventDefault();
                        void handleSpeakTts(false);
                      }
                    }}
                  />

                  <div className="chip-row">
                    {QUICK_TTS_PHRASES.map((phrase) => (
                      <button
                        key={phrase}
                        type="button"
                        className="filter-chip"
                        onClick={() => setTtsText(phrase)}
                      >
                        {phrase.slice(0, 34)}...
                      </button>
                    ))}
                  </div>

                  <div className="slider-grid">
                    <div className="field-col">
                      <label htmlFor="tts-style">Estilo / Efecto DSP encima (opcional)</label>
                      <select
                        id="tts-style"
                        className="vh-select"
                        value={ttsPresetId}
                        onChange={(e) => setTtsPresetId(e.target.value)}
                      >
                        <option value="clean">Voz Original Pura (Sin filtro DSP)</option>
                        {presets
                          .filter((p) => p.id !== "clean")
                          .map((p) => (
                            <option key={p.id} value={p.id}>
                              Estilo {p.name} ({p.category})
                            </option>
                          ))}
                      </select>
                    </div>

                    {ttsProvider === "elevenlabs" ? (
                      <div className="field-col">
                        <label htmlFor="el-model">Modelo ElevenLabs</label>
                        <select
                          id="el-model"
                          className="vh-select"
                          value={elModelId}
                          onChange={(e) =>
                            setElModelId(
                              e.target.value === "eleven_multilingual_v2"
                                ? "eleven_multilingual_v2"
                                : "eleven_flash_v2_5",
                            )
                          }
                        >
                          <option value="eleven_flash_v2_5">Flash v2.5 (Ultrarrápido ~75 ms • 32 idiomas)</option>
                          <option value="eleven_multilingual_v2">Multilingual v2 (Máxima expresividad en español)</option>
                        </select>
                      </div>
                    ) : (
                      <>
                        <div className="studio-fader">
                          <div className="studio-fader-head">
                            <span>Velocidad</span>
                            <span>
                              {ttsRate > 0 ? "+" : ""}
                              {ttsRate}%
                            </span>
                          </div>
                          <input
                            type="range"
                            min={-40}
                            max={80}
                            step={5}
                            value={ttsRate}
                            onChange={(e) => setTtsRate(parseInt(e.target.value, 10))}
                          />
                        </div>

                        <div className="studio-fader">
                          <div className="studio-fader-head">
                            <span>Tono Neural</span>
                            <span>
                              {ttsPitch > 0 ? "+" : ""}
                              {ttsPitch} Hz
                            </span>
                          </div>
                          <input
                            type="range"
                            min={-40}
                            max={40}
                            step={2}
                            value={ttsPitch}
                            onChange={(e) => setTtsPitch(parseInt(e.target.value, 10))}
                          />
                        </div>
                      </>
                    )}
                  </div>

                  <div style={{ display: "flex", gap: 10, flexWrap: "wrap", alignItems: "center" }}>
                    <button
                      type="button"
                      className="btn-primary"
                      disabled={
                        ttsBusy ||
                        !ttsText.trim() ||
                        (ttsProvider === "elevenlabs" && (!elStatus.configured || !elSelectedId))
                      }
                      onClick={() => void handleSpeakTts(false)}
                    >
                      <IconSend size={15} />
                      {ttsBusy
                        ? ttsProvider === "elevenlabs"
                          ? "Generando en ElevenLabs..."
                          : "Generando voz IA..."
                        : ttsProvider === "elevenlabs"
                          ? "Hablar con ElevenLabs"
                          : "Hablar ahora"}
                    </button>
                    <button
                      type="button"
                      className="btn-secondary"
                      disabled={
                        ttsBusy ||
                        !ttsText.trim() ||
                        (ttsProvider === "elevenlabs" && (!elStatus.configured || !elSelectedId))
                      }
                      onClick={() => void handleSpeakTts(true)}
                    >
                      <IconPlus size={15} />
                      Hablar y guardar en Soundboard
                    </button>
                    <span style={{ fontSize: 11.5, color: "var(--text-dim)", marginLeft: "auto" }}>
                      {ttsText.length}/{ttsProvider === "elevenlabs" ? 1000 : 600} • Ctrl+Enter
                    </span>
                  </div>

                  {ttsInfo && <div className="vh-banner info">{ttsInfo}</div>}
                </div>

                {ttsProvider === "edge" ? (
                  <div className="vh-panel">
                    <div className="vh-panel-head">
                      <div>
                        <h2>Voces Hispanas IA ({ttsVoices.length})</h2>
                        <p>
                          Perú, México, España, Argentina, Colombia, Chile, Venezuela, Ecuador, Bolivia, Uruguay, Caribe, Latino US u Offline.
                        </p>
                      </div>
                    </div>
                    <div className="tts-voice-list">
                      {ttsVoices.map((v) => (
                        <button
                          key={v.id}
                          type="button"
                          className={`tts-voice-btn ${ttsVoiceId === v.id ? "active" : ""}`}
                          onClick={() => setTtsVoiceId(v.id)}
                        >
                          <strong>{v.name}</strong>
                          <span>
                            {v.gender} • {v.style}
                          </span>
                          <span style={{ color: "#c4b5fd" }}>{v.engine}</span>
                        </button>
                      ))}
                    </div>
                  </div>
                ) : (
                  <div className="vh-panel">
                    <div className="vh-panel-head">
                      <div>
                        <h2>Tus Voces de ElevenLabs ({elVoices.length})</h2>
                        <p>Incluye voces oficiales de ElevenLabs y las voces que añadas en tu Voice Library.</p>
                      </div>
                    </div>

                    {!elStatus.configured ? (
                      <div className="empty-box">
                        <IconSparkles size={24} />
                        <strong>API Key pendiente</strong>
                        <span>Pega tu clave de ElevenLabs arriba para cargar todas tus voces en español y multilingüe.</span>
                      </div>
                    ) : (
                      <>
                        <div className="search-input-wrap" style={{ maxWidth: "100%" }}>
                          <IconSearch size={15} />
                          <input
                            type="text"
                            placeholder="Buscar voz (narrador, español, femenina, clonada...)"
                            value={elSearch}
                            onChange={(e) => setElSearch(e.target.value)}
                          />
                        </div>

                        {elBusy ? (
                          <div className="empty-box">
                            <IconRefresh size={24} />
                            <strong>Cargando voces desde ElevenLabs...</strong>
                          </div>
                        ) : filteredElevenLabsVoices.length === 0 ? (
                          <div className="empty-box">
                            <strong>Sin coincidencias</strong>
                            <span>Prueba otro término o pulsa «Actualizar voces».</span>
                          </div>
                        ) : (
                          <div className="tts-voice-list">
                            {filteredElevenLabsVoices.map((v) => (
                              <button
                                key={v.voiceId}
                                type="button"
                                className={`tts-voice-btn ${elSelectedId === v.voiceId ? "active" : ""}`}
                                onClick={() => setElSelectedId(v.voiceId)}
                              >
                                <strong style={{ overflow: "hidden", textOverflow: "ellipsis" }}>
                                  {v.name}
                                </strong>
                                <span>
                                  {v.category}
                                  {v.gender ? ` • ${v.gender}` : ""}
                                  {v.accent ? ` • ${v.accent}` : ""}
                                </span>
                                {v.description && (
                                  <span style={{ color: "#c4b5fd", overflow: "hidden", textOverflow: "ellipsis" }}>
                                    {v.description}
                                  </span>
                                )}
                              </button>
                            ))}
                          </div>
                        )}
                      </>
                    )}
                  </div>
                )}
              </div>
            </>
          )}

          {/* ==================== TAB: GRABADORA DE VOZ ==================== */}
          {tab === "recorder" && (
            <div className="vh-panel">
              <div className="vh-panel-head">
                <div>
                  <h2>Grabadora de Voz con Efectos (.WAV Estudio)</h2>
                  <p>
                    Graba tu voz transformada + Soundboard + Texto a Voz IA en archivos <code>.wav</code> listos para WhatsApp, Discord o edición.
                  </p>
                </div>
                <div style={{ display: "flex", gap: 8 }}>
                  <button
                    type="button"
                    className="btn-secondary"
                    onClick={() => void handleOpenRecordingsFolder()}
                  >
                    <IconFolder size={14} />
                    Abrir carpeta
                  </button>
                  <button
                    type="button"
                    className="btn-secondary"
                    onClick={() => void refreshRecordings()}
                  >
                    <IconRefresh size={14} />
                    Actualizar
                  </button>
                </div>
              </div>

              <div className="rec-hero-box">
                <div>
                  <span style={{ fontSize: 11.5, color: "var(--text-muted)", fontWeight: 700, textTransform: "uppercase" }}>
                    {status.recording || meter.recording
                      ? `GRABANDO EN VIVO • ${activePreset.name}`
                      : status.running
                        ? `LISTO PARA GRABAR • ${activePreset.name}`
                        : "INICIA EL MOTOR DE AUDIO ARRIBA PARA GRABAR"}
                  </span>
                  <div className={`rec-timer ${status.recording || meter.recording ? "live" : ""}`}>
                    {formatTimer(meter.recording ? meter.recordingSec : status.recordingSec)}
                  </div>
                </div>

                <div style={{ display: "flex", gap: 10, alignItems: "center", flexWrap: "wrap" }}>
                  <input
                    type="text"
                    className="rec-input"
                    placeholder="Nombre del clip (opcional)"
                    value={recName}
                    disabled={status.recording || meter.recording}
                    onChange={(e) => setRecName(e.target.value)}
                  />
                  <button
                    type="button"
                    className={`btn-record ${status.recording || meter.recording ? "live" : ""}`}
                    onClick={() => void handleToggleRecording()}
                  >
                    {status.recording || meter.recording ? (
                      <>
                        <IconStop size={14} />
                        Detener y guardar .WAV
                      </>
                    ) : (
                      <>
                        <IconRecord size={15} />
                        Grabar ahora
                      </>
                    )}
                  </button>
                  <span className="kbd-badge">Ctrl + Shift + G</span>
                </div>
              </div>

              <div className="setting-row" style={{ paddingTop: 4 }}>
                <div>
                  <strong>Agregar automáticamente al Soundboard al detener</strong>
                  <span>
                    Carpeta de guardado: <code>{recordingsDir || "Documentos\\VoiceHispano\\Grabaciones"}</code>
                  </span>
                </div>
                <Switch
                  checked={recAutoSoundboard}
                  label="Agregar grabación al Soundboard automáticamente"
                  onChange={() => setRecAutoSoundboard((v) => !v)}
                />
              </div>

              {recNotice && <div className="vh-banner info">{recNotice}</div>}

              {recordings.length === 0 ? (
                <div className="empty-box">
                  <IconRecord size={28} />
                  <strong>Aún no tienes grabaciones guardadas</strong>
                  <span>Enciende «Iniciar Audio» y pulsa «Grabar ahora» (o Ctrl + Shift + G).</span>
                </div>
              ) : (
                <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
                  {recordings.map((r) => (
                    <div key={r.id} className="rec-row">
                      <div className="rec-meta">
                        <strong title={r.path}>{r.name}.wav</strong>
                        <span>
                          {r.durationSec.toFixed(1)} s • {(r.sampleRate / 1000).toFixed(0)} kHz •{" "}
                          {formatBytes(r.sizeBytes)}
                        </span>
                      </div>
                      <div style={{ display: "flex", gap: 8 }}>
                        <button
                          type="button"
                          className="btn-secondary"
                          onClick={() => void handlePlayRecording(r.path)}
                          title="Reproducir en tu monitor y micrófono virtual"
                        >
                          <IconPlay size={14} />
                          Reproducir
                        </button>
                        <button
                          type="button"
                          className="btn-secondary"
                          onClick={() => void handleRecordingToSoundboard(r.path)}
                          title="Enviar como botón al Soundboard"
                        >
                          <IconPlus size={14} />
                          Soundboard
                        </button>
                        <button
                          type="button"
                          className="btn-secondary danger"
                          aria-label={`Eliminar ${r.name}`}
                          onClick={() => void handleDeleteRecording(r.path)}
                        >
                          <IconTrash size={14} />
                        </button>
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </div>
          )}

          {/* ==================== TAB: SOUNDBOARD ==================== */}
          {tab === "soundboard" && (
            <div className="vh-panel">
              <div className="vh-panel-head">
                <div>
                  <h2>Soundboard Instantáneo</h2>
                  <p>
                    Dispara efectos `.mp3`, `.wav`, `.ogg`, `.flac` o frases guardadas desde Texto a Voz IA (detener con `Ctrl+Shift+S`).
                  </p>
                </div>
                <div style={{ display: "flex", gap: 8 }}>
                  <button type="button" className="btn-primary" onClick={() => void handleAddSound()}>
                    <IconPlus size={15} />
                    Agregar audios
                  </button>
                  <button
                    type="button"
                    className="btn-secondary danger"
                    onClick={() => void handleStopSounds()}
                  >
                    <IconStop size={14} />
                    Detener todo
                  </button>
                </div>
              </div>

              {sounds.length === 0 ? (
                <div className="empty-box">
                  <IconZap size={28} />
                  <strong>Aún no tienes sonidos cargados</strong>
                  <span>Agrega tus memes/efectos o guarda frases desde la pestaña «Texto a Voz IA».</span>
                  <button type="button" className="btn-primary" onClick={() => void handleAddSound()}>
                    <IconPlus size={15} />
                    Elegir archivos de audio
                  </button>
                </div>
              ) : (
                <div className="pad-grid">
                  {sounds.map((s) => (
                    <div key={s.id} className="pad-card">
                      <button
                        type="button"
                        className="pad-trigger"
                        onClick={() => void handlePlaySound(s.id)}
                      >
                        <div className="pad-badge-icon">
                          <IconPlay size={16} />
                        </div>
                        <strong style={{ fontSize: 13.5, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
                          {s.name}
                        </strong>
                        <span style={{ fontSize: 11.5, color: "var(--text-muted)" }}>
                          {s.durationSec.toFixed(1)} s • Click para disparar
                        </span>
                      </button>
                      <button
                        type="button"
                        className="pad-del"
                        aria-label={`Quitar ${s.name}`}
                        onClick={() => void handleRemoveSound(s.id)}
                      >
                        <IconTrash size={14} />
                      </button>
                    </div>
                  ))}
                </div>
              )}
            </div>
          )}

          {/* ==================== TAB: VOICELAB (EXPANDED 19 DSP CONTROLS) ==================== */}
          {tab === "lab" && (
            <div className="vh-panel">
              <div className="vh-panel-head">
                <div>
                  <h2>VoiceLab — Consola DSP Pro (19 Parámetros)</h2>
                  <p>Combina Auto-Tune, formantes vocales, trémolo/ventilador, doble pitch, chorus, eco, bitcrusher 8-bit y reverb en tiempo real.</p>
                </div>
                <div style={{ display: "flex", alignItems: "center", gap: 12 }}>
                  <span style={{ fontSize: 12.5, color: "var(--text-muted)" }}>
                    DSP {status.dspParams.enabled ? "Activo" : "Bypass"}
                  </span>
                  <Switch
                    checked={status.dspParams.enabled}
                    label="Activar cadena DSP"
                    onChange={() => void toggleDspEnabled()}
                  />
                  <button
                    type="button"
                    className="btn-secondary"
                    onClick={() => void updateDsp(DEFAULT_DSP)}
                  >
                    <IconReset size={14} />
                    Resetear todo
                  </button>
                </div>
              </div>

              <div style={{ display: "flex", gap: 10, flexWrap: "wrap", alignItems: "center", paddingTop: 4 }}>
                <input
                  type="text"
                  className="rec-input"
                  placeholder="Nombre para guardar esta voz..."
                  value={customVoiceName}
                  onChange={(e) => setCustomVoiceName(e.target.value)}
                />
                <button type="button" className="btn-primary" onClick={handleSaveCustomVoice}>
                  <IconSave size={15} />
                  Guardar como voz personalizada
                </button>
              </div>

              <div className="lab-group-title">Tono, Doble Voz y Dinámica</div>
              <div className="slider-grid">
                <div className="studio-fader">
                  <div className="studio-fader-head">
                    <span>Tono Principal (Pitch)</span>
                    <span>
                      {status.dspParams.pitchSemitones > 0 ? "+" : ""}
                      {status.dspParams.pitchSemitones.toFixed(1)} st
                    </span>
                  </div>
                  <input
                    type="range"
                    min={-12}
                    max={12}
                    step={0.5}
                    value={status.dspParams.pitchSemitones}
                    onChange={(e) => void updateDsp({ pitchSemitones: parseFloat(e.target.value) })}
                  />
                </div>
                <div className="studio-fader">
                  <div className="studio-fader-head">
                    <span>Doble Voz / Sub-Octava (Mix)</span>
                    <span>{Math.round(status.dspParams.doublePitchMix * 100)}%</span>
                  </div>
                  <input
                    type="range"
                    min={0}
                    max={1}
                    step={0.02}
                    value={status.dspParams.doublePitchMix}
                    onChange={(e) => void updateDsp({ doublePitchMix: parseFloat(e.target.value) })}
                  />
                </div>
                <div className="studio-fader">
                  <div className="studio-fader-head">
                    <span>Tono de Doble Voz</span>
                    <span>
                      {status.dspParams.doublePitchSemitones > 0 ? "+" : ""}
                      {status.dspParams.doublePitchSemitones.toFixed(1)} st
                    </span>
                  </div>
                  <input
                    type="range"
                    min={-12}
                    max={12}
                    step={0.5}
                    value={status.dspParams.doublePitchSemitones}
                    onChange={(e) => void updateDsp({ doublePitchSemitones: parseFloat(e.target.value) })}
                  />
                </div>
                <div className="studio-fader">
                  <div className="studio-fader-head">
                    <span>Timbre / Brillo</span>
                    <span>{Math.round(status.dspParams.toneTilt * 100)}%</span>
                  </div>
                  <input
                    type="range"
                    min={-1}
                    max={1}
                    step={0.05}
                    value={status.dspParams.toneTilt}
                    onChange={(e) => void updateDsp({ toneTilt: parseFloat(e.target.value) })}
                  />
                </div>
                <div className="studio-fader">
                  <div className="studio-fader-head">
                    <span>Auto-Tune (Cuantizador C/Am)</span>
                    <span>{Math.round(status.dspParams.autotune * 100)}%</span>
                  </div>
                  <input
                    type="range"
                    min={0}
                    max={1}
                    step={0.02}
                    value={status.dspParams.autotune}
                    onChange={(e) => void updateDsp({ autotune: parseFloat(e.target.value) })}
                  />
                </div>
                <div className="studio-fader">
                  <div className="studio-fader-head">
                    <span>Formante / Resonancia Vocal</span>
                    <span>
                      {status.dspParams.formantShift > 0 ? "+" : ""}
                      {Math.round(status.dspParams.formantShift * 100)}%
                    </span>
                  </div>
                  <input
                    type="range"
                    min={-1}
                    max={1}
                    step={0.05}
                    value={status.dspParams.formantShift}
                    onChange={(e) => void updateDsp({ formantShift: parseFloat(e.target.value) })}
                  />
                </div>
                <div className="studio-fader">
                  <div className="studio-fader-head">
                    <span>Puerta de Ruido (Gate)</span>
                    <span>{Math.round(status.dspParams.gateThresholdDb)} dB</span>
                  </div>
                  <input
                    type="range"
                    min={-80}
                    max={-20}
                    step={1}
                    value={status.dspParams.gateThresholdDb}
                    onChange={(e) => void updateDsp({ gateThresholdDb: parseFloat(e.target.value) })}
                  />
                </div>
              </div>

              <div className="lab-group-title">Modulación, Eco y Espacio</div>
              <div className="slider-grid">
                <div className="studio-fader">
                  <div className="studio-fader-head">
                    <span>Chorus / Vibrato / Wobble</span>
                    <span>{Math.round(status.dspParams.chorusMix * 100)}%</span>
                  </div>
                  <input
                    type="range"
                    min={0}
                    max={1}
                    step={0.02}
                    value={status.dspParams.chorusMix}
                    onChange={(e) => void updateDsp({ chorusMix: parseFloat(e.target.value) })}
                  />
                </div>
                <div className="studio-fader">
                  <div className="studio-fader-head">
                    <span>Velocidad Chorus / LFO</span>
                    <span>{status.dspParams.chorusRateHz.toFixed(1)} Hz</span>
                  </div>
                  <input
                    type="range"
                    min={0.2}
                    max={12}
                    step={0.2}
                    value={status.dspParams.chorusRateHz}
                    onChange={(e) => void updateDsp({ chorusRateHz: parseFloat(e.target.value) })}
                  />
                </div>
                <div className="studio-fader">
                  <div className="studio-fader-head">
                    <span>Eco / Delay (Mix)</span>
                    <span>{Math.round(status.dspParams.echoMix * 100)}%</span>
                  </div>
                  <input
                    type="range"
                    min={0}
                    max={1}
                    step={0.02}
                    value={status.dspParams.echoMix}
                    onChange={(e) => void updateDsp({ echoMix: parseFloat(e.target.value) })}
                  />
                </div>
                <div className="studio-fader">
                  <div className="studio-fader-head">
                    <span>Tiempo de Eco</span>
                    <span>{Math.round(status.dspParams.echoMs)} ms</span>
                  </div>
                  <input
                    type="range"
                    min={40}
                    max={480}
                    step={10}
                    value={status.dspParams.echoMs}
                    onChange={(e) => void updateDsp({ echoMs: parseFloat(e.target.value) })}
                  />
                </div>
                <div className="studio-fader">
                  <div className="studio-fader-head">
                    <span>Trémolo / Ventilador (Mix)</span>
                    <span>{Math.round(status.dspParams.tremoloMix * 100)}%</span>
                  </div>
                  <input
                    type="range"
                    min={0}
                    max={1}
                    step={0.02}
                    value={status.dspParams.tremoloMix}
                    onChange={(e) => void updateDsp({ tremoloMix: parseFloat(e.target.value) })}
                  />
                </div>
                <div className="studio-fader">
                  <div className="studio-fader-head">
                    <span>Velocidad Trémolo / Chopper</span>
                    <span>{status.dspParams.tremoloHz.toFixed(1)} Hz</span>
                  </div>
                  <input
                    type="range"
                    min={1}
                    max={30}
                    step={0.5}
                    value={status.dspParams.tremoloHz}
                    onChange={(e) => void updateDsp({ tremoloHz: parseFloat(e.target.value) })}
                  />
                </div>
                <div className="studio-fader">
                  <div className="studio-fader-head">
                    <span>Reverb / Cueva</span>
                    <span>{Math.round(status.dspParams.reverbMix * 100)}%</span>
                  </div>
                  <input
                    type="range"
                    min={0}
                    max={1}
                    step={0.02}
                    value={status.dspParams.reverbMix}
                    onChange={(e) => void updateDsp({ reverbMix: parseFloat(e.target.value) })}
                  />
                </div>
              </div>

              <div className="lab-group-title">Textura, Robot y Filtros</div>
              <div className="slider-grid">
                <div className="studio-fader">
                  <div className="studio-fader-head">
                    <span>Robot / Modulador</span>
                    <span>{Math.round(status.dspParams.robotMix * 100)}%</span>
                  </div>
                  <input
                    type="range"
                    min={0}
                    max={1}
                    step={0.02}
                    value={status.dspParams.robotMix}
                    onChange={(e) => void updateDsp({ robotMix: parseFloat(e.target.value) })}
                  />
                </div>
                <div className="studio-fader">
                  <div className="studio-fader-head">
                    <span>Frecuencia Robot</span>
                    <span>{Math.round(status.dspParams.robotFreqHz)} Hz</span>
                  </div>
                  <input
                    type="range"
                    min={25}
                    max={300}
                    step={5}
                    value={status.dspParams.robotFreqHz}
                    onChange={(e) => void updateDsp({ robotFreqHz: parseFloat(e.target.value) })}
                  />
                </div>
                <div className="studio-fader">
                  <div className="studio-fader-head">
                    <span>Bitcrusher (8-Bit / Lo-Fi)</span>
                    <span>{Math.round(status.dspParams.bitcrush * 100)}%</span>
                  </div>
                  <input
                    type="range"
                    min={0}
                    max={1}
                    step={0.02}
                    value={status.dspParams.bitcrush}
                    onChange={(e) => void updateDsp({ bitcrush: parseFloat(e.target.value) })}
                  />
                </div>
                <div className="studio-fader">
                  <div className="studio-fader-head">
                    <span>Radio / Walkie</span>
                    <span>{Math.round(status.dspParams.radioMix * 100)}%</span>
                  </div>
                  <input
                    type="range"
                    min={0}
                    max={1}
                    step={0.02}
                    value={status.dspParams.radioMix}
                    onChange={(e) => void updateDsp({ radioMix: parseFloat(e.target.value) })}
                  />
                </div>
                <div className="studio-fader">
                  <div className="studio-fader-head">
                    <span>Bajo el Agua (Low-Pass)</span>
                    <span>{Math.round(status.dspParams.lowpassMix * 100)}%</span>
                  </div>
                  <input
                    type="range"
                    min={0}
                    max={1}
                    step={0.02}
                    value={status.dspParams.lowpassMix}
                    onChange={(e) => void updateDsp({ lowpassMix: parseFloat(e.target.value) })}
                  />
                </div>
                <div className="studio-fader">
                  <div className="studio-fader-head">
                    <span>Saturación (Drive)</span>
                    <span>{Math.round(status.dspParams.drive * 100)}%</span>
                  </div>
                  <input
                    type="range"
                    min={0}
                    max={1}
                    step={0.02}
                    value={status.dspParams.drive}
                    onChange={(e) => void updateDsp({ drive: parseFloat(e.target.value) })}
                  />
                </div>
              </div>
            </div>
          )}

          {/* ==================== TAB: AI MODELS ==================== */}
          {tab === "ai" && (
            <>
              <div className="vh-panel">
                <div className="vh-panel-head">
                  <div>
                    <h2>Modelos Locales ONNX / RVC</h2>
                    <p>
                      Coloca archivos <code>.onnx</code> propios o de licencia abierta en <code>models/</code> para conversión neuronal local.
                    </p>
                  </div>
                  <div style={{ display: "flex", gap: 8 }}>
                    <button type="button" className="btn-primary" onClick={() => void handleImportAiModel()}>
                      <IconPlus size={14} />
                      Importar .onnx
                    </button>
                    <button type="button" className="btn-secondary" onClick={() => void refreshAiModels()}>
                      <IconRefresh size={14} />
                      Reescanear
                    </button>
                  </div>
                </div>

                <div className="vh-banner info">
                  <span>
                    <IconCpu size={14} style={{ verticalAlign: "middle", marginRight: 6 }} />
                    {status.aiBackendCompiled
                      ? "Backend ONNX DirectML compilado."
                      : `Motor DSP pro activo (${presets.length || 44} voces clean-room) • Ranura ONNX preparada (--features ai-onnx). Por derechos de autor no se extraen ni redistribuyen pesos propietarios.`}
                  </span>
                </div>

                {aiModels.length === 0 ? (
                  <div className="empty-box">
                    <IconSparkles size={26} />
                    <strong>Carpeta models/ vacía</strong>
                    <span>Agrega modelos compatibles (.onnx) y pulsa Reescanear.</span>
                  </div>
                ) : (
                  <div className="repo-grid">
                    <div
                      className="repo-box"
                      style={{
                        cursor: "pointer",
                        borderColor: status.activeAiModel === null ? "var(--brand)" : undefined,
                      }}
                      onClick={() => void handleSelectAiModel(null)}
                    >
                      <span className="mini-tag">DSP</span>
                      <strong>Solo filtros DSP</strong>
                      <p>Latencia ultrabaja (&lt;5 ms)</p>
                    </div>
                    {aiModels.map((m) => (
                      <div
                        key={m.id}
                        className="repo-box"
                        style={{
                          cursor: "pointer",
                          borderColor: status.activeAiModel === m.id ? "var(--brand)" : undefined,
                        }}
                        onClick={() => void handleSelectAiModel(m.id)}
                      >
                        <span className="mini-tag">ONNX</span>
                        <strong>{m.name}</strong>
                        <p>{formatBytes(m.sizeBytes)}</p>
                      </div>
                    ))}
                  </div>
                )}
              </div>

              <div className="vh-panel">
                <div className="vh-panel-head">
                  <div>
                    <h2>Proyectos Open-Source en GitHub (RVC / Clonación local)</h2>
                    <p>
                      Repositorios públicos recomendados para entrenar o correr modelos RVC de personajes con tu mismo cable virtual.
                    </p>
                  </div>
                </div>
                <div className="repo-grid">
                  {GITHUB_ECOSYSTEM.map((r) => (
                    <div key={r.name} className="repo-box">
                      <span className="mini-tag">{r.tag}</span>
                      <strong>{r.name}</strong>
                      <code>https://{r.url}</code>
                      <p>{r.desc}</p>
                    </div>
                  ))}
                </div>
              </div>
            </>
          )}

          {/* ==================== TAB: SETTINGS ==================== */}
          {tab === "settings" && (
            <>
              <div className="chip-row" role="tablist">
                <button
                  type="button"
                  role="tab"
                  aria-selected={settingsTab === "audio"}
                  className={`filter-chip ${settingsTab === "audio" ? "active" : ""}`}
                  onClick={() => setSettingsTab("audio")}
                >
                  <IconHeadphones size={14} />
                  Audio
                </button>
                <button
                  type="button"
                  role="tab"
                  aria-selected={settingsTab === "overlay"}
                  className={`filter-chip ${settingsTab === "overlay" ? "active" : ""}`}
                  onClick={() => setSettingsTab("overlay")}
                >
                  <IconMonitor size={14} />
                  Superposición (Overlay)
                </button>
                <button
                  type="button"
                  role="tab"
                  aria-selected={settingsTab === "shortcuts"}
                  className={`filter-chip ${settingsTab === "shortcuts" ? "active" : ""}`}
                  onClick={() => setSettingsTab("shortcuts")}
                >
                  <IconKeyboard size={14} />
                  Atajos globales
                </button>
                <button
                  type="button"
                  role="tab"
                  aria-selected={settingsTab === "apps"}
                  className={`filter-chip ${settingsTab === "apps" ? "active" : ""}`}
                  onClick={() => setSettingsTab("apps")}
                >
                  <IconVideo size={14} />
                  Zoom / Discord / Meet
                </button>
                <button
                  type="button"
                  role="tab"
                  aria-selected={settingsTab === "updates"}
                  className={`filter-chip ${settingsTab === "updates" ? "active" : ""}`}
                  onClick={() => setSettingsTab("updates")}
                >
                  <IconDownload size={14} />
                  Actualizaciones
                </button>
              </div>

              {settingsTab === "audio" && (
                <div className="settings-grid">
                  <div className="vh-panel">
                    <div className="vh-panel-head">
                      <div>
                        <h2>Dispositivos de Audio (WASAPI)</h2>
                        <p>Si pruebas en tu laptop sin cable virtual, deja Salida Virtual en «Solo Monitor».</p>
                      </div>
                      <button
                        type="button"
                        className="btn-secondary"
                        onClick={() => void refreshDevices()}
                      >
                        <IconRefresh size={14} />
                        Redetectar
                      </button>
                    </div>

                    <div className="field-col">
                      <label htmlFor="vh-in">1. Micrófono físico (Entrada)</label>
                      <select
                        id="vh-in"
                        className="vh-select"
                        value={selectedInput}
                        disabled={status.running}
                        onChange={(e) => setSelectedInput(e.target.value)}
                      >
                        {devices.inputs.map((d) => (
                          <option key={d.id} value={d.id}>
                            {d.isVirtual ? "[VIRTUAL] " : ""}
                            {d.name} ({Math.round(d.sampleRate / 1000)} kHz)
                          </option>
                        ))}
                      </select>
                    </div>

                    <div className="field-col">
                      <label htmlFor="vh-vout">2. Salida Virtual (para Discord / Zoom / Meet)</label>
                      <select
                        id="vh-vout"
                        className="vh-select"
                        value={selectedVirtualOut}
                        disabled={status.running}
                        onChange={(e) => setSelectedVirtualOut(e.target.value)}
                      >
                        <option value="">(Solo Monitor — probar directo en mi laptop)</option>
                        {devices.outputs.map((d) => (
                          <option key={d.id} value={d.id}>
                            {d.isVirtual ? "[VIRTUAL] " : ""}
                            {d.name} ({Math.round(d.sampleRate / 1000)} kHz)
                          </option>
                        ))}
                      </select>
                    </div>

                    <div className="field-col">
                      <label htmlFor="vh-mon">3. Monitor / Auriculares (Escucharme)</label>
                      <select
                        id="vh-mon"
                        className="vh-select"
                        value={selectedMonitor}
                        disabled={status.running}
                        onChange={(e) => setSelectedMonitor(e.target.value)}
                      >
                        <option value="">(Sin monitor)</option>
                        {devices.outputs.map((d) => (
                          <option key={d.id} value={d.id}>
                            {d.isVirtual ? "[VIRTUAL] " : ""}
                            {d.name} ({Math.round(d.sampleRate / 1000)} kHz)
                          </option>
                        ))}
                      </select>
                    </div>

                    <div style={{ display: "flex", gap: 10, marginTop: 4 }}>
                      <button type="button" className="btn-primary" onClick={() => void toggleEngine()}>
                        <IconPower size={15} />
                        {status.running ? "Detener motor" : "Iniciar motor con estos dispositivos"}
                      </button>
                      <button type="button" className="btn-secondary" onClick={() => void handleTestTone()}>
                        <IconBell size={14} />
                        Probar altavoz (Bip)
                      </button>
                    </div>
                  </div>

                  <div className="vh-panel">
                    <div className="vh-panel-head">
                      <div>
                        <h2>Limpieza Acústica IA (Ruido de fondo y Eco)</h2>
                        <p>
                          RNNoise neuronal a 48 kHz + supresor de eco/acople + compresor vocal en tiempo real.
                        </p>
                      </div>
                      <span className="mini-tag live">Voz IA (VAD): {vadPct}%</span>
                    </div>

                    <div className="setting-row">
                      <div>
                        <strong>Anulación de Ruido IA (RNNoise)</strong>
                        <span>Elimina ventiladores, tecleo, tráfico y bulla ambiental (Ctrl+Shift+N).</span>
                      </div>
                      <Switch
                        checked={status.cleanup.noiseSuppression}
                        label="Anulación de Ruido IA"
                        onChange={() =>
                          void updateCleanup({ noiseSuppression: !status.cleanup.noiseSuppression })
                        }
                      />
                    </div>

                    {status.cleanup.noiseSuppression && (
                      <div className="studio-fader">
                        <div className="studio-fader-head">
                          <span>Intensidad de supresión IA</span>
                          <span>{Math.round(status.cleanup.noiseSuppressionMix * 100)}%</span>
                        </div>
                        <input
                          type="range"
                          min={0.1}
                          max={1}
                          step={0.05}
                          value={status.cleanup.noiseSuppressionMix}
                          onChange={(e) =>
                            void updateCleanup({ noiseSuppressionMix: parseFloat(e.target.value) })
                          }
                        />
                      </div>
                    )}

                    <div className="setting-row">
                      <div>
                        <strong>Anti-Eco y Anti-Acople</strong>
                        <span>Atenúa el eco de habitación y el retorno de los altavoces de la laptop.</span>
                      </div>
                      <Switch
                        checked={status.cleanup.echoSuppression}
                        label="Anti-Eco y Anti-Acople"
                        onChange={() =>
                          void updateCleanup({ echoSuppression: !status.cleanup.echoSuppression })
                        }
                      />
                    </div>

                    {status.cleanup.echoSuppression && (
                      <div className="studio-fader">
                        <div className="studio-fader-head">
                          <span>Fuerza Anti-Eco</span>
                          <span>{Math.round(status.cleanup.echoSuppressionStrength * 100)}%</span>
                        </div>
                        <input
                          type="range"
                          min={0.1}
                          max={1}
                          step={0.05}
                          value={status.cleanup.echoSuppressionStrength}
                          onChange={(e) =>
                            void updateCleanup({
                              echoSuppressionStrength: parseFloat(e.target.value),
                            })
                          }
                        />
                      </div>
                    )}

                    <div className="setting-row">
                      <div>
                        <strong>Compresor Vocal de Estudio</strong>
                        <span>Mantiene tu volumen parejo en Zoom, Discord y Meet sin saturar.</span>
                      </div>
                      <Switch
                        checked={status.cleanup.vocalCompressor}
                        label="Compresor Vocal de Estudio"
                        onChange={() =>
                          void updateCleanup({ vocalCompressor: !status.cleanup.vocalCompressor })
                        }
                      />
                    </div>

                    <div className="setting-row">
                      <div>
                        <strong>Escucharme (Hear Myself)</strong>
                        <span>Usa auriculares en laptop para cero eco acústico al probar tu voz.</span>
                      </div>
                      <Switch
                        checked={status.hearMyself}
                        label="Escucharme"
                        onChange={() => void toggleHearMyself()}
                      />
                    </div>
                  </div>
                </div>
              )}

              {settingsTab === "overlay" && (
                <div className="settings-grid">
                  <div className="vh-panel">
                    <div className="vh-panel-head">
                      <div>
                        <h2>Configuración de Superposición (Overlay HUD)</h2>
                        <p>
                          Mantén el control sin salir de Zoom, Discord, Meet o tu juego: ve al instante qué voz está activa y tu nivel de audio en tiempo real.
                        </p>
                      </div>
                    </div>

                    <div className="setting-row">
                      <div>
                        <strong>Activar superposición flotante</strong>
                        <span>Abre una cápsula transparente siempre encima de tus ventanas.</span>
                      </div>
                      <Switch
                        checked={overlayCfg.enabled}
                        label="Activar superposición"
                        onChange={() => void updateOverlay({ enabled: !overlayCfg.enabled })}
                      />
                    </div>

                    <div className="setting-row">
                      <div>
                        <strong>Clic transparente (Click-through)</strong>
                        <span>Deja pasar tus clics al juego o videollamada debajo del indicador.</span>
                      </div>
                      <Switch
                        checked={overlayCfg.clickThrough}
                        label="Clic transparente"
                        onChange={() => void updateOverlay({ clickThrough: !overlayCfg.clickThrough })}
                      />
                    </div>

                    <div className="setting-row">
                      <div>
                        <strong>Mostrar / ocultar con atajo global</strong>
                        <span>Funciona incluso con VoiceHispano minimizado.</span>
                      </div>
                      <span className="kbd-badge">Ctrl + Shift + O</span>
                    </div>

                    <div className="setting-row">
                      <div>
                        <strong>Abrir Rueda Rápida de voces</strong>
                        <span>Selector radial instantáneo de tus 8 favoritas.</span>
                      </div>
                      <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
                        <span className="kbd-badge">Ctrl + Shift + R</span>
                        <button type="button" className="btn-secondary" onClick={() => setWheelOpen(true)}>
                          Probar
                        </button>
                      </div>
                    </div>
                  </div>

                  <div className="vh-panel">
                    <div className="vh-panel-head">
                      <div>
                        <h2>Posición en pantalla</h2>
                        <p>Elige la esquina donde flotará el indicador de VoiceHispano.</p>
                      </div>
                    </div>

                    <div className="overlay-preview-stage">
                      <div className="overlay-preview-grid" />
                      <div className="overlay-preview-label">Tu pantalla (Zoom / Discord / Juego)</div>
                      <div
                        className={`overlay-preview-hud pos-${overlayCfg.position}`}
                        style={{ opacity: overlayCfg.enabled ? 1 : 0.45 }}
                      >
                        <BrandMark size={18} />
                        <span>{activePreset.name}</span>
                        <span className="mini-tag live">{overlayCfg.enabled ? "ACTIVO" : "OCULTO"}</span>
                      </div>
                    </div>

                    <div className="field-col">
                      <label htmlFor="vh-ov-pos">Mostrar posición</label>
                      <select
                        id="vh-ov-pos"
                        className="vh-select"
                        value={overlayCfg.position}
                        onChange={(e) =>
                          void updateOverlay({
                            position: e.target.value as OverlayConfig["position"],
                          })
                        }
                      >
                        <option value="top-left">Arriba / Izquierda</option>
                        <option value="top-right">Arriba / Derecha</option>
                        <option value="bottom-left">Abajo / Izquierda</option>
                        <option value="bottom-right">Abajo / Derecha</option>
                      </select>
                    </div>
                  </div>
                </div>
              )}

              {settingsTab === "shortcuts" && (
                <div className="vh-panel">
                  <div className="vh-panel-head">
                    <div>
                      <h2>Atajos Globales de Teclado</h2>
                      <p>
                        Activos a nivel de sistema en Windows para controlar voz, silencio, overlay y tus primeras 4 favoritas (con estrella) sin salir de Zoom, Discord o juegos.
                      </p>
                    </div>
                  </div>

                  <div className="shortcut-list">
                    {shortcuts.map((sc) => (
                      <div key={sc.id} className="shortcut-row">
                        <div>
                          <strong style={{ display: "block", fontSize: 13.5 }}>{sc.label}</strong>
                          <span style={{ fontSize: 12, color: "var(--text-muted)" }}>{sc.description}</span>
                        </div>
                        <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                          <span className="mini-tag live">
                            {sc.registered ? "ACTIVO" : "OCUPADO"}
                          </span>
                          <span className="kbd-badge">{sc.keys}</span>
                        </div>
                      </div>
                    ))}
                  </div>
                </div>
              )}

              {settingsTab === "apps" && (
                <div className="vh-panel">
                  <div className="vh-panel-head">
                    <div>
                      <h2>Conectar VoiceHispano con Zoom, Discord y Google Meet</h2>
                      <p>
                        Recomendamos instalar el driver gratuito <strong>VB-Audio Virtual Cable</strong> para un micrófono virtual 100% dedicado.
                      </p>
                    </div>
                  </div>
                  <div className="repo-grid">
                    <div className="repo-box">
                      <span className="mini-tag">Paso 1 • Cable Virtual</span>
                      <strong>VB-Audio Virtual Cable</strong>
                      <code>https://vb-audio.com/Cable/</code>
                      <p>
                        Instálalo una vez y reinicia. Luego elige <code>CABLE Input</code> como Salida Virtual en VoiceHispano.
                      </p>
                    </div>
                    <div className="repo-box">
                      <span className="mini-tag">Discord</span>
                      <strong>Ajustes → Voz y Video</strong>
                      <p>
                        En <em>Dispositivo de entrada</em> elige <code>CABLE Output</code>. Desactiva supresión Krisp para conservar efectos extremos y TTS.
                      </p>
                    </div>
                    <div className="repo-box">
                      <span className="mini-tag">Zoom / Google Meet</span>
                      <strong>Configuración → Audio → Micrófono</strong>
                      <p>
                        Elige <code>CABLE Output</code> y pon la supresión de ruido en <strong>Bajo / Desactivado</strong> para que el Soundboard y TTS suenen nítidos.
                      </p>
                    </div>
                  </div>
                </div>
              )}

              {settingsTab === "updates" && (
                <div className="vh-panel">
                  <div className="vh-panel-head">
                    <div>
                      <h2>Actualizaciones automáticas (GitHub Releases)</h2>
                      <p>
                        Versión instalada: <strong>v{APP_VERSION}</strong> • Repositorio público:{" "}
                        <code>github.com/anjelojcr/voice-hispano</code>
                      </p>
                    </div>
                    <button
                      type="button"
                      className="btn-secondary"
                      disabled={checkingUpdate || installingUpdate}
                      onClick={() => void checkForUpdates(false)}
                    >
                      <IconRefresh size={14} />
                      {checkingUpdate ? "Buscando..." : "Buscar actualizaciones"}
                    </button>
                  </div>

                  <div className="vh-banner info">
                    <span>{updateMsg}</span>
                    {availableUpdate && (
                      <button
                        type="button"
                        className="btn-primary"
                        disabled={installingUpdate}
                        onClick={() => void installUpdateNow()}
                      >
                        <IconDownload size={15} />
                        {installingUpdate
                          ? "Instalando..."
                          : `Actualizar a v${availableUpdate.version}`}
                      </button>
                    )}
                  </div>
                </div>
              )}
            </>
          )}
        </div>
      </main>

      {/* ==================== DOCKED PRO-AUDIO CONSOLE BAR ==================== */}
      <footer className="vh-console" aria-label="Consola de mezcla en vivo">
        <div className="console-active">
          <div
            className="console-active-icon"
            style={{
              background: `${activePreset.accent}24`,
              color: activePreset.accent,
              border: `1px solid ${activePreset.accent}55`,
            }}
          >
            {getPresetIcon(activePreset.id, 19)}
          </div>
          <div className="console-active-copy">
            <strong>{activePreset.name}</strong>
            <span>
              {status.running
                ? status.dspParams.enabled
                  ? `Procesando • Gate ${meter.gateOpen ? "Abierta" : "Cerrada"}`
                  : "En bypass (voz directa)"
                : "Motor apagado"}
            </span>
          </div>
        </div>

        <div className="console-center">
          <div className="console-controls">
            <button
              type="button"
              className={`console-icon-btn ${status.dspParams.enabled ? "on-mint" : ""}`}
              onClick={() => void toggleDspEnabled()}
              title={status.dspParams.enabled ? "Pausar efectos (Ctrl+Shift+B)" : "Activar efectos (Ctrl+Shift+B)"}
              aria-label="Alternar efectos DSP"
            >
              <IconFlask size={16} />
            </button>
            <button
              type="button"
              className={`console-icon-btn ${status.hearMyself ? "on-violet" : ""}`}
              onClick={() => void toggleHearMyself()}
              title="Escucharme (Ctrl+Shift+H)"
              aria-label="Escucharme"
            >
              <IconEar size={16} />
            </button>
            <button
              type="button"
              className={`console-icon-btn ${status.micMuted ? "on-danger" : ""}`}
              onClick={() => void toggleMute()}
              title={status.micMuted ? "Reactivar micrófono (Ctrl+Shift+M)" : "Silenciar micrófono (Ctrl+Shift+M)"}
              aria-label="Silenciar micrófono"
            >
              {status.micMuted ? <IconMicOff size={16} /> : <IconMic size={16} />}
            </button>
            <button
              type="button"
              className={`console-icon-btn ${overlayCfg.enabled ? "on-violet" : ""}`}
              onClick={() => void updateOverlay({ enabled: !overlayCfg.enabled })}
              title="Superposición flotante (Ctrl+Shift+O)"
              aria-label="Alternar superposición"
            >
              <IconMonitor size={15} />
            </button>
            <button
              type="button"
              className={`console-icon-btn ${status.recording || meter.recording ? "rec-active" : ""}`}
              onClick={() => void handleToggleRecording()}
              title={
                status.recording || meter.recording
                  ? `Detener grabación (${formatTimer(meter.recording ? meter.recordingSec : status.recordingSec)})`
                  : "Grabar voz en .WAV (Ctrl+Shift+G)"
              }
              aria-label="Iniciar o detener grabación de voz"
            >
              {status.recording || meter.recording ? <IconStop size={14} /> : <IconRecord size={16} />}
            </button>
            <button
              type="button"
              className="console-icon-btn"
              onClick={() => void handleStopSounds()}
              title="Detener sonidos / TTS (Ctrl+Shift+S)"
              aria-label="Detener sonidos"
            >
              <IconStop size={14} />
            </button>
          </div>

          <div className="console-meters">
            <div className="vu-row">
              <span>MIC</span>
              <div className="vu-track">
                <div className="vu-fill" style={{ width: `${inPct}%` }} />
              </div>
              <span>{inPct}%</span>
            </div>
            <div className="vu-row">
              <span>OUT</span>
              <div className="vu-track">
                <div className="vu-fill" style={{ width: `${outPct}%` }} />
              </div>
              <span>{outPct}%</span>
            </div>
          </div>
        </div>

        <div className="console-gains">
          <div className="mini-fader">
            <div className="mini-fader-top">
              <span>
                <IconMic size={11} style={{ verticalAlign: "middle", marginRight: 3 }} />
                Mic
              </span>
              <span>{Math.round(status.micGain * 100)}%</span>
            </div>
            <input
              type="range"
              min={0}
              max={2}
              step={0.02}
              value={status.micGain}
              aria-label="Ganancia del micrófono"
              onChange={(e) => void updateVolumes(parseFloat(e.target.value), status.soundboardGain)}
            />
          </div>
          <div className="mini-fader">
            <div className="mini-fader-top">
              <span>
                <IconVolume size={11} style={{ verticalAlign: "middle", marginRight: 3 }} />
                FX/TTS
              </span>
              <span>{Math.round(status.soundboardGain * 100)}%</span>
            </div>
            <input
              type="range"
              min={0}
              max={1.5}
              step={0.02}
              value={status.soundboardGain}
              aria-label="Ganancia de Soundboard y TTS"
              onChange={(e) => void updateVolumes(status.micGain, parseFloat(e.target.value))}
            />
          </div>
        </div>
        </footer>
      </div>

      <VoiceWheel
        open={wheelOpen}
        presets={wheelPresets}
        activePresetId={status.activePresetId}
        dspEnabled={status.dspParams.enabled}
        onSelect={(p) => void handleApplyPreset(p)}
        onToggleBypass={() => void toggleDspEnabled()}
        onClose={() => setWheelOpen(false)}
      />
    </div>
  );
}
