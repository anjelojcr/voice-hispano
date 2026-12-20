import type { CSSProperties, ReactNode } from "react";

interface IconProps {
  size?: number;
  className?: string;
  style?: CSSProperties;
}

const svgProps = (size: number, className?: string, style?: CSSProperties) => ({
  xmlns: "http://www.w3.org/2000/svg",
  width: size,
  height: size,
  viewBox: "0 0 24 24",
  fill: "none",
  stroke: "currentColor",
  strokeWidth: 2,
  strokeLinecap: "round" as const,
  strokeLinejoin: "round" as const,
  className,
  style,
  "aria-hidden": true,
});

export function BrandMark({ size = 28 }: { size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 36 36" fill="none" aria-hidden="true">
      <rect width="36" height="36" rx="10" fill="url(#vh-bg)" />
      <path
        d="M8.5 18v0M13 13.5v9M18 9.5v17M23 13.5v9M27.5 16v4"
        stroke="#FFFFFF"
        strokeWidth="2.8"
        strokeLinecap="round"
      />
      <defs>
        <linearGradient id="vh-bg" x1="2" y1="2" x2="34" y2="34" gradientUnits="userSpaceOnUse">
          <stop stopColor="#FF5E3A" />
          <stop offset="1" stopColor="#8B5CF6" />
        </linearGradient>
      </defs>
    </svg>
  );
}

