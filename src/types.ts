export type DarkModePolicy =
  | "system"
  | "native-light"
  | "native-dark"
  | "force-light"
  | "force-dark";

export type PermissionState = "allow" | "ask" | "deny";

export interface OriginPermissions {
  microphone?: PermissionState | null;
  camera?: PermissionState | null;
  clipboardRead?: PermissionState | null;
  notifications?: PermissionState | null;
}

export interface ServicePermissions {
  microphone: PermissionState;
  camera: PermissionState;
  clipboardRead: PermissionState;
  notifications: PermissionState;
  originGrants: Record<string, OriginPermissions>;
}

export interface WorkspacePreset {
  id: string;
  name: string;
  group?: string | null;
  activeServiceId?: string | null;
  splitServiceId?: string | null;
  globalMute: boolean;
}

export interface ServiceInstance {
  id: string;
  catalogId: string;
  name: string;
  url: string;
  iconColor: string;
  iconLabel: string;
  emojiTag?: string | null;
  zoomFactor: number;
  darkMode: DarkModePolicy;
  muted: boolean;
  audioMuted: boolean;
  soundMuted?: boolean;
  desktopNotifications: boolean;
  hideBadge: boolean;
  muteDuringQuietHours: boolean;
  autoSleepMinutes?: number | null;
  autoSleepSeconds?: number | null;
  sleepOnMinimize: boolean;
  startAsleep: boolean;
  keepActiveForNotifications: boolean;
  permissions: ServicePermissions;
  isolatedProfile: boolean;
  group?: string | null;
  dividerAfter: boolean;
  customCss?: string | null;
  customUserAgent?: string | null;
  proxyServer?: string | null;
}

export type IconPack = "glass" | "oled-neon" | "vivid" | "mono" | "brand-hq";
export type UiMode = "dark" | "light";
export type TileShape = "squircle" | "rounded" | "circle" | "sharp";
export type GlassBlur = "off" | "subtle" | "full";
export type TrayIconStyle = "glass" | "dark-glass" | "mono-white" | "neon-cyan" | "minimal-dot";
export type LayoutMode =
  | "vertical-left"
  | "vertical-right"
  | "horizontal-top"
  | "horizontal-bottom"
  | "floating-island";

export type UiFont = "theme-default" | "system" | "geometric" | "rounded" | "mono" | "editorial";

export interface LinkRule {
  pattern: string;
  action: "default-browser" | "in-app" | "custom-app";
  appPath?: string | null;
}

export interface ServiceRamInfo {
  serviceId: string;
  ramMb: number;
  sharedRenderer: boolean;
}

export interface RamStats {
  rootPrivateMb: number;
  totalPrivateMb: number;
  totalWorkingSetMb: number;
  engineSharedMb: number;
  systemRamGb: number;
  systemRamPct: number;
  processCount: number;
  level: "ok" | "warn" | "high";
  serviceRam: ServiceRamInfo[];
}

export interface StorageStats {
  totalMb: number;
  cacheMb: number;
}
export type ThemeId =
  | "liquid-glass"
  | "swiss-minimal"
  | "neo-brutalist"
  | "soft-clay"
  | "cyber-oled"
  | "apple-light"
  | "oled"
  | "ocean"
  | "forest"
  | "lavender"
  | "sakura"
  | "paper";

export interface AppSettings {
  customTitlebar: boolean;
  sidebarWidth: number;
  iconSize: number;
  miniMode: boolean;
  expandedSidebar: boolean;
  simpleSettings: boolean;
  showAddressBar: boolean;
  islandOffsetPct: number;
  layoutMode: LayoutMode;
  theme: ThemeId;
  uiFont: UiFont;
  uiMode: UiMode;
  showSplash: boolean;
  splashShownOnce: boolean;
  quickStartDismissed: boolean;
  customAccent?: string | null;
  iconPack: IconPack;
  tileShape: TileShape;
  iconGap: number;
  glassBlur: GlassBlur;
  showActiveGlow: boolean;
  showHorizontalLabels: boolean;
  showTitlebarPill: boolean;
  trayIconStyle: TrayIconStyle;
  defaultDarkMode: DarkModePolicy;
  adblockEnabled: boolean;
  minimizeToTray: boolean;
  alwaysOnTop: boolean;
  flashTaskbarOnUnread: boolean;
  allowMediaCalls: boolean;
  confirmOnQuit: boolean;
  launchOnStartup: boolean;
  startMinimized: boolean;
  globalMute: boolean;
  pauseUntilEpoch?: number | null;
  quietHoursEnabled: boolean;
  quietHoursStart: string;
  quietHoursEnd: string;
  openExternalInBrowser: boolean;
  spellcheckEnabled: boolean;
  downloadDir?: string | null;
  linkRules: LinkRule[];
  ecoMode: boolean;
  lazyStartup: boolean;
  notificationSound: string;
  preferredMicId?: string | null;
  preferredCamId?: string | null;
  preferredSpeakerId?: string | null;
  sleepMode: "deep" | "fast";
  defaultAutoSleepSeconds?: number | null;
  globalHotkeyEnabled: boolean;
  activeWorkspace?: string | null;
  autoSleepHiddenWorkspace: boolean;
  splitServiceId?: string | null;
  splitRatio: number;
  adblockCustomRules: string[];
  showShortcutHints: boolean;
  confirmBeforeRemove: boolean;
  workspacePresets: WorkspacePreset[];
  memorySaverPreset: "balanced" | "lazy-on-demand" | "adaptive";
  adaptiveMemorySaver: boolean;
}

export type RailItem =
  | { kind: "service"; id: string }
  | { kind: "separator"; id: string }
  | { kind: "folder"; id: string; name: string; collapsed: boolean; serviceIds: string[] };

export interface AppStateSnapshot {
  services: ServiceInstance[];
  activeServiceId: string | null;
  railItems: RailItem[];
  settings: AppSettings;
  dataDir: string;
  version: string;
  blockedRequests: number;
  adblockRuleCount: number;
  unreadCounts: Record<string, number>;
  sleepingIds: string[];
  poppedOutIds: string[];
  inQuietHours: boolean;
  isPortableInstall?: boolean;
}

export type CatalogCategory =
  | "Personal"
  | "Work & Business"
  | "AI Assistants"
  | "Selling / Business";

export interface CatalogService {
  id: string;
  name: string;
  url: string;
  category: CatalogCategory;
  color: string;
  short: string;
  subtitle?: string;
  featured?: boolean;
}
