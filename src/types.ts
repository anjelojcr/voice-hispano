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
  activeAiModel: string | null;
  aiBackendCompiled: boolean;
  warning: string | null;
}

export interface AudioMeterEvent {
  inputPeak: number;
  outputPeak: number;
  gateOpen: boolean;
}