export const IconMic = ({ size = 18, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M12 19v3m7-12v2a7 7 0 0 1-14 0v-2" />
    <rect width="6" height="13" x="9" y="2" rx="3" />
  </svg>
);

export const IconMicOff = ({ size = 18, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M12 19v3m3-12.66V5a3 3 0 0 0-5.68-1.33m7.63 13.28A7 7 0 0 1 5 12v-2m13.89 3.23A7 7 0 0 0 19 12v-2M2 2l20 20" />
    <path d="M9 9v3a3 3 0 0 0 5.12 2.12" />
  </svg>
);

export const IconZap = ({ size = 18, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M15.914 4a1.5 1.5 0 0 0-2.474-1.561l-9 9A1.5 1.5 0 0 0 5.5 14h4.002a.5.5 0 0 1 .471.666L8.086 20a1.5 1.5 0 0 0 2.475 1.56l9-9A1.5 1.5 0 0 0 18.5 10h-3.997a.5.5 0 0 1-.472-.667z" />
  </svg>
);

export const IconFlask = ({ size = 18, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M14 2v6a2 2 0 0 0 .245.96l5.51 10.08A2 2 0 0 1 18 22H6a2 2 0 0 1-1.755-2.96l5.51-10.08A2 2 0 0 0 10 8V2M6.453 15h11.094M8.5 2h7" />
  </svg>
);

export const IconEar = ({ size = 18, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M6 8.5a6.5 6.5 0 1 1 13 0c0 6-6 6-6 10a3.5 3.5 0 1 1-7 0" />
    <path d="M15 8.5a2.5 2.5 0 0 0-5 0v1a2 2 0 1 1 0 4" />
  </svg>
);

export const IconSliders = ({ size = 18, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M10 5H3m9 14H3M14 3v4m2 10v4m5-9h-9m9 7h-5m5-14h-7m-6 5v4m0-2H3" />
  </svg>
);

export const IconSettings = ({ size = 18, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M9.671 4.136a2.34 2.34 0 0 1 4.659 0a2.34 2.34 0 0 0 3.319 1.915a2.34 2.34 0 0 1 2.33 4.033a2.34 2.34 0 0 0 0 3.831a2.34 2.34 0 0 1-2.33 4.033a2.34 2.34 0 0 0-3.319 1.915a2.34 2.34 0 0 1-4.659 0a2.34 2.34 0 0 0-3.32-1.915a2.34 2.34 0 0 1-2.33-4.033a2.34 2.34 0 0 0 0-3.831A2.34 2.34 0 0 1 6.35 6.051a2.34 2.34 0 0 0 3.319-1.915" />
    <circle cx="12" cy="12" r="3" />
  </svg>
);

export const IconSparkles = ({ size = 18, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M11.017 2.814a1 1 0 0 1 1.966 0l1.051 5.558a2 2 0 0 0 1.594 1.594l5.558 1.051a1 1 0 0 1 0 1.966l-5.558 1.051a2 2 0 0 0-1.594 1.594l-1.051 5.558a1 1 0 0 1-1.966 0l-1.051-5.558a2 2 0 0 0-1.594-1.594l-5.558-1.051a1 1 0 0 1 0-1.966l5.558-1.051a2 2 0 0 0 1.594-1.594zM20 2v4m2-2h-4" />
    <circle cx="4" cy="20" r="2" />
  </svg>
);

export const IconPower = ({ size = 18, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M12 2v10m6.4-5.4a9 9 0 1 1-12.77.04" />
  </svg>
);

export const IconVolume = ({ size = 17, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298zM16 9a5 5 0 0 1 0 6m3.364 3.364a9 9 0 0 0 0-12.728" />
  </svg>
);

export const IconSearch = ({ size = 16, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="m21 21l-4.34-4.34" />
    <circle cx="11" cy="11" r="8" />
  </svg>
);

export const IconPlay = ({ size = 16, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M5 5a2 2 0 0 1 3.008-1.728l11.997 6.998a2 2 0 0 1 .003 3.458l-12 7A2 2 0 0 1 5 19z" />
  </svg>
);

export const IconStop = ({ size = 15, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <rect width="18" height="18" x="3" y="3" rx="2" />
  </svg>
);

export const IconPlus = ({ size = 17, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M5 12h14m-7-7v14" />
  </svg>
);

export const IconTrash = ({ size = 14, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M10 11v6m4-6v6m5-11v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6M3 6h18M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" />
  </svg>
);

export const IconRefresh = ({ size = 15, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M3 12a9 9 0 0 1 9-9a9.75 9.75 0 0 1 6.74 2.74L21 8" />
    <path d="M21 3v5h-5m5 4a9 9 0 0 1-9 9a9.75 9.75 0 0 1-6.74-2.74L3 16" />
    <path d="M8 16H3v5" />
  </svg>
);

export const IconHeadphones = ({ size = 17, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M3 14h3a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-7a9 9 0 0 1 18 0v7a2 2 0 0 1-2 2h-1a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2h3" />
  </svg>
);

export const IconCpu = ({ size = 17, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M12 20v2m0-20v2m5 16v2m0-20v2M2 12h2m-2 5h2M2 7h2m16 5h2m-2 5h2M20 7h2M7 20v2M7 2v2" />
    <rect width="16" height="16" x="4" y="4" rx="2" />
    <rect width="8" height="8" x="8" y="8" rx="1" />
  </svg>
);

export const IconStar = ({
  size = 15,
  filled = false,
  className,
}: IconProps & { filled?: boolean }) => (
  <svg {...svgProps(size, className)} fill={filled ? "currentColor" : "none"}>
    <path d="M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.12 2.12 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.12 2.12 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.12 2.12 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.12 2.12 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.12 2.12 0 0 0 1.597-1.16z" />
  </svg>
);

export const IconReset = ({ size = 15, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M3 12a9 9 0 1 0 9-9a9.75 9.75 0 0 0-6.74 2.74L3 8" />
    <path d="M3 3v5h5" />
  </svg>
);

export const IconBot = ({ size = 20, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M12 8V4H8" />
    <rect width="16" height="12" x="4" y="8" rx="2" />
    <path d="M2 14h2m16 0h2m-7-1v2m-6-2v2" />
  </svg>
);

export const IconRadio = ({ size = 20, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M16.247 7.761a6 6 0 0 1 0 8.478m2.828-11.306a10 10 0 0 1 0 14.134m-14.15 0a10 10 0 0 1 0-14.134m2.828 11.306a6 6 0 0 1 0-8.478" />
    <circle cx="12" cy="12" r="2" />
  </svg>
);

export const IconFlame = ({ size = 20, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M12 3q1 4 4 6.5t3 5.5a1 1 0 0 1-14 0a5 5 0 0 1 1-3a1 1 0 0 0 5 0c0-2-1.5-3-1.5-5q0-2 2.5-4" />
  </svg>
);

export const IconGhost = ({ size = 20, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M15 10v1m-7.472 9.472a1.6 1.6 0 0 1 2.277 0l1.057 1.056a1.6 1.6 0 0 0 2.276 0l1.057-1.056a1.6 1.6 0 0 1 2.277 0l1.114 1.114a1.4 1.4 0 0 0 2.414-1V10a8 8 0 0 0-16 0v10.586a1.4 1.4 0 0 0 2.414 1zM9 10v1" />
  </svg>
);

export const IconSmile = ({ size = 20, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <circle cx="12" cy="12" r="10" />
    <path d="M8 14s1.5 2 4 2s4-2 4-2M9 9h.01M15 9h.01" />
  </svg>
);

export const IconWaves = ({ size = 20, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M2 6c.6.5 1.2 1 2.5 1C7 7 7 5 9.5 5c2.6 0 2.4 2 5 2c2.5 0 2.5-2 5-2c1.3 0 1.9.5 2.5 1M2 12c.6.5 1.2 1 2.5 1c2.5 0 2.5-2 5-2c2.6 0 2.4 2 5 2c2.5 0 2.5-2 5-2c1.3 0 1.9.5 2.5 1M2 18c.6.5 1.2 1 2.5 1c2.5 0 2.5-2 5-2c2.6 0 2.4 2 5 2c2.5 0 2.5-2 5-2c1.3 0 1.9.5 2.5 1" />
  </svg>
);

export const IconVideo = ({ size = 17, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="m16 13l5.223 3.482a.5.5 0 0 0 .777-.416V7.87a.5.5 0 0 0-.752-.432L16 10.5" />
    <rect width="14" height="12" x="2" y="6" rx="2" />
  </svg>
);

export const IconMessage = ({ size = 18, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M22 17a2 2 0 0 1-2 2H6.828a2 2 0 0 0-1.414.586l-2.202 2.202A.71.71 0 0 1 2 21.286V5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2zM7 11h10M7 15h6M7 7h8" />
  </svg>
);

export const IconDownload = ({ size = 16, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M12 15V3m9 12v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
    <path d="m7 10l5 5l5-5" />
  </svg>
);

export const IconSend = ({ size = 16, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M10.03 15.76a3 3 0 0 0-1.8-1.8l-5.71-2.08a1 1 0 0 1 .1-1.8l17-7a1 1 0 0 1 1.3 1.3l-7 17a1 1 0 0 1-1.86-.04zM20.7 3.3L9.34 14.66" />
  </svg>
);

export const IconBell = ({ size = 15, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M10.268 21a2 2 0 0 0 3.464 0M22 8c0-2.3-.8-4.3-2-6M3.262 15.326A1 1 0 0 0 4 17h16a1 1 0 0 0 .74-1.673C19.41 13.956 18 12.499 18 8A6 6 0 0 0 6 8c0 4.499-1.411 5.956-2.738 7.326M4 2C2.8 3.7 2 5.7 2 8" />
  </svg>
);

export const IconMonitor = ({ size = 15, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <rect width="20" height="14" x="2" y="3" rx="2" />
    <path d="M8 21h8m-4-4v4" />
  </svg>
);

export const IconKeyboard = ({ size = 15, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M10 8h.01M12 12h.01M14 8h.01M16 12h.01M18 8h.01M6 8h.01M7 16h10m-9-4h.01" />
    <rect width="20" height="16" x="2" y="4" rx="2" />
  </svg>
);

export const IconWheel = ({ size = 15, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <circle cx="12" cy="12" r="10" />
    <path d="M6 12c0-1.7.7-3.2 1.8-4.2" />
    <circle cx="12" cy="12" r="2" />
    <path d="M18 12c0 1.7-.7 3.2-1.8 4.2" />
  </svg>
);

export const IconRecord = ({ size = 15, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <circle cx="12" cy="12" r="2.2" fill="currentColor" />
    <circle cx="12" cy="12" r="9.5" />
  </svg>
);

export const IconFolder = ({ size = 15, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="m6 14l1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2" />
  </svg>
);

export const IconPanelLeft = ({ size = 18, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <rect width="18" height="18" x="3" y="3" rx="2" />
    <path d="M9 3v18" />
  </svg>
);

export const IconPanelClose = ({ size = 18, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <rect width="18" height="18" x="3" y="3" rx="2" />
    <path d="M9 3v18m7-6l-3-3l3-3" />
  </svg>
);

export const IconClose = ({ size = 16, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M18 6L6 18M6 6l12 12" />
  </svg>
);

export const IconShield = ({ size = 16, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z" />
    <path d="m9 12l2 2l4-4" />
  </svg>
);

export const IconSave = ({ size = 15, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M15.2 3a2 2 0 0 1 1.4.6l3.8 3.8a2 2 0 0 1 .6 1.4V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z" />
    <path d="M17 21v-7a1 1 0 0 0-1-1H8a1 1 0 0 0-1 1v7M7 3v4a1 1 0 0 0 1 1h7" />
  </svg>
);

export const IconMusic = ({ size = 20, className, style }: IconProps) => (
  <svg {...svgProps(size, className, style)}>
    <path d="M9 18V5l12-2v13" />
    <circle cx="6" cy="18" r="3" />
    <circle cx="18" cy="16" r="3" />
  </svg>
);

export function getPresetIcon(presetId: string, size = 20): ReactNode {
  switch (presetId) {
    case "clean":
    case "streamer_pro":
      return <IconMic size={size} />;
    case "broadcaster":
    case "narrator_epic":
    case "sport_caster":
      return <IconHeadphones size={size} />;
    case "autotune_trap":
    case "autotune_pop":
    case "daft_vocoder":
    case "choir_harmony":
      return <IconMusic size={size} />;
    case "trash_mic":
    case "old_phone":
    case "vintage_1940":
      return <IconVolume size={size} />;
    case "cartoon_high":
    case "drunk_wobble":
    case "duck_nasal":
      return <IconSmile size={size} />;
    case "anime_bright":
    case "kawaii_chibi":
    case "celestial":
    case "fairy_elf":
      return <IconSparkles size={size} />;
    case "chipmunk":
    case "glitch_corrupt":
    case "bad_internet":
    case "hologram_glitch":
      return <IconZap size={size} />;
    case "giant_deep":
    case "underwater":
    case "elder_sage":
    case "baritone_cinema":
    case "fan_voice":
      return <IconWaves size={size} />;
    case "demon":
    case "abyss_monster":
    case "final_boss":
      return <IconFlame size={size} />;
    case "ghost_ethereal":
    case "dark_whisper":
    case "cave_reverb":
    case "cursed_doll":
      return <IconGhost size={size} />;
    case "robot_vocoder":
    case "alien_cosmic":
    case "futuristic_ai":
      return <IconBot size={size} />;
    case "radio_megaphone":
    case "stadium_pa":
    case "space_suit":
    case "police_radio":
    case "metro_pa":
      return <IconRadio size={size} />;
    case "retro_8bit":
      return <IconCpu size={size} />;
    default:
      return <IconFlask size={size} />;
  }
}
