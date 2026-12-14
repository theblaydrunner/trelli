export interface ServiceInstance {
  id: string;
  catalogId: string;
  name: string;
  url: string;
  iconColor: string;
  iconLabel: string;
  emojiTag?: string | null;
  zoomFactor: number;
}

export type IconPack = "glass" | "oled-neon" | "vivid" | "mono";
export type LayoutMode =
  | "vertical-left"
  | "vertical-right"
  | "horizontal-top"
  | "horizontal-bottom";
export type ThemeId =
  | "liquid-glass"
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
  layoutMode: LayoutMode;
  theme: ThemeId;
  customAccent?: string | null;
  iconPack: IconPack;
  openExternalInBrowser: boolean;
  showShortcutHints: boolean;
  confirmBeforeRemove: boolean;
}

export interface AppStateSnapshot {
  services: ServiceInstance[];
  activeServiceId: string | null;
  settings: AppSettings;
  dataDir: string;
  version: string;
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
