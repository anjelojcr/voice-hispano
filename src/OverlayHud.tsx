import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { BrandMark, getPresetIcon, IconMicOff } from "./icons";
import type { AudioMeterEvent, EngineStatus, VoicePreset } from "./types";

export default function OverlayHud() {
  const [presets, setPresets] = useState<VoicePreset[]>([]);
  const [status, setStatus] = useState<EngineStatus | null>(null);
  const [meter, setMeter] = useState<AudioMeterEvent>({
    inputPeak: 0,
    outputPeak: 0,
    gateOpen: false,
    vadProb: 0,
    recording: false,
    recordingSec: 0,
  });

  useEffect(() => {
    void (async () => {
      try {
        const [p, st] = await Promise.all([
          invoke<VoicePreset[]>("get_presets"),
          invoke<EngineStatus>("get_engine_status"),
        ]);
        setPresets(p);
        setStatus(st);
      } catch {
        // Ignore preview outside Tauri.
      }
    })();

    let unStatus: (() => void) | undefined;
    let unMeter: (() => void) | undefined;
    void listen<EngineStatus>("engine-status", (ev) => setStatus(ev.payload)).then(
      (fn) => (unStatus = fn),
    );
    void listen<AudioMeterEvent>("audio-meter", (ev) => setMeter(ev.payload)).then(
      (fn) => (unMeter = fn),
    );
    return () => {
      unStatus?.();
      unMeter?.();
    };
  }, []);

  const active = presets.find((p) => p.id === status?.activePresetId);
  const accent = active?.accent ?? "#ff5e3a";
  const level = Math.min(100, Math.round(meter.outputPeak * 100));
  const running = status?.running ?? false;
  const muted = status?.micMuted ?? false;
  const bypassed = status ? !status.dspParams.enabled : false;
  const recording = meter.recording || (status?.recording ?? false);
  const recSec = meter.recording ? meter.recordingSec : (status?.recordingSec ?? 0);
  const recLabel = `${String(Math.floor(recSec / 60)).padStart(2, "0")}:${String(
    Math.floor(recSec % 60),
  ).padStart(2, "0")}`;

  return (
    <div className="overlay-hud-pill" style={{ ["--hud-accent" as string]: accent }}>
      <div className="hud-brand">
        <BrandMark size={24} />
        <span className={`hud-live-dot ${recording ? "rec" : running ? (muted ? "muted" : "on") : ""}`} />
      </div>

      <div className="hud-icon" style={{ color: accent, borderColor: `${accent}66` }}>
        {muted ? <IconMicOff size={16} /> : getPresetIcon(status?.activePresetId ?? "clean", 16)}
      </div>

      <div className="hud-copy">
        <strong>{active?.name ?? (status?.activePresetId === "custom" ? "VoiceLab" : "VoiceHispano")}</strong>
        <span>
          {recording
            ? `REC ${recLabel}`
            : !running
              ? "Detenido"
              : muted
                ? "Micrófono silenciado"
                : bypassed
                  ? "Bypass (Voz limpia)"
                  : "En vivo"}
        </span>
      </div>

      <div className="hud-bars" aria-hidden="true">
        <span style={{ height: `${Math.max(18, Math.round(level * 0.65))}%` }} />
        <span style={{ height: `${Math.max(24, level)}%` }} />
        <span style={{ height: `${Math.max(16, Math.round(level * 0.8))}%` }} />
      </div>
    </div>
  );
}
