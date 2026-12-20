import { getPresetIcon, IconFlask, IconPower } from "./icons";
import type { VoicePreset } from "./types";

interface VoiceWheelProps {
  open: boolean;
  presets: VoicePreset[];
  activePresetId: string;
  dspEnabled: boolean;
  onSelect: (preset: VoicePreset) => void;
  onToggleBypass: () => void;
  onClose: () => void;
}

export default function VoiceWheel({
  open,
  presets,
  activePresetId,
  dspEnabled,
  onSelect,
  onToggleBypass,
  onClose,
}: VoiceWheelProps) {
  if (!open) return null;

  const slots = presets.slice(0, 8);
  const radius = 148;

  return (
    <div className="wheel-backdrop" role="dialog" aria-modal="true" aria-label="Rueda rápida de voces" onClick={onClose}>
      <div className="wheel-stage" onClick={(e) => e.stopPropagation()}>
        <div className="wheel-ring" />

        {slots.map((p, idx) => {
          const angle = (idx / slots.length) * Math.PI * 2 - Math.PI / 2;
          const x = Math.cos(angle) * radius;
          const y = Math.sin(angle) * radius;
          const isActive = activePresetId === p.id;
          return (
            <button
              key={p.id}
              type="button"
              className={`wheel-node ${isActive ? "active" : ""}`}
              style={{
                transform: `translate(${x}px, ${y}px)`,
                ["--node-accent" as string]: p.accent,
              }}
              onClick={() => {
                onSelect(p);
                onClose();
              }}
            >
              <span className="wheel-node-icon" style={{ color: p.accent }}>
                {getPresetIcon(p.id, 18)}
              </span>
              <span className="wheel-node-label">{p.name}</span>
            </button>
          );
        })}

        <button
          type="button"
          className={`wheel-hub ${dspEnabled ? "on" : ""}`}
          onClick={onToggleBypass}
          title="Activar o pausar efectos DSP"
        >
          {dspEnabled ? <IconFlask size={22} /> : <IconPower size={22} />}
          <strong>{dspEnabled ? "DSP ON" : "BYPASS"}</strong>
          <span>ESC para cerrar</span>
        </button>
      </div>
    </div>
  );
}
