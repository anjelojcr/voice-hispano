export interface AudioDeviceInfo {
  id: string;
  name: string;
  isDefault: boolean;
  isVirtual: boolean;
  sampleRate: number;
  channels: number;
}

export interface AudioDevicesResponse {
  inputs: AudioDeviceInfo[];
  outputs: AudioDeviceInfo[];
}

export interface DspParams {
  enabled: boolean;
  pitchSemitones: number;
  toneTilt: number;
  radioMix: number;
  robotFreqHz: number;
  robotMix: number;
  drive: number;
  reverbMix: number;
  gateThresholdDb: number;
  doublePitchSemitones: number;
  doublePitchMix: number;
  chorusMix: number;
  chorusRateHz: number;
  echoMix: number;
  echoMs: number;
  bitcrush: number;
  lowpassMix: number;
  autotune: number;
  formantShift: number;
  tremoloMix: number;
  tremoloHz: number;
}

export interface VoicePreset {
  id: string;
  name: string;
  category: string;
  description: string;
  accent: string;
  params: DspParams;
}

export interface SoundItem {
  id: string;
  name: string;
  path: string;
  durationSec: number;
  volume: number;
}

export interface AiModelInfo {
  id: string;
  name: string;
  path: string;
  sizeBytes: number;
  backendCompiled: boolean;
}

export interface TtsVoiceInfo {
  id: string;
  name: string;
  locale: string;
  region: string;
  gender: string;
  style: string;
  engine: string;
}

export interface TtsSpeakResult {
  durationSec: number;
  engineUsed: string;
  savedSound: SoundItem | null;
}

export interface ElevenLabsVoice {
  voiceId: string;
  name: string;
  category: string;
  accent: string;
  gender: string;
  description: string;
}

export interface ElevenLabsStatus {
  configured: boolean;
  voicesCount: number;
}

export interface OverlayConfig {
  enabled: boolean;
  position: "top-left" | "top-right" | "bottom-left" | "bottom-right";
  clickThrough: boolean;
}

export interface ShortcutInfo {
  id: string;
  label: string;
  keys: string;
  description: string;
  registered: boolean;
}

export interface RecordingItem {
  id: string;
  name: string;
  path: string;
  durationSec: number;
  sampleRate: number;
  sizeBytes: number;
  createdMs: number;
}

export interface StopRecordingResult {
  recording: RecordingItem;
  savedSound: SoundItem | null;
}

export interface AudioCleanupConfig {
  noiseSuppression: boolean;
  noiseSuppressionMix: number;
  echoSuppression: boolean;
  echoSuppressionStrength: number;
  vocalCompressor: boolean;
}

export interface EngineStatus {
  running: boolean;
  inputDevice: string | null;
  virtualOutputDevice: string | null;
  monitorDevice: string | null;
  sampleRate: number;
  hearMyself: boolean;
  micMuted: boolean;
  micGain: number;
  soundboardGain: number;
  activePresetId: string;
  dspParams: DspParams;
  cleanup: AudioCleanupConfig;
  activeAiModel: string | null;
  aiBackendCompiled: boolean;
  warning: string | null;
  recording: boolean;
  recordingSec: number;
}

export interface AudioMeterEvent {
  inputPeak: number;
  outputPeak: number;
  gateOpen: boolean;
  vadProb: number;
  recording: boolean;
  recordingSec: number;
}
