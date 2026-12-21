import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  CATALOG_CATEGORIES,
  COLOR_SWATCHES,
  EMOJI_TAGS,
  SERVICE_CATALOG,
  renderBrandHqGlyph,
  renderServiceGlyph,
} from "./services";
import { initIslandOverlayMode } from "./island";
import { createMediaController } from "./media";
import { compareSemver, escapeHtml, isTrustedReleaseUrl, safeCssHexColor } from "./sanitize";
import { playNotificationSound } from "./sounds";
import type {
  AppSettings,
  AppStateSnapshot,
  CatalogService,
  DarkModePolicy,
  GlassBlur,
  IconPack,
  LayoutMode,
  LinkRule,
  PermissionState,
  RailItem,
  RamStats,
  ServiceInstance,
  ServicePermissions,
  StorageStats,
  ThemeId,
  TileShape,
  TrayIconStyle,
  UiFont,
  UiMode,
} from "./types";

let state: AppStateSnapshot = {
  services: [],
  activeServiceId: null,
  railItems: [],
  settings: {
    customTitlebar: true,
    sidebarWidth: 64,
    iconSize: 42,
    miniMode: false,
    expandedSidebar: false,
    simpleSettings: false,
    showAddressBar: false,
    islandOffsetPct: 50,
    layoutMode: "vertical-left",
    theme: "liquid-glass",
    uiFont: "theme-default",
    uiMode: "dark",
    showSplash: true,
    splashShownOnce: false,
    quickStartDismissed: false,
    customAccent: null,
    iconPack: "glass",
    tileShape: "squircle",
    iconGap: 9,
    glassBlur: "full",
    showActiveGlow: true,
    showHorizontalLabels: false,
    showTitlebarPill: true,
    trayIconStyle: "glass",
    defaultDarkMode: "native-dark",
    adblockEnabled: true,
    minimizeToTray: true,
    alwaysOnTop: false,
    flashTaskbarOnUnread: true,
    allowMediaCalls: true,
    confirmOnQuit: false,
    launchOnStartup: false,
    startMinimized: false,
    globalMute: false,
    pauseUntilEpoch: null,
    quietHoursEnabled: false,
    quietHoursStart: "19:00",
    quietHoursEnd: "08:00",
    openExternalInBrowser: true,
    spellcheckEnabled: true,
    downloadDir: null,
    linkRules: [],
    ecoMode: false,
    lazyStartup: false,
    notificationSound: "none",
    preferredMicId: null,
    preferredCamId: null,
    preferredSpeakerId: null,
    sleepMode: "deep",
    defaultAutoSleepSeconds: null,
    globalHotkeyEnabled: true,
    activeWorkspace: null,
    autoSleepHiddenWorkspace: false,
    splitServiceId: null,
    splitRatio: 0.5,
    adblockCustomRules: [],
    showShortcutHints: true,
    confirmBeforeRemove: true,
    workspacePresets: [],
    memorySaverPreset: "balanced",
    adaptiveMemorySaver: false,
  },
  dataDir: "",
  version: "1.4.0",
  blockedRequests: 0,
  adblockRuleCount: 0,
  unreadCounts: {},
  sleepingIds: [],
  poppedOutIds: [],
  inQuietHours: false,
};

let editingServiceId: string | null = null;
let editingColor = COLOR_SWATCHES[0];
let editingEmoji: string | null = null;
let editingZoom = 1.0;
let editingDarkMode: DarkModePolicy = "native-dark";

const appWindow = getCurrentWindow();

const shellEl = document.getElementById("shell")!;
const titlebarActivePill = document.getElementById("titlebar-active-pill")!;
const titlebarActiveDot = document.getElementById("titlebar-active-dot")!;
const titlebarActiveName = document.getElementById("titlebar-active-name")!;
const serviceListEl = document.getElementById("service-list")!;
const emptyStateEl = document.getElementById("empty-state")!;
const quickPicksEl = document.getElementById("quick-picks")!;

const modalAddEl = document.getElementById("modal-add")!;
const catalogSectionsEl = document.getElementById("catalog-sections")!;
const searchInputEl = document.getElementById("service-search") as HTMLInputElement;
const customFormEl = document.getElementById("custom-service-form") as HTMLFormElement;
const customNameEl = document.getElementById("custom-name") as HTMLInputElement;
const customUrlEl = document.getElementById("custom-url") as HTMLInputElement;

const modalServiceEl = document.getElementById("modal-service")!;
const svcPreviewTileEl = document.getElementById("svc-preview-tile")!;
const svcModalTitleEl = document.getElementById("svc-modal-title")!;
const svcModalStatusEl = document.getElementById("svc-modal-status")!;
const svcEditNameEl = document.getElementById("svc-edit-name") as HTMLInputElement;
const svcSelectedTagEl = document.getElementById("svc-selected-tag")!;
const emojiPickerEl = document.getElementById("emoji-picker")!;
const colorPickerEl = document.getElementById("color-picker")!;
const svcZoomLabelEl = document.getElementById("svc-zoom-label")!;
const svcDarkModeEl = document.getElementById("svc-dark-mode")!;
const svcEditDesktopNotifEl = document.getElementById("svc-edit-desktop-notif") as HTMLInputElement;
const svcEditHideBadgeEl = document.getElementById("svc-edit-hide-badge") as HTMLInputElement;
const svcEditMutedEl = document.getElementById("svc-edit-muted") as HTMLInputElement;
const perAppNotifListEl = document.getElementById("per-app-notif-list")!;
const perAppAudioListEl = document.getElementById("per-app-audio-list")!;
const svcEditQuietEl = document.getElementById("svc-edit-quiet") as HTMLInputElement;
const svcEditSleepEl = document.getElementById("svc-edit-sleep") as HTMLSelectElement;
const svcEditSleepCustomEl = document.getElementById("svc-edit-sleep-custom") as HTMLInputElement;
const svcEditSleepMinEl = document.getElementById("svc-edit-sleep-min") as HTMLInputElement;
const svcEditStartAsleepEl = document.getElementById("svc-edit-start-asleep") as HTMLInputElement;
const svcEditKeepActiveEl = document.getElementById("svc-edit-keep-active") as HTMLInputElement;
const svcPermMicEl = document.getElementById("svc-perm-mic") as HTMLSelectElement;
const svcPermCamEl = document.getElementById("svc-perm-cam") as HTMLSelectElement;
const svcPermClipEl = document.getElementById("svc-perm-clip") as HTMLSelectElement;
const svcPermNotifEl = document.getElementById("svc-perm-notif") as HTMLSelectElement;
const svcOriginGrantsListEl = document.getElementById("svc-origin-grants-list")!;
const setMemPresetEl = document.getElementById("set-mem-preset")!;
const setAdaptiveMemEl = document.getElementById("set-adaptive-mem") as HTMLInputElement;
const setDefaultSleepEl = document.getElementById("set-default-sleep") as HTMLSelectElement;
const svcEditGroupEl = document.getElementById("svc-edit-group") as HTMLInputElement;
const svcEditDividerEl = document.getElementById("svc-edit-divider") as HTMLInputElement;
const svcEditCssEl = document.getElementById("svc-edit-css") as HTMLTextAreaElement;
const svcEditUaPresetEl = document.getElementById("svc-edit-ua-preset") as HTMLSelectElement;
const svcEditUaEl = document.getElementById("svc-edit-ua") as HTMLInputElement;
const svcEditProxyEl = document.getElementById("svc-edit-proxy") as HTMLInputElement;
const splitResizerEl = document.getElementById("split-resizer")!;
const ramEngineValEl = document.getElementById("ram-engine-val")!;
const setAdblockRulesEl = document.getElementById("set-adblock-rules") as HTMLTextAreaElement;
const btnInstallUpdateEl = document.getElementById("btn-install-update") as HTMLButtonElement;

const UA_PRESETS: Record<string, string> = {
  chrome:
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
  edge:
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Edg/131.0.0.0",
  firefox:
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:133.0) Gecko/20100101 Firefox/133.0",
  safari:
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 14_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Safari/605.1.15",
};
const workspaceSwitcherEl = document.getElementById("workspace-switcher")!;
const titlebarSplitPill = document.getElementById("titlebar-split-pill")!;
const titlebarSplitName = document.getElementById("titlebar-split-name")!;
const setSleepModeEl = document.getElementById("set-sleep-mode")!;
const setGlobalHotkeyEl = document.getElementById("set-global-hotkey") as HTMLInputElement;
const setAutoSleepWsEl = document.getElementById("set-auto-sleep-ws") as HTMLInputElement;
const storageCacheSummaryEl = document.getElementById("storage-cache-summary")!;
const btnDndEl = document.getElementById("btn-dnd")!;
const btnUiModeEl = document.getElementById("btn-ui-mode")!;
const splashScreenEl = document.getElementById("splash-screen")!;
const modalQuickStartEl = document.getElementById("modal-quickstart")!;
const qsNeverAgainEl = document.getElementById("qs-never-again") as HTMLInputElement;
const setUiModeEl = document.getElementById("set-ui-mode")!;
const setShowSplashEl = document.getElementById("set-show-splash") as HTMLInputElement;
const sidebarResizerEl = document.getElementById("sidebar-resizer")!;
const modalQuickEl = document.getElementById("modal-quick")!;
const modalQuitEl = document.getElementById("modal-quit")!;
const modalRamEl = document.getElementById("modal-ram")!;
const btnRamStatsEl = document.getElementById("btn-ram-stats")!;
const ramPillTextEl = document.getElementById("ram-pill-text")!;
const ramTotalValEl = document.getElementById("ram-total-val")!;
const ramShellValEl = document.getElementById("ram-shell-val")!;
const ramServiceListEl = document.getElementById("ram-service-list")!;
const addressBarEl = document.getElementById("address-bar")!;
const addrUrlEl = document.getElementById("addr-url") as HTMLInputElement;
const setSettingsModeEl = document.getElementById("set-settings-mode")!;
const setExpandedSidebarEl = document.getElementById("set-expanded-sidebar") as HTMLInputElement;
const setAddressBarEl = document.getElementById("set-address-bar") as HTMLInputElement;
const setSpellcheckEl = document.getElementById("set-spellcheck") as HTMLInputElement;
const setDownloadDirEl = document.getElementById("set-download-dir") as HTMLInputElement;
const setEcoModeEl = document.getElementById("set-eco-mode") as HTMLInputElement;
const setLazyStartupEl = document.getElementById("set-lazy-startup") as HTMLInputElement;
const setNotifSoundEl = document.getElementById("set-notif-sound") as HTMLSelectElement;
const setSpeakerDeviceEl = document.getElementById("set-speaker-device") as HTMLSelectElement;
const setMicDeviceEl = document.getElementById("set-mic-device") as HTMLSelectElement;
const setCamDeviceEl = document.getElementById("set-cam-device") as HTMLSelectElement;
const micMeterWrapEl = document.getElementById("mic-meter-wrap")!;
const micMeterFillEl = document.getElementById("mic-meter-fill")!;
const btnTestMicEl = document.getElementById("btn-test-mic")!;
const btnTestCamEl = document.getElementById("btn-test-cam")!;
const camPreviewVideoEl = document.getElementById("cam-preview-video") as HTMLVideoElement;
const setUiFontEl = document.getElementById("set-ui-font") as HTMLSelectElement;
const rulePatternEl = document.getElementById("rule-pattern") as HTMLInputElement;
const ruleActionEl = document.getElementById("rule-action") as HTMLSelectElement;
const ruleAppEl = document.getElementById("rule-app") as HTMLInputElement;
const linkRulesListEl = document.getElementById("link-rules-list")!;
const quickInputEl = document.getElementById("quick-input") as HTMLInputElement;
const quickResultsEl = document.getElementById("quick-results")!;

const modalSettingsEl = document.getElementById("modal-settings")!;
const setLaunchStartupEl = document.getElementById("set-launch-startup") as HTMLInputElement;
const setStartMinimizedEl = document.getElementById("set-start-minimized") as HTMLInputElement;
const setAllowMediaEl = document.getElementById("set-allow-media") as HTMLInputElement;
const setAlwaysOnTopEl = document.getElementById("set-always-on-top") as HTMLInputElement;
const setFlashTaskbarEl = document.getElementById("set-flash-taskbar") as HTMLInputElement;
const setConfirmQuitEl = document.getElementById("set-confirm-quit") as HTMLInputElement;
const setMinimizeTrayEl = document.getElementById("set-minimize-tray") as HTMLInputElement;
const setGlobalMuteEl = document.getElementById("set-global-mute") as HTMLInputElement;
const btnTestBadgeEl = document.getElementById("btn-test-badge")!;
const btnPause1hEl = document.getElementById("btn-pause-1h")!;
const pauseStatusPillEl = document.getElementById("pause-status-pill")!;
const setQuietEnabledEl = document.getElementById("set-quiet-enabled") as HTMLInputElement;
const setQuietStartEl = document.getElementById("set-quiet-start") as HTMLInputElement;
const setQuietEndEl = document.getElementById("set-quiet-end") as HTMLInputElement;
const setAdblockEl = document.getElementById("set-adblock") as HTMLInputElement;
const adblockCounterEl = document.getElementById("adblock-counter")!;
const setCustomTitlebarEl = document.getElementById("set-custom-titlebar") as HTMLInputElement;
const setMiniModeEl = document.getElementById("set-mini-mode") as HTMLInputElement;
const setTileShapeEl = document.getElementById("set-tile-shape")!;
const setTrayStyleEl = document.getElementById("set-tray-style")!;
const setGlassBlurEl = document.getElementById("set-glass-blur")!;
const setActiveGlowEl = document.getElementById("set-active-glow") as HTMLInputElement;
const setTitlebarPillEl = document.getElementById("set-titlebar-pill") as HTMLInputElement;
const setIconGapEl = document.getElementById("set-icon-gap") as HTMLInputElement;
const iconGapValEl = document.getElementById("icon-gap-val")!;
const importBackupFileEl = document.getElementById("import-backup-file") as HTMLInputElement;
const updateStatusEl = document.getElementById("update-status")!;
const btnOpenReleasesEl = document.getElementById("btn-open-releases")!;
const setOpenExternalEl = document.getElementById("set-open-external") as HTMLInputElement;
const setShortcutHintsEl = document.getElementById("set-shortcut-hints") as HTMLInputElement;
const setConfirmRemoveEl = document.getElementById("set-confirm-remove") as HTMLInputElement;
const setSidebarWidthEl = document.getElementById("set-sidebar-width") as HTMLInputElement;
const sidebarWidthValEl = document.getElementById("sidebar-width-val")!;
const setIconSizeEl = document.getElementById("set-icon-size") as HTMLInputElement;
const iconSizeValEl = document.getElementById("icon-size-val")!;
const setDefaultDarkModeEl = document.getElementById("set-default-dark-mode")!;
const setLayoutModeEl = document.getElementById("set-layout-mode")!;
const setThemeEl = document.getElementById("set-theme")!;
const setCustomAccentEl = document.getElementById("set-custom-accent")!;
const setIconPackEl = document.getElementById("set-icon-pack")!;
const settingsServiceListEl = document.getElementById("settings-service-list")!;
const storagePathEl = document.getElementById("storage-path")!;
const aboutVersionEl = document.getElementById("about-version")!;

const contextMenuEl = document.getElementById("context-menu")!;
const modalDialogEl = document.getElementById("modal-dialog")!;
const dialogTitleEl = document.getElementById("dialog-modal-title")!;
const dialogMsgEl = document.getElementById("dialog-modal-msg")!;
const dialogInputEl = document.getElementById("dialog-modal-input") as HTMLInputElement;
const dialogBtnOkEl = document.getElementById("dialog-btn-ok") as HTMLButtonElement;
const dialogBtnCancelEl = document.getElementById("dialog-btn-cancel") as HTMLButtonElement;
const dialogBtnXEl = document.getElementById("dialog-btn-x") as HTMLButtonElement;

let activeDialogResolve: ((val: string | boolean | null) => void) | null = null;

function openGlassDialog(opts: {
  title: string;
  message: string;
  mode: "prompt" | "confirm" | "alert";
  defaultValue?: string;
  placeholder?: string;
  okLabel?: string;
  danger?: boolean;
}): Promise<string | boolean | null> {
  if (activeDialogResolve) {
    activeDialogResolve(null);
    activeDialogResolve = null;
  }
  const restoreSettingsAfter = !modalSettingsEl.classList.contains("hidden");
  return new Promise((resolve) => {
    activeDialogResolve = resolve;
    dialogTitleEl.textContent = opts.title;
    dialogMsgEl.textContent = opts.message;
    dialogBtnOkEl.textContent = opts.okLabel ?? (opts.mode === "confirm" ? "Confirm" : "OK");
    dialogBtnOkEl.className = opts.danger ? "danger-btn" : "primary-btn";
    dialogBtnCancelEl.classList.toggle("hidden", opts.mode === "alert");

    if (opts.mode === "prompt") {
      dialogInputEl.classList.remove("hidden");
      dialogInputEl.value = opts.defaultValue ?? "";
      dialogInputEl.placeholder = opts.placeholder ?? "";
    } else {
      dialogInputEl.classList.add("hidden");
      dialogInputEl.value = "";
    }

    const finish = async (result: string | boolean | null) => {
      modalDialogEl.classList.add("hidden");
      dialogBtnOkEl.onclick = null;
      dialogBtnCancelEl.onclick = null;
      dialogBtnXEl.onclick = null;
      dialogInputEl.onkeydown = null;
      modalDialogEl.onclick = null;
      activeDialogResolve = null;
      if (!restoreSettingsAfter && !anyOverlayOpen()) {
        await setOverlayOpen(false);
      }
      resolve(result);
    };

    dialogBtnOkEl.onclick = () => {
      void finish(opts.mode === "prompt" ? dialogInputEl.value : true);
    };
    dialogBtnCancelEl.onclick = () => {
      void finish(opts.mode === "prompt" ? null : false);
    };
    dialogBtnXEl.onclick = () => {
      void finish(opts.mode === "prompt" ? null : false);
    };
    modalDialogEl.onclick = (e) => {
      if (e.target === modalDialogEl) {
        void finish(opts.mode === "prompt" ? null : false);
      }
    };
    dialogInputEl.onkeydown = (e) => {
      if (e.key === "Enter") {
        e.preventDefault();
        void finish(dialogInputEl.value);
      } else if (e.key === "Escape") {
        e.preventDefault();
        void finish(null);
      }
    };

    modalDialogEl.classList.remove("hidden");
    void setOverlayOpen(true).then(() => {
      if (opts.mode === "prompt") {
        dialogInputEl.focus();
        dialogInputEl.select();
      } else {
        dialogBtnOkEl.focus();
      }
    });
  });
}

async function uiPrompt(
  title: string,
  message: string,
  defaultValue = "",
  placeholder = ""
): Promise<string | null> {
  const res = await openGlassDialog({ title, message, mode: "prompt", defaultValue, placeholder, okLabel: "Save" });
  return typeof res === "string" ? res : null;
}

async function uiConfirm(title: string, message: string, okLabel = "Confirm", danger = true): Promise<boolean> {
  const res = await openGlassDialog({ title, message, mode: "confirm", okLabel, danger });
  return res === true;
}

async function uiAlert(title: string, message: string): Promise<void> {
  await openGlassDialog({ title, message, mode: "alert", okLabel: "OK" });
}

async function setOverlayOpen(open: boolean) {
  await invoke("set_overlay_open", { open });
}

function glyphFor(catalogId: string, short: string, color: string): string {
  if (state.settings.iconPack === "brand-hq") {
    return renderBrandHqGlyph(catalogId, short, color);
  }
  return renderServiceGlyph(catalogId, short);
}

function anyOverlayOpen(): boolean {
  return (
    !modalAddEl.classList.contains("hidden") ||
    !modalServiceEl.classList.contains("hidden") ||
    !modalSettingsEl.classList.contains("hidden") ||
    !modalQuickEl.classList.contains("hidden") ||
    !modalQuitEl.classList.contains("hidden") ||
    !modalRamEl.classList.contains("hidden") ||
    !modalQuickStartEl.classList.contains("hidden") ||
    !modalDialogEl.classList.contains("hidden") ||
    !contextMenuEl.classList.contains("hidden")
  );
}

async function closeAllOverlays() {
  stopMediaTests();
  modalAddEl.classList.add("hidden");
  modalServiceEl.classList.add("hidden");
  modalSettingsEl.classList.add("hidden");
  modalQuickEl.classList.add("hidden");
  modalQuitEl.classList.add("hidden");
  modalRamEl.classList.add("hidden");
  modalQuickStartEl.classList.add("hidden");
  if (activeDialogResolve) {
    activeDialogResolve(null);
    activeDialogResolve = null;
  }
  modalDialogEl.classList.add("hidden");
  contextMenuEl.classList.add("hidden");
  editingServiceId = null;
  await setOverlayOpen(false);
}

function applyChromeSettings() {
  shellEl.classList.toggle("native-titlebar", !state.settings.customTitlebar);
  document.documentElement.dataset.iconPack = state.settings.iconPack || "glass";
  document.documentElement.dataset.layout = state.settings.layoutMode || "vertical-left";
  document.documentElement.dataset.theme = state.settings.theme || "liquid-glass";
  document.documentElement.dataset.uiFont = state.settings.uiFont || "theme-default";
  document.documentElement.dataset.uiMode = state.settings.uiMode || "dark";
  const showNames = !state.settings.miniMode && Boolean(state.settings.expandedSidebar);
  document.documentElement.dataset.mini = state.settings.miniMode ? "true" : "false";
  document.documentElement.dataset.expandedSidebar = showNames ? "true" : "false";
  document.documentElement.dataset.simpleSettings = state.settings.simpleSettings ? "true" : "false";
  document.documentElement.dataset.tileShape = state.settings.tileShape || "squircle";
  document.documentElement.dataset.glassBlur = state.settings.glassBlur || "full";
  document.documentElement.dataset.activeGlow = state.settings.showActiveGlow === false ? "false" : "true";
  document.documentElement.dataset.horizLabels = showNames ? "true" : "false";
  document.documentElement.style.setProperty("--icon-gap", `${state.settings.iconGap || 9}px`);
  const islandPct = state.settings.islandOffsetPct ?? 50;
  document.documentElement.style.setProperty("--island-offset", `${Math.max(0, Math.min(72, islandPct * 0.72))}%`);
  const splitRatio = Math.max(0.2, Math.min(0.8, state.settings.splitRatio || 0.5));
  document.documentElement.style.setProperty("--split-ratio", `${(splitRatio * 100).toFixed(2)}%`);
  const hasSplit =
    Boolean(state.settings.splitServiceId) &&
    state.settings.splitServiceId !== state.activeServiceId &&
    state.services.some((s) => s.id === state.settings.splitServiceId);
  splitResizerEl.classList.toggle("hidden", !hasSplit);
  addressBarEl.classList.toggle("hidden", !state.settings.showAddressBar);
  if (!state.settings.miniMode) {
    document.documentElement.style.setProperty("--sidebar-width", `${state.settings.sidebarWidth}px`);
    document.documentElement.style.setProperty("--icon-size", `${state.settings.iconSize || 42}px`);
  } else {
    document.documentElement.style.removeProperty("--sidebar-width");
    document.documentElement.style.removeProperty("--icon-size");
  }

  if (state.settings.customAccent) {
    document.documentElement.style.setProperty("--accent", state.settings.customAccent);
    document.documentElement.style.setProperty("--accent-bright", state.settings.customAccent);
  } else {
    document.documentElement.style.removeProperty("--accent");
    document.documentElement.style.removeProperty("--accent-bright");
  }

  const active = state.services.find((s) => s.id === state.activeServiceId);
  addrUrlEl.value = active?.url ?? "";
  if (active && state.settings.showTitlebarPill !== false) {
    titlebarActivePill.classList.remove("hidden");
    titlebarActiveDot.style.background = active.iconColor;
    titlebarActiveDot.style.boxShadow = `0 0 8px ${active.iconColor}`;
    titlebarActiveName.textContent = active.emojiTag ? `${active.emojiTag} ${active.name}` : active.name;
  } else {
    titlebarActivePill.classList.add("hidden");
    titlebarActiveName.textContent = "";
  }

  const splitSvc = state.settings.splitServiceId
    ? state.services.find((s) => s.id === state.settings.splitServiceId && s.id !== state.activeServiceId)
    : undefined;
  if (splitSvc) {
    titlebarSplitPill.classList.remove("hidden");
    titlebarSplitName.textContent = splitSvc.name;
  } else {
    titlebarSplitPill.classList.add("hidden");
    titlebarSplitName.textContent = "";
  }
}

function renderWorkspaceSwitcher() {
  const groups = Array.from(
    new Set(state.services.map((s) => (s.group || "").trim()).filter(Boolean))
  );
  const presets = state.settings.workspacePresets || [];
  if (groups.length === 0 && presets.length === 0 && state.services.length < 2) {
    workspaceSwitcherEl.classList.add("hidden");
    workspaceSwitcherEl.innerHTML = "";
    return;
  }
  workspaceSwitcherEl.classList.remove("hidden");
  workspaceSwitcherEl.innerHTML = "";
  const activeWs = state.settings.activeWorkspace || null;

  const makeChip = (label: string, value: string | null) => {
    const chip = document.createElement("button");
    chip.type = "button";
    chip.className = "ws-chip" + (activeWs === value ? " active" : "");
    chip.textContent = label;
    chip.title = value ? `Workspace group: ${label}` : "Show all services";
    chip.addEventListener("click", async () => {
      state = await invoke<AppStateSnapshot>("set_workspace_profile", { group: value });
      renderSidebar();
    });
    return chip;
  };

  if (groups.length > 0 || presets.length > 0) {
    workspaceSwitcherEl.appendChild(makeChip("All", null));
    for (const g of groups) {
      workspaceSwitcherEl.appendChild(makeChip(g, g));
    }
  }

  for (const preset of presets) {
    const chip = document.createElement("button");
    chip.type = "button";
    chip.className = "ws-chip";
    chip.textContent = `★ ${preset.name}`;
    chip.title = `Apply preset "${preset.name}" (right-click to delete)`;
    chip.addEventListener("click", async () => {
      state = await invoke<AppStateSnapshot>("apply_workspace_preset", { id: preset.id });
      renderSidebar();
    });
    chip.addEventListener("contextmenu", async (e) => {
      e.preventDefault();
      if (await uiConfirm("Delete Workspace Preset", `Delete workspace preset "${preset.name}"?`, "Delete", true)) {
        state = await invoke<AppStateSnapshot>("delete_workspace_preset", { id: preset.id });
        renderSidebar();
      }
    });
    workspaceSwitcherEl.appendChild(chip);
  }

  const saveBtn = document.createElement("button");
  saveBtn.type = "button";
  saveBtn.className = "ws-chip";
  saveBtn.textContent = "+ Preset";
  saveBtn.title = "Save current group, active tab, split view & DND state as a named preset";
  saveBtn.addEventListener("click", async () => {
    const raw = await uiPrompt(
      "Save Workspace Preset",
      "Saves your current group filter, active tab, split view, and Do Not Disturb state:",
      "",
      "e.g. Deep Focus, Work, Social"
    );
    const name = raw?.trim();
    if (!name) return;
    try {
      state = await invoke<AppStateSnapshot>("save_workspace_preset", {
        preset: {
          id: "",
          name,
          group: state.settings.activeWorkspace ?? null,
          activeServiceId: state.activeServiceId ?? null,
          splitServiceId: state.settings.splitServiceId ?? null,
          globalMute: state.settings.globalMute,
        },
      });
      renderSidebar();
    } catch (err) {
      await uiAlert("Could not save preset", String(err));
    }
  });
  workspaceSwitcherEl.appendChild(saveBtn);
}

function isPausedNow(): boolean {
  const until = state.settings.pauseUntilEpoch;
  return typeof until === "number" && until > Math.floor(Date.now() / 1000);
}

let draggedRail: { kind: "service" | "separator" | "folder"; id: string } | null = null;
let suppressRailClickUntil = 0;

function startRailPointerDrag(
  e: MouseEvent,
  item: { kind: "service" | "separator" | "folder"; id: string },
  sourceEl: HTMLElement
) {
  if (e.button !== 0) return;
  const startX = e.clientX;
  const startY = e.clientY;
  let active = false;
  let ghost: HTMLElement | null = null;
  let indicator: HTMLDivElement | null = null;
  let currentDrop: {
    mode: "before" | "after" | "into-folder";
    kind: string;
    id: string;
  } | null = null;

  const isHorizontal =
    state.settings.layoutMode === "horizontal-top" ||
    state.settings.layoutMode === "horizontal-bottom";

  const clearHighlights = () => {
    serviceListEl.querySelectorAll(".drop-into-folder").forEach((el) => {
      el.classList.remove("drop-into-folder");
    });
    if (indicator) {
      indicator.style.display = "none";
    }
  };

  const onMove = (ev: MouseEvent) => {
    const dist = Math.hypot(ev.clientX - startX, ev.clientY - startY);
    if (!active && dist < 5) return;

    if (!active) {
      active = true;
      draggedRail = item;
      sourceEl.classList.add("dragging");
      document.body.style.cursor = "grabbing";

      // Clone the actual visual tile or separator line (no ugly text labels!)
      const clone = sourceEl.cloneNode(true) as HTMLElement;
      clone.classList.remove("dragging", "active");
      clone.classList.add("rail-drag-ghost");
      const rect = sourceEl.getBoundingClientRect();
      if (item.kind !== "separator") {
        clone.style.width = `${rect.width}px`;
        clone.style.height = `${rect.height}px`;
      }
      document.body.appendChild(clone);
      ghost = clone;

      indicator = document.createElement("div");
      indicator.className = `rail-drop-indicator ${isHorizontal ? "vert" : "horiz"}`;
      indicator.style.display = "none";
      document.body.appendChild(indicator);
    }

    if (ghost) {
      ghost.style.left = `${ev.clientX}px`;
      ghost.style.top = `${ev.clientY}px`;
    }

    clearHighlights();
    currentDrop = null;

    const listRect = serviceListEl.getBoundingClientRect();
    const withinRail =
      ev.clientX >= listRect.left - 24 &&
      ev.clientX <= listRect.right + 24 &&
      ev.clientY >= listRect.top - 24 &&
      ev.clientY <= listRect.bottom + 24;
    if (!withinRail) return;

    const targets = Array.from(
      serviceListEl.querySelectorAll<HTMLElement>("[data-rail-kind][data-rail-id]")
    ).filter(
      (el) => !(el.dataset.railKind === item.kind && el.dataset.railId === item.id)
    );
    if (targets.length === 0) return;

    // 1. Check if dragging a service directly onto the center of a folder
    if (item.kind === "service") {
      for (const t of targets) {
        if (t.dataset.railKind !== "folder") continue;
        const r = t.getBoundingClientRect();
        const padX = r.width * 0.15;
        const padY = r.height * 0.2;
        if (
          ev.clientX >= r.left + padX &&
          ev.clientX <= r.right - padX &&
          ev.clientY >= r.top + padY &&
          ev.clientY <= r.bottom - padY
        ) {
          t.classList.add("drop-into-folder");
          currentDrop = { mode: "into-folder", kind: "folder", id: t.dataset.railId! };
          return;
        }
      }
    }

    // 2. Find exact insertion slot (works smoothly across gaps AND top/bottom halves of every icon!)
    let chosenEl = targets[targets.length - 1];
    let chosenMode: "before" | "after" = "after";

    for (const t of targets) {
      const r = t.getBoundingClientRect();
      const mid = isHorizontal ? r.left + r.width / 2 : r.top + r.height / 2;
      const cursor = isHorizontal ? ev.clientX : ev.clientY;
      if (cursor < mid) {
        chosenEl = t;
        chosenMode = "before";
        break;
      }
    }

    currentDrop = {
      mode: chosenMode,
      kind: chosenEl.dataset.railKind!,
      id: chosenEl.dataset.railId!,
    };

    if (indicator) {
      const r = chosenEl.getBoundingClientRect();
      indicator.style.display = "block";
      if (isHorizontal) {
        const x = chosenMode === "before" ? r.left - 5 : r.right + 3;
        indicator.style.left = `${x}px`;
        indicator.style.top = `${r.top + 2}px`;
        indicator.style.width = "3px";
        indicator.style.height = `${Math.max(24, r.height - 4)}px`;
      } else {
        const y = chosenMode === "before" ? r.top - 5 : r.bottom + 3;
        const lineW = Math.min(listRect.width - 14, Math.max(36, r.width + 8));
        indicator.style.left = `${listRect.left + (listRect.width - lineW) / 2}px`;
        indicator.style.top = `${y}px`;
        indicator.style.width = `${lineW}px`;
        indicator.style.height = "3px";
      }
    }
  };

  const onUp = async () => {
    window.removeEventListener("mousemove", onMove);
    window.removeEventListener("mouseup", onUp);
    document.body.style.cursor = "";
    clearHighlights();
    if (ghost) {
      ghost.remove();
      ghost = null;
    }
    if (indicator) {
      indicator.remove();
      indicator = null;
    }
    sourceEl.classList.remove("dragging");

    if (!active) return;
    suppressRailClickUntil = Date.now() + 250;
    const drop = currentDrop;
    const dragged = draggedRail;
    draggedRail = null;

    if (!dragged || !drop) return;
    if (drop.mode === "into-folder" && dragged.kind === "service") {
      await moveServiceIntoFolder(dragged.id, drop.id);
    } else {
      await moveRailItemRelative(dragged, drop.kind, drop.id, drop.mode === "after");
    }
  };

  window.addEventListener("mousemove", onMove);
  window.addEventListener("mouseup", onUp);
}

async function saveRailItems(next: RailItem[]) {
  state = await invoke<AppStateSnapshot>("update_rail_items", { railItems: next });
  renderSidebar();
}

function getEffectiveRailItems(): RailItem[] {
  if (state.railItems && state.railItems.length > 0) {
    return state.railItems.map((it) =>
      it.kind === "folder" ? { ...it, serviceIds: [...it.serviceIds] } : { ...it }
    );
  }
  return state.services.map((s) => ({ kind: "service" as const, id: s.id }));
}

function extractDraggedItem(items: RailItem[], drag: { kind: string; id: string }): RailItem | null {
  for (let i = 0; i < items.length; i++) {
    const it = items[i];
    if (it.kind === drag.kind && it.id === drag.id) {
      items.splice(i, 1);
      return it;
    }
    if (it.kind === "folder" && drag.kind === "service") {
      const idx = it.serviceIds.indexOf(drag.id);
      if (idx !== -1) {
        it.serviceIds.splice(idx, 1);
        return { kind: "service", id: drag.id };
      }
    }
  }
  return null;
}

async function moveRailItemRelative(
  drag: { kind: "service" | "separator" | "folder"; id: string },
  targetKind: string,
  targetId: string,
  insertAfter: boolean
) {
  if (drag.kind === targetKind && drag.id === targetId) return;
  const items = getEffectiveRailItems();
  const moved = extractDraggedItem(items, drag);
  if (!moved) return;

  // If dropping a service onto another service inside a folder, insert before/after inside that folder
  if (moved.kind === "service" && targetKind === "service") {
    for (const it of items) {
      if (it.kind === "folder") {
        const fIdx = it.serviceIds.indexOf(targetId);
        if (fIdx !== -1) {
          it.serviceIds.splice(insertAfter ? fIdx + 1 : fIdx, 0, moved.id);
          await saveRailItems(items);
          return;
        }
      }
    }
  }

  const destIdx = items.findIndex((it) => it.kind === targetKind && it.id === targetId);
  if (destIdx === -1) {
    items.push(moved);
  } else {
    items.splice(insertAfter ? destIdx + 1 : destIdx, 0, moved);
  }
  await saveRailItems(items);
}

async function moveServiceIntoFolder(serviceId: string, folderId: string) {
  const items = getEffectiveRailItems();
  const moved = extractDraggedItem(items, { kind: "service", id: serviceId });
  if (!moved || moved.kind !== "service") return;
  const folder = items.find((it) => it.kind === "folder" && it.id === folderId);
  if (folder && folder.kind === "folder") {
    folder.serviceIds.push(moved.id);
    folder.collapsed = false;
  } else {
    items.push(moved);
  }
  await saveRailItems(items);
}

async function moveServiceOutOfFolder(serviceId: string) {
  const items = getEffectiveRailItems();
  const moved = extractDraggedItem(items, { kind: "service", id: serviceId });
  if (!moved) return;
  items.push(moved);
  await saveRailItems(items);
}

async function addRailSeparator() {
  const items = getEffectiveRailItems();
  items.push({ kind: "separator", id: `sep-${Date.now()}` });
  await saveRailItems(items);
}

async function addRailFolder() {
  const raw = await uiPrompt("New Sidebar Folder", "Choose a name for this folder:", "Work", "e.g. Work, AI, Social");
  const name = raw?.trim();
  if (!name) return;
  const items = getEffectiveRailItems();
  items.push({ kind: "folder", id: `fld-${Date.now()}`, name, collapsed: false, serviceIds: [] });
  await saveRailItems(items);
}

function buildServiceButton(svc: ServiceInstance, shortcutIdx: number, silenced: boolean): HTMLButtonElement {
  const isSleeping = state.sleepingIds.includes(svc.id);
  const btn = document.createElement("button");
  btn.className =
    "service-item" +
    (svc.id === state.activeServiceId ? " active" : "") +
    (isSleeping ? " sleeping" : "");
  const safeColor = safeCssHexColor(svc.iconColor);
  btn.style.setProperty("--svc-color", safeColor);
  btn.dataset.id = svc.id;
  btn.dataset.railKind = "service";
  btn.dataset.railId = svc.id;

  const hint = state.settings.showShortcutHints && shortcutIdx >= 0 && shortcutIdx < 9 ? ` (Ctrl+${shortcutIdx + 1})` : "";
  const statusTag = isSleeping ? " [Sleeping — click to wake]" : svc.muted ? " [Muted]" : "";
  btn.title = `${svc.name}${statusTag}${hint}`;

  const unread = svc.hideBadge ? 0 : state.unreadCounts[svc.id] || 0;
  const isMutedEffective =
    svc.muted || silenced || (state.inQuietHours && svc.muteDuringQuietHours);
  const unreadHtml =
    unread > 0
      ? `<span class="unread-badge${isMutedEffective ? " muted" : ""}">${unread > 99 ? "99+" : unread}</span>`
      : "";
  const isPoppedOut = (state.poppedOutIds || []).includes(svc.id);
  const sleepHtml = isSleeping ? `<span class="sleep-pill">🌙</span>` : "";
  const popoutHtml = isPoppedOut ? `<span class="popout-badge" title="Popped out in separate window">↗</span>` : "";
  const badgeHtml = svc.emojiTag ? `<span class="emoji-badge">${escapeHtml(svc.emojiTag)}</span>` : "";
  const splitHtml =
    state.settings.splitServiceId === svc.id && state.activeServiceId !== svc.id
      ? `<span class="split-badge-pill" title="Pinned in Split-View">◫</span>`
      : "";
  const labelHtml = `<span class="service-pill-label">${escapeHtml(svc.name)}</span>`;
  btn.innerHTML = `${glyphFor(svc.catalogId, svc.iconLabel, safeColor)}${labelHtml}${unreadHtml}${sleepHtml}${popoutHtml}${badgeHtml}${splitHtml}`;

  btn.addEventListener("click", () => {
    if (Date.now() < suppressRailClickUntil) return;
    if ((state.poppedOutIds || []).includes(svc.id)) {
      void invoke("popout_service", { id: svc.id });
      return;
    }
    void switchService(svc.id);
  });

  btn.addEventListener("mousedown", (e) => {
    startRailPointerDrag(e, { kind: "service", id: svc.id }, btn);
  });

  btn.addEventListener("auxclick", (e) => {
    if (e.button === 1) {
      e.preventDefault();
      if (isSleeping) {
        void switchService(svc.id);
      } else {
        void sleepService(svc.id);
      }
    }
  });

  btn.addEventListener("contextmenu", (e) => {
    e.preventDefault();
    e.stopPropagation();
    void openServiceContextMenu(svc, e.clientX, e.clientY);
  });

  return btn;
}

function renderSidebar() {
  applyChromeSettings();
  renderWorkspaceSwitcher();
  serviceListEl.innerHTML = "";

  const silenced = state.settings.globalMute || isPausedNow();
  btnDndEl.classList.toggle("dnd-active", silenced);
  btnDndEl.title = state.settings.globalMute
    ? "Do Not Disturb ON (click to unmute)"
    : isPausedNow()
      ? "Notifications paused for 1h (click to toggle DND)"
      : "Notifications active (click to toggle DND)";

  const activeWs = state.settings.activeWorkspace;
  const svcMap = new Map(state.services.map((s) => [s.id, s]));
  const matchesWs = (svc: ServiceInstance) =>
    !activeWs || (svc.group || "").toLowerCase() === activeWs.toLowerCase();

  const items = getEffectiveRailItems();
  let shortcutCounter = 0;

  for (const item of items) {
    if (item.kind === "service") {
      const svc = svcMap.get(item.id);
      if (!svc || !matchesWs(svc)) continue;
      serviceListEl.appendChild(buildServiceButton(svc, shortcutCounter++, silenced));
    } else if (item.kind === "separator") {
      if (activeWs) continue;
      const sep = document.createElement("div");
      sep.className = "rail-separator";
      sep.dataset.railKind = "separator";
      sep.dataset.railId = item.id;
      sep.title = "Separator — drag to reposition, right-click to remove";
      sep.addEventListener("mousedown", (e) => {
        startRailPointerDrag(e, { kind: "separator", id: item.id }, sep);
      });
      sep.addEventListener("contextmenu", (e) => {
        e.preventDefault();
        e.stopPropagation();
        void openSeparatorContextMenu(item.id, e.clientX, e.clientY);
      });
      serviceListEl.appendChild(sep);
    } else if (item.kind === "folder") {
      const folderSvcs = item.serviceIds
        .map((id) => svcMap.get(id))
        .filter((s): s is ServiceInstance => Boolean(s) && matchesWs(s!));
      if (activeWs && folderSvcs.length === 0) continue;

      const wrap = document.createElement("div");
      wrap.className = "rail-folder-wrap";

      const folderBtn = document.createElement("button");
      folderBtn.type = "button";
      folderBtn.className = "rail-folder-tile";
      folderBtn.dataset.railKind = "folder";
      folderBtn.dataset.railId = item.id;
      folderBtn.title = `${item.name} (${folderSvcs.length} ${folderSvcs.length === 1 ? "app" : "apps"}) — click to ${item.collapsed ? "expand" : "collapse"}, drag apps onto folder`;

      const rolledUnread = folderSvcs.reduce(
        (acc, s) => acc + (s.hideBadge ? 0 : state.unreadCounts[s.id] || 0),
        0
      );
      const unreadHtml =
        item.collapsed && rolledUnread > 0
          ? `<span class="unread-badge">${rolledUnread > 99 ? "99+" : rolledUnread}</span>`
          : "";
      const folderSvg = item.collapsed
        ? `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/></svg>`
        : `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M2 6a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2v1H2V6z"/><path d="M2 10h20l-2 9a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2l-2-9z"/></svg>`;
      const countHtml =
        folderSvcs.length > 0 && item.collapsed
          ? `<span class="rail-folder-count">${folderSvcs.length}</span>`
          : "";
      folderBtn.innerHTML = `${folderSvg}<span class="service-pill-label">${escapeHtml(item.name)}</span>${unreadHtml}${countHtml}`;

      folderBtn.addEventListener("click", async () => {
        if (Date.now() < suppressRailClickUntil) return;
        const next = getEffectiveRailItems();
        const target = next.find((x) => x.kind === "folder" && x.id === item.id);
        if (target && target.kind === "folder") {
          target.collapsed = !target.collapsed;
          await saveRailItems(next);
        }
      });

      folderBtn.addEventListener("mousedown", (e) => {
        startRailPointerDrag(e, { kind: "folder", id: item.id }, folderBtn);
      });

      folderBtn.addEventListener("contextmenu", (e) => {
        e.preventDefault();
        e.stopPropagation();
        void openFolderContextMenu(item, e.clientX, e.clientY);
      });

      wrap.appendChild(folderBtn);

      if (!item.collapsed && folderSvcs.length > 0) {
        const childBox = document.createElement("div");
        childBox.className = "rail-folder-children";
        for (const svc of folderSvcs) {
          childBox.appendChild(buildServiceButton(svc, shortcutCounter++, silenced));
        }
        wrap.appendChild(childBox);
      }

      serviceListEl.appendChild(wrap);
    }
  }

  emptyStateEl.classList.toggle("hidden", state.services.length > 0);
}

function renderQuickPicks() {
  quickPicksEl.innerHTML = "";
  SERVICE_CATALOG.filter((s) => s.featured).forEach((svc) => {
    const btn = document.createElement("button");
    btn.className = "quick-pick-btn";
    btn.innerHTML = `<span class="dot" style="background:${safeCssHexColor(svc.color)}"></span><span>+ ${escapeHtml(svc.name)}</span>`;
    btn.addEventListener("click", () => {
      void addCatalogService(svc);
    });
    quickPicksEl.appendChild(btn);
  });
}

function renderCatalog(filter = "") {
  const q = filter.trim().toLowerCase();
  catalogSectionsEl.innerHTML = "";

  for (const category of CATALOG_CATEGORIES) {
    const matches = SERVICE_CATALOG.filter(
      (s) =>
        s.category === category &&
        (!q ||
          s.name.toLowerCase().includes(q) ||
          category.toLowerCase().includes(q) ||
          (s.subtitle?.toLowerCase().includes(q) ?? false))
    );
    if (matches.length === 0) continue;

    const section = document.createElement("div");
    const heading = document.createElement("div");
    heading.className = "catalog-section-title";
    heading.textContent = category;
    section.appendChild(heading);

    const grid = document.createElement("div");
    grid.className = "catalog-grid";

    for (const svc of matches) {
      const count = state.services.filter((inst) => inst.catalogId === svc.id).length;
      const subText =
        count > 0 ? `Add another · you have ${count}` : svc.subtitle ?? "";

      const card = document.createElement("button");
      card.className = "catalog-card";
      card.innerHTML = `
        <div class="catalog-icon" style="--svc-color:${safeCssHexColor(svc.color)}">
          ${renderServiceGlyph(svc.id, svc.short)}
        </div>
        <div class="catalog-meta">
          <div class="catalog-name">${escapeHtml(svc.name)}</div>
          ${subText ? `<div class="catalog-sub ${count > 0 ? "added" : ""}">${escapeHtml(subText)}</div>` : ""}
        </div>
      `;
      card.addEventListener("click", () => {
        void addCatalogService(svc);
      });
      grid.appendChild(card);
    }

    section.appendChild(grid);
    catalogSectionsEl.appendChild(section);
  }
}

async function openAddModal() {
  await closeAllOverlays();
  modalAddEl.classList.remove("hidden");
  searchInputEl.value = "";
  renderCatalog("");
  await setOverlayOpen(true);
  searchInputEl.focus();
}

const recentPermOrigins = new Map<string, Array<{ origin: string; kind: string; decision: string }>>();
let editingOriginGrants: ServicePermissions["originGrants"] = {};

function renderOriginGrants(serviceId: string) {
  svcOriginGrantsListEl.innerHTML = "";
  const grantOrigins = Object.keys(editingOriginGrants);
  const recent = recentPermOrigins.get(serviceId) ?? [];
  const allOrigins = Array.from(new Set([...grantOrigins, ...recent.map((r) => r.origin)]));

  if (allOrigins.length === 0) {
    const p = document.createElement("p");
    p.className = "muted";
    p.style.fontSize = "11.5px";
    p.textContent = "No per-origin overrides or third-party requests recorded yet.";
    svcOriginGrantsListEl.appendChild(p);
    return;
  }

  for (const origin of allOrigins) {
    const grant = editingOriginGrants[origin];
    const lastReq = recent.find((r) => r.origin === origin);
    const row = document.createElement("div");
    row.className = "settings-svc-row";

    const info = document.createElement("div");
    info.style.minWidth = "0";
    const title = document.createElement("div");
    title.className = "catalog-name";
    title.style.fontSize = "12px";
    title.textContent = origin;
    const sub = document.createElement("div");
    sub.className = "settings-svc-url";
    const summary = grant
      ? Object.entries(grant)
          .filter(([, v]) => Boolean(v))
          .map(([k, v]) => `${k}: ${v}`)
          .join(" · ")
      : lastReq
        ? `Requested ${lastReq.kind} (${lastReq.decision})`
        : "Default policy";
    sub.textContent = summary || "Default policy";
    info.appendChild(title);
    info.appendChild(sub);

    const actions = document.createElement("div");
    actions.className = "svc-row-badges";
    if (grant) {
      const revokeBtn = document.createElement("button");
      revokeBtn.type = "button";
      revokeBtn.className = "danger-btn";
      revokeBtn.textContent = "Revoke";
      revokeBtn.addEventListener("click", () => {
        delete editingOriginGrants[origin];
        renderOriginGrants(serviceId);
      });
      actions.appendChild(revokeBtn);
    } else if (lastReq) {
      const allowBtn = document.createElement("button");
      allowBtn.type = "button";
      allowBtn.className = "ghost-btn";
      allowBtn.textContent = "Allow";
      allowBtn.addEventListener("click", () => {
        editingOriginGrants[origin] = {
          ...(editingOriginGrants[origin] || {}),
          [lastReq.kind]: "allow",
        };
        renderOriginGrants(serviceId);
      });
      const denyBtn = document.createElement("button");
      denyBtn.type = "button";
      denyBtn.className = "danger-btn";
      denyBtn.textContent = "Deny";
      denyBtn.addEventListener("click", () => {
        editingOriginGrants[origin] = {
          ...(editingOriginGrants[origin] || {}),
          [lastReq.kind]: "deny",
        };
        renderOriginGrants(serviceId);
      });
      actions.appendChild(allowBtn);
      actions.appendChild(denyBtn);
    }

    row.appendChild(info);
    row.appendChild(actions);
    svcOriginGrantsListEl.appendChild(row);
  }
}

function renderServiceEditorPreview(svc: ServiceInstance) {
  svcPreviewTileEl.style.setProperty("--svc-color", safeCssHexColor(editingColor));
  const badgeHtml = editingEmoji ? `<span class="emoji-badge">${escapeHtml(editingEmoji)}</span>` : "";
  svcPreviewTileEl.innerHTML = `${renderServiceGlyph(svc.catalogId, svc.iconLabel)}${badgeHtml}`;
  svcSelectedTagEl.textContent = editingEmoji ?? "—";
}

async function openServiceSettingsModal(serviceId: string) {
  const svc = state.services.find((s) => s.id === serviceId);
  if (!svc) return;

  await closeAllOverlays();
  editingServiceId = svc.id;
  editingColor = svc.iconColor;
  editingEmoji = svc.emojiTag ?? null;
  editingZoom = svc.zoomFactor || 1.0;
  editingDarkMode = svc.darkMode || "native-dark";
  svcZoomLabelEl.textContent = `${Math.round(editingZoom * 100)}%`;
  svcEditDesktopNotifEl.checked = svc.desktopNotifications !== false;
  svcEditHideBadgeEl.checked = Boolean(svc.hideBadge);
  svcEditMutedEl.checked = Boolean(svc.muted);
  svcEditQuietEl.checked = Boolean(svc.muteDuringQuietHours);
  const sleepSecs =
    svc.autoSleepSeconds && svc.autoSleepSeconds > 0
      ? svc.autoSleepSeconds
      : svc.autoSleepMinutes && svc.autoSleepMinutes > 0
        ? svc.autoSleepMinutes * 60
        : 0;
  const presetVals = ["0", "15", "20", "30", "60", "300", "900", "1800", "3600"];
  if (presetVals.includes(String(sleepSecs))) {
    svcEditSleepEl.value = String(sleepSecs);
    svcEditSleepCustomEl.classList.add("hidden");
    svcEditSleepCustomEl.value = "";
  } else {
    svcEditSleepEl.value = "custom";
    svcEditSleepCustomEl.classList.remove("hidden");
    svcEditSleepCustomEl.value = String(sleepSecs);
  }
  svcEditSleepMinEl.checked = Boolean(svc.sleepOnMinimize);
  svcEditStartAsleepEl.checked = Boolean(svc.startAsleep);
  svcEditKeepActiveEl.checked = Boolean(svc.keepActiveForNotifications);
  const perms: ServicePermissions = svc.permissions || {
    microphone: "ask",
    camera: "ask",
    clipboardRead: "ask",
    notifications: "allow",
    originGrants: {},
  };
  svcPermMicEl.value = perms.microphone || "ask";
  svcPermCamEl.value = perms.camera || "ask";
  svcPermClipEl.value = perms.clipboardRead || "ask";
  svcPermNotifEl.value = perms.notifications || "allow";
  editingOriginGrants = JSON.parse(JSON.stringify(perms.originGrants || {}));
  renderOriginGrants(svc.id);
  svcEditGroupEl.value = svc.group ?? "";
  svcEditDividerEl.checked = Boolean(svc.dividerAfter);
  svcEditCssEl.value = svc.customCss ?? "";
  const uaVal = svc.customUserAgent ?? "";
  svcEditUaEl.value = uaVal;
  const matchedPreset = Object.entries(UA_PRESETS).find(([, v]) => v === uaVal)?.[0];
  svcEditUaPresetEl.value = !uaVal ? "" : matchedPreset ?? "custom";
  svcEditProxyEl.value = svc.proxyServer ?? "";
  svcDarkModeEl.querySelectorAll("button").forEach((b) => {
    b.classList.toggle("active", b.dataset.dm === editingDarkMode);
  });

  svcModalTitleEl.textContent = svc.name;
  let host = svc.url;
  try {
    host = new URL(svc.url).host;
  } catch {
    // keep raw url
  }
  svcModalStatusEl.innerHTML = `<span class="status-dot"></span><span>Running · ${escapeHtml(host)}</span>`;
  svcEditNameEl.value = svc.name;
  renderServiceEditorPreview(svc);

  // Emoji picker
  emojiPickerEl.innerHTML = "";
  const noneBtn = document.createElement("button");
  noneBtn.type = "button";
  noneBtn.className = "emoji-btn" + (editingEmoji === null ? " selected" : "");
  noneBtn.textContent = "∅";
  noneBtn.title = "No tag";
  noneBtn.addEventListener("click", () => {
    editingEmoji = null;
    updateEditorSelections(svc);
  });
  emojiPickerEl.appendChild(noneBtn);

  for (const emoji of EMOJI_TAGS) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "emoji-btn" + (editingEmoji === emoji ? " selected" : "");
    btn.textContent = emoji;
    btn.addEventListener("click", () => {
      editingEmoji = emoji;
      updateEditorSelections(svc);
    });
    emojiPickerEl.appendChild(btn);
  }

  // Color swatches
  colorPickerEl.innerHTML = "";
  for (const hex of COLOR_SWATCHES) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "swatch-btn" + (editingColor.toLowerCase() === hex.toLowerCase() ? " selected" : "");
    btn.style.background = hex;
    btn.addEventListener("click", () => {
      editingColor = hex;
      updateEditorSelections(svc);
    });
    colorPickerEl.appendChild(btn);
  }

  modalServiceEl.classList.remove("hidden");
  await setOverlayOpen(true);
  svcEditNameEl.focus();
}

function updateEditorSelections(svc: ServiceInstance) {
  renderServiceEditorPreview(svc);
  emojiPickerEl.querySelectorAll(".emoji-btn").forEach((el) => {
    const text = el.textContent ?? "";
    const isSel = (editingEmoji === null && text === "∅") || text === editingEmoji;
    el.classList.toggle("selected", isSel);
  });
  colorPickerEl.querySelectorAll(".swatch-btn").forEach((el) => {
    const bg = (el as HTMLElement).style.background;
    // Compare normalized hex via dataset or re-match
    el.classList.toggle("selected", bg !== "" && rgbMatchesHex(bg, editingColor));
  });
}

function rgbMatchesHex(rgb: string, hex: string): boolean {
  const clean = hex.replace("#", "");
  const r = parseInt(clean.slice(0, 2), 16);
  const g = parseInt(clean.slice(2, 4), 16);
  const b = parseInt(clean.slice(4, 6), 16);
  return rgb.replace(/\s+/g, "") === `rgb(${r},${g},${b})`;
}

function renderSettingsModal() {
  setLaunchStartupEl.checked = state.settings.launchOnStartup;
  setStartMinimizedEl.checked = state.settings.startMinimized;
  setAllowMediaEl.checked = state.settings.allowMediaCalls !== false;
  setAlwaysOnTopEl.checked = Boolean(state.settings.alwaysOnTop);
  setFlashTaskbarEl.checked = state.settings.flashTaskbarOnUnread !== false;
  setConfirmQuitEl.checked = Boolean(state.settings.confirmOnQuit);
  setMinimizeTrayEl.checked = state.settings.minimizeToTray;
  setGlobalMuteEl.checked = state.settings.globalMute;
  const paused = isPausedNow();
  pauseStatusPillEl.classList.toggle("hidden", !paused);
  btnPause1hEl.textContent = paused ? "Resume" : "Pause 1h";
  setQuietEnabledEl.checked = state.settings.quietHoursEnabled;
  setQuietStartEl.value = state.settings.quietHoursStart || "19:00";
  setQuietEndEl.value = state.settings.quietHoursEnd || "08:00";
  setAdblockEl.checked = state.settings.adblockEnabled;
  adblockCounterEl.textContent = `${state.blockedRequests.toLocaleString()} blocked`;
  setCustomTitlebarEl.checked = state.settings.customTitlebar;
  setShowSplashEl.checked = state.settings.showSplash !== false;
  setMiniModeEl.checked = state.settings.miniMode;
  setExpandedSidebarEl.checked = Boolean(state.settings.expandedSidebar);
  setAddressBarEl.checked = Boolean(state.settings.showAddressBar);
  setSpellcheckEl.checked = state.settings.spellcheckEnabled !== false;
  setEcoModeEl.checked = Boolean(state.settings.ecoMode);
  setLazyStartupEl.checked = Boolean(state.settings.lazyStartup);
  setAdaptiveMemEl.checked = Boolean(state.settings.adaptiveMemorySaver);
  setMemPresetEl.querySelectorAll("button").forEach((b) => {
    b.classList.toggle("active", b.dataset.mem === (state.settings.memorySaverPreset || "balanced"));
  });
  setGlobalHotkeyEl.checked = state.settings.globalHotkeyEnabled !== false;
  setAutoSleepWsEl.checked = Boolean(state.settings.autoSleepHiddenWorkspace);
  setSleepModeEl.querySelectorAll("button").forEach((b) => {
    b.classList.toggle("active", b.dataset.sleep === (state.settings.sleepMode || "deep"));
  });
  setDefaultSleepEl.value = String(state.settings.defaultAutoSleepSeconds || 0);
  setNotifSoundEl.value = state.settings.notificationSound || "none";
  setDownloadDirEl.value = state.settings.downloadDir ?? "";
  setUiFontEl.value = state.settings.uiFont || "theme-default";
  setAdblockRulesEl.value = (state.settings.adblockCustomRules || []).join("\n");
  if (state.adblockRuleCount > 0) {
    adblockCounterEl.textContent = `${state.adblockRuleCount} rules · ${state.blockedRequests} blocked`;
  }
  renderLinkRulesList();
  setSettingsModeEl.querySelectorAll("button").forEach((b) => {
    b.classList.toggle("active", (b.dataset.simple === "true") === Boolean(state.settings.simpleSettings));
  });
  setUiModeEl.querySelectorAll("button").forEach((b) => {
    b.classList.toggle("active", b.dataset.mode === (state.settings.uiMode || "dark"));
  });
  setActiveGlowEl.checked = state.settings.showActiveGlow !== false;
  setTitlebarPillEl.checked = state.settings.showTitlebarPill !== false;
  setIconGapEl.value = String(state.settings.iconGap || 9);
  iconGapValEl.textContent = `${Math.round(state.settings.iconGap || 9)}px`;

  setTileShapeEl.querySelectorAll("button").forEach((b) => {
    b.classList.toggle("active", b.dataset.shape === (state.settings.tileShape || "squircle"));
  });
  setTrayStyleEl.querySelectorAll("button").forEach((b) => {
    b.classList.toggle("active", b.dataset.tray === (state.settings.trayIconStyle || "glass"));
  });
  setGlassBlurEl.querySelectorAll("button").forEach((b) => {
    b.classList.toggle("active", b.dataset.blur === (state.settings.glassBlur || "full"));
  });
  setOpenExternalEl.checked = state.settings.openExternalInBrowser;
  setShortcutHintsEl.checked = state.settings.showShortcutHints;
  setConfirmRemoveEl.checked = state.settings.confirmBeforeRemove;

  setSidebarWidthEl.value = String(state.settings.sidebarWidth);
  sidebarWidthValEl.textContent = `${Math.round(state.settings.sidebarWidth)}px`;
  setIconSizeEl.value = String(state.settings.iconSize || 42);
  iconSizeValEl.textContent = `${Math.round(state.settings.iconSize || 42)}px`;

  setDefaultDarkModeEl.querySelectorAll("button").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.dm === (state.settings.defaultDarkMode || "native-dark"));
  });

  setIconPackEl.querySelectorAll("button").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.pack === (state.settings.iconPack || "glass"));
  });

  setLayoutModeEl.querySelectorAll("button").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.layout === (state.settings.layoutMode || "vertical-left"));
  });

  setThemeEl.querySelectorAll("button").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.theme === (state.settings.theme || "liquid-glass"));
  });

  setCustomAccentEl.innerHTML = "";
  const resetAccent = document.createElement("button");
  resetAccent.type = "button";
  resetAccent.className = "ghost-btn";
  resetAccent.textContent = "Default";
  if (!state.settings.customAccent) resetAccent.style.borderColor = "var(--accent)";
  resetAccent.addEventListener("click", () => void saveSettingsPatch({ customAccent: null }));
  setCustomAccentEl.appendChild(resetAccent);

  for (const hex of COLOR_SWATCHES) {
    const sw = document.createElement("button");
    sw.type = "button";
    sw.className =
      "swatch-btn" +
      (state.settings.customAccent?.toLowerCase() === hex.toLowerCase() ? " selected" : "");
    sw.style.background = hex;
    sw.addEventListener("click", () => void saveSettingsPatch({ customAccent: hex }));
    setCustomAccentEl.appendChild(sw);
  }

  storagePathEl.textContent = state.dataDir || "%LOCALAPPDATA%\\app.trelli.desktop";
  aboutVersionEl.textContent = `v${state.version}`;

  perAppNotifListEl.innerHTML = "";
  if (state.services.length === 0) {
    perAppNotifListEl.innerHTML = `<p class="muted">Add services to configure per-app Windows notifications and unread badges.</p>`;
  } else {
    for (const svc of state.services) {
      const row = document.createElement("div");
      row.className = "settings-svc-row";
      const winOn = svc.desktopNotifications !== false;
      const badgeHidden = Boolean(svc.hideBadge);
      row.innerHTML = `
        <div class="settings-svc-left">
          <div class="catalog-icon" style="--svc-color:${safeCssHexColor(svc.iconColor)}">
            ${renderServiceGlyph(svc.catalogId, svc.iconLabel)}
          </div>
          <div style="min-width:0">
            <div class="catalog-name">${svc.emojiTag ? `${escapeHtml(svc.emojiTag)} ` : ""}${escapeHtml(svc.name)}</div>
            <div class="settings-svc-url">${winOn ? "🔔 Windows alerts on" : "🔕 Windows alerts off"} · ${badgeHidden ? "Badge hidden" : "Badge shown"}</div>
          </div>
        </div>
        <div class="svc-row-badges" style="gap:10px">
          <label class="inline-check" title="Allow native Windows toast alerts from this app">
            <input type="checkbox" class="js-win-notif" ${winOn ? "checked" : ""} />
            <span>Windows alerts</span>
          </label>
          <label class="inline-check" title="Permanently hide the 99+ unread badge & tray dot for this app">
            <input type="checkbox" class="js-hide-badge" ${badgeHidden ? "checked" : ""} />
            <span>Hide badge</span>
          </label>
        </div>
      `;
      row.querySelector<HTMLInputElement>(".js-win-notif")!.addEventListener("change", async (e) => {
        const checked = (e.target as HTMLInputElement).checked;
        await quickUpdateServiceField(svc, { desktopNotifications: checked });
      });
      row.querySelector<HTMLInputElement>(".js-hide-badge")!.addEventListener("change", async (e) => {
        const checked = (e.target as HTMLInputElement).checked;
        await quickUpdateServiceField(svc, { hideBadge: checked });
      });
      perAppNotifListEl.appendChild(row);
    }
  }

  perAppAudioListEl.innerHTML = "";
  if (state.services.length === 0) {
    perAppAudioListEl.innerHTML = `<p class="muted">Add services to manage per-app audio and alert chimes.</p>`;
  } else {
    for (const svc of state.services) {
      const row = document.createElement("div");
      row.className = "settings-svc-row";
      const tabMuted = Boolean(svc.audioMuted);
      const chimeMuted = Boolean(svc.soundMuted);
      row.innerHTML = `
        <div class="settings-svc-left">
          <div class="catalog-icon" style="--svc-color:${safeCssHexColor(svc.iconColor)}">
            ${renderServiceGlyph(svc.catalogId, svc.iconLabel)}
          </div>
          <div style="min-width:0">
            <div class="catalog-name">${svc.emojiTag ? `${escapeHtml(svc.emojiTag)} ` : ""}${escapeHtml(svc.name)}</div>
            <div class="settings-svc-url">${tabMuted ? "🔇 Tab audio muted" : "🔊 Tab audio on"} · ${chimeMuted ? "Chime muted" : "Chime allowed"}</div>
          </div>
        </div>
        <div class="svc-row-badges" style="gap:10px">
          <label class="inline-check" title="Mute all audio played inside this web app">
            <input type="checkbox" class="js-audio-tab-mute" ${tabMuted ? "checked" : ""} />
            <span>Mute tab</span>
          </label>
          <label class="inline-check" title="Mute Trelli's extra notification chime for this app">
            <input type="checkbox" class="js-audio-chime-mute" ${chimeMuted ? "checked" : ""} />
            <span>Mute chime</span>
          </label>
        </div>
      `;
      row.querySelector<HTMLInputElement>(".js-audio-tab-mute")!.addEventListener("change", async () => {
        state = await invoke<AppStateSnapshot>("toggle_service_audio_mute", { id: svc.id });
        renderSidebar();
        renderSettingsModal();
      });
      row.querySelector<HTMLInputElement>(".js-audio-chime-mute")!.addEventListener("change", (ev) => {
        const checked = (ev.target as HTMLInputElement).checked;
        void quickUpdateServiceField(svc, { soundMuted: checked });
      });
      perAppAudioListEl.appendChild(row);
    }
  }

  settingsServiceListEl.innerHTML = "";
  if (state.services.length === 0) {
    settingsServiceListEl.innerHTML = `<p class="muted">No services added yet.</p>`;
  } else {
    for (const svc of state.services) {
      const unread = state.unreadCounts[svc.id] || 0;
      const isSleeping = state.sleepingIds.includes(svc.id);
      const row = document.createElement("div");
      row.className = "settings-svc-row";
      row.innerHTML = `
        <div class="settings-svc-left">
          <div class="catalog-icon" style="--svc-color:${safeCssHexColor(svc.iconColor)}">
            ${renderServiceGlyph(svc.catalogId, svc.iconLabel)}
          </div>
          <div style="min-width:0">
            <div class="catalog-name">${svc.emojiTag ? `${escapeHtml(svc.emojiTag)} ` : ""}${escapeHtml(svc.name)}</div>
            <div class="settings-svc-url">${isSleeping ? "🌙 Sleeping · " : ""}${escapeHtml(svc.url)}</div>
          </div>
        </div>
        <div class="svc-row-badges">
          ${svc.group ? `<span class="group-pill-inline">${escapeHtml(svc.group)}</span>` : ""}
          ${unread > 0 ? `<button class="unread-pill-inline js-mark-read" title="Click to mark as read">${unread} unread ×</button>` : ""}
          <button class="ghost-btn js-customize">Customize</button>
        </div>
      `;
      row.querySelector(".js-customize")!.addEventListener("click", () => {
        void openServiceSettingsModal(svc.id);
      });
      const markBtn = row.querySelector(".js-mark-read");
      if (markBtn) {
        markBtn.addEventListener("click", () => {
          void invoke("mark_service_read", { id: svc.id });
        });
      }
      settingsServiceListEl.appendChild(row);
    }
  }
}

async function openSettingsModal(tab?: string) {
  await closeAllOverlays();
  if (tab) {
    document.querySelectorAll<HTMLButtonElement>(".settings-tab").forEach((t) => {
      t.classList.toggle("active", t.dataset.tab === tab);
    });
    document.querySelectorAll<HTMLElement>(".settings-pane").forEach((p) => {
      p.classList.toggle("active", p.dataset.pane === tab);
    });
  }
  // Refresh latest blocked-requests count from Rust
  state = await invoke<AppStateSnapshot>("get_state");
  renderSettingsModal();
  modalSettingsEl.classList.remove("hidden");
  await setOverlayOpen(true);
}

interface MenuEntry {
  label?: string;
  danger?: boolean;
  sep?: boolean;
  children?: MenuEntry[];
  onClick?: () => void | Promise<void>;
}

function renderMenuItems(container: HTMLElement, items: MenuEntry[], flipSubmenuLeft: boolean) {
  for (const item of items) {
    if (item.sep) {
      const sep = document.createElement("div");
      sep.className = "context-sep";
      container.appendChild(sep);
      continue;
    }
    if (item.children && item.children.length > 0) {
      const wrap = document.createElement("div");
      wrap.className = "context-submenu-wrap";

      const trigger = document.createElement("button");
      trigger.className = "context-submenu-trigger";
      trigger.setAttribute("role", "menuitem");
      trigger.innerHTML = `<span>${escapeHtml(item.label ?? "")}</span><span style="opacity:0.65">▸</span>`;
      trigger.addEventListener("click", (e) => {
        e.stopPropagation();
        wrap.classList.toggle("open");
      });

      const sub = document.createElement("div");
      sub.className = "context-submenu" + (flipSubmenuLeft ? " flip-left" : "");
      sub.setAttribute("role", "menu");
      renderMenuItems(sub, item.children, flipSubmenuLeft);

      wrap.appendChild(trigger);
      wrap.appendChild(sub);
      container.appendChild(wrap);
      continue;
    }

    const btn = document.createElement("button");
    btn.setAttribute("role", "menuitem");
    btn.textContent = item.label ?? "";
    if (item.danger) btn.classList.add("danger");
    btn.addEventListener("click", async () => {
      contextMenuEl.classList.add("hidden");
      if (item.onClick) await item.onClick();
    });
    container.appendChild(btn);
  }
}

async function showContextMenu(items: MenuEntry[], x: number, y: number) {
  contextMenuEl.innerHTML = "";
  const flipLeft = x + 410 > window.innerWidth;
  renderMenuItems(contextMenuEl, items, flipLeft);

  contextMenuEl.classList.remove("hidden");
  const rect = contextMenuEl.getBoundingClientRect();
  const left = Math.min(x + 4, window.innerWidth - rect.width - 8);
  const top = Math.min(y + 4, window.innerHeight - rect.height - 8);
  contextMenuEl.style.left = `${Math.max(8, left)}px`;
  contextMenuEl.style.top = `${Math.max(8, top)}px`;
  await setOverlayOpen(true);
}

async function openServiceContextMenu(svc: ServiceInstance, x: number, y: number) {
  const isSleeping = state.sleepingIds.includes(svc.id);
  const unread = state.unreadCounts[svc.id] || 0;

  const items = getEffectiveRailItems();
  const parentFolder = items.find(
    (it): it is Extract<RailItem, { kind: "folder" }> =>
      it.kind === "folder" && it.serviceIds.includes(svc.id)
  );
  const folders = items.filter(
    (it): it is Extract<RailItem, { kind: "folder" }> => it.kind === "folder"
  );
  const folderEntries: MenuEntry[] = [];
  if (parentFolder) {
    folderEntries.push({
      label: `Move out of "${parentFolder.name}"`,
      onClick: async () => {
        await closeAllOverlays();
        await moveServiceOutOfFolder(svc.id);
      },
    });
  } else if (folders.length > 0) {
    for (const f of folders.slice(0, 4)) {
      folderEntries.push({
        label: `Move into folder → ${f.name}`,
        onClick: async () => {
          await closeAllOverlays();
          await moveServiceIntoFolder(svc.id, f.id);
        },
      });
    }
  }

  const serviceSettingsSubmenu: MenuEntry[] = [
    {
      label: "Customize & sleep rules…",
      onClick: () => openServiceSettingsModal(svc.id),
    },
    {
      label: unread > 0 ? `Mark as read (${unread})` : "Mark as read",
      onClick: async () => {
        await closeAllOverlays();
        await invoke("mark_service_read", { id: svc.id });
      },
    },
    {
      label: svc.hideBadge ? "Show unread badge" : "Hide unread badge (99+)",
      onClick: async () => {
        await closeAllOverlays();
        await quickUpdateServiceField(svc, { hideBadge: !svc.hideBadge });
      },
    },
    {
      label:
        svc.desktopNotifications !== false
          ? "Windows alerts: On (turn off)"
          : "Windows alerts: Off (turn on)",
      onClick: async () => {
        await closeAllOverlays();
        await quickUpdateServiceField(svc, {
          desktopNotifications: svc.desktopNotifications === false,
        });
      },
    },
    {
      label: svc.audioMuted ? "Unmute tab audio" : "Mute tab audio",
      onClick: async () => {
        await closeAllOverlays();
        state = await invoke<AppStateSnapshot>("toggle_service_audio_mute", { id: svc.id });
        renderSidebar();
      },
    },
    {
      label: svc.soundMuted ? "Unmute alert chime" : "Mute alert chime",
      onClick: async () => {
        await closeAllOverlays();
        await quickUpdateServiceField(svc, { soundMuted: !svc.soundMuted });
      },
    },
    {
      label:
        state.settings.splitServiceId === svc.id
          ? "Close Split-View"
          : "Open side-by-side (Split-View)",
      onClick: async () => {
        await closeAllOverlays();
        const nextId = state.settings.splitServiceId === svc.id ? null : svc.id;
        state = await invoke<AppStateSnapshot>("set_split_service", { id: nextId });
        renderSidebar();
      },
    },
    {
      label: (state.poppedOutIds || []).includes(svc.id)
        ? "Dock back to Trelli"
        : "Pop out into separate window ↗",
      onClick: async () => {
        await closeAllOverlays();
        try {
          if ((state.poppedOutIds || []).includes(svc.id)) {
            state = await invoke<AppStateSnapshot>("dock_popout_service", { id: svc.id });
          } else {
            state = await invoke<AppStateSnapshot>("popout_service", { id: svc.id });
          }
          renderSidebar();
        } catch (err) {
          await uiAlert("Window error", String(err));
        }
      },
    },
    ...(folderEntries.length > 0 ? [{ sep: true }, ...folderEntries] : []),
    { sep: true },
    {
      label: "Open in default browser",
      onClick: async () => {
        await closeAllOverlays();
        await invoke("open_external_url", { url: svc.url });
      },
    },
    {
      label: "Copy service URL",
      onClick: async () => {
        await navigator.clipboard.writeText(svc.url).catch(() => {});
        await closeAllOverlays();
      },
    },
  ];

  const entries: MenuEntry[] = [
    {
      label: isSleeping ? "Wake in background" : "Put to sleep (free RAM)",
      onClick: async () => {
        await closeAllOverlays();
        if (isSleeping) {
          await wakeServiceBackground(svc.id);
        } else {
          await sleepService(svc.id);
        }
      },
    },
    {
      label: "Refresh service",
      onClick: async () => {
        await closeAllOverlays();
        await reloadService(svc.id);
      },
    },
    {
      label: `${svc.name} settings`,
      children: serviceSettingsSubmenu,
    },
    { sep: true },
    {
      label: "Remove service",
      danger: true,
      onClick: () => removeServiceById(svc.id),
    },
  ];
  await showContextMenu(entries, x, y);
}

async function openSeparatorContextMenu(sepId: string, x: number, y: number) {
  await showContextMenu(
    [
      {
        label: "Remove separator",
        danger: true,
        onClick: async () => {
          const next = getEffectiveRailItems().filter(
            (it) => !(it.kind === "separator" && it.id === sepId)
          );
          await closeAllOverlays();
          await saveRailItems(next);
        },
      },
      { sep: true },
      {
        label: "Add separator",
        onClick: async () => {
          await closeAllOverlays();
          await addRailSeparator();
        },
      },
      {
        label: "Add folder…",
        onClick: async () => {
          await closeAllOverlays();
          await addRailFolder();
        },
      },
    ],
    x,
    y
  );
}

async function openFolderContextMenu(
  folder: Extract<RailItem, { kind: "folder" }>,
  x: number,
  y: number
) {
  const awakeInside = folder.serviceIds.filter((id) => !state.sleepingIds.includes(id));
  const entries: MenuEntry[] = [
    {
      label: folder.collapsed ? "Expand folder" : "Collapse folder",
      onClick: async () => {
        const next = getEffectiveRailItems();
        const target = next.find((it) => it.kind === "folder" && it.id === folder.id);
        if (target && target.kind === "folder") {
          target.collapsed = !target.collapsed;
        }
        await closeAllOverlays();
        await saveRailItems(next);
      },
    },
    {
      label: "Rename folder…",
      onClick: async () => {
        await closeAllOverlays();
        const raw = await uiPrompt("Rename Folder", "Enter a new folder name:", folder.name);
        const name = raw?.trim();
        if (!name) return;
        const next = getEffectiveRailItems();
        const target = next.find((it) => it.kind === "folder" && it.id === folder.id);
        if (target && target.kind === "folder") {
          target.name = name;
          await saveRailItems(next);
        }
      },
    },
  ];

  if (awakeInside.length > 0) {
    entries.push({
      label: `Sleep all in "${folder.name}" (${awakeInside.length})`,
      onClick: async () => {
        await closeAllOverlays();
        for (const id of awakeInside) {
          await sleepService(id);
        }
        void refreshRamStats();
      },
    });
  }

  entries.push({ sep: true });
  entries.push({
    label: "Ungroup & delete folder",
    danger: true,
    onClick: async () => {
      const items = getEffectiveRailItems();
      const idx = items.findIndex((it) => it.kind === "folder" && it.id === folder.id);
      if (idx !== -1) {
        const replacement: RailItem[] = folder.serviceIds.map((id) => ({
          kind: "service",
          id,
        }));
        items.splice(idx, 1, ...replacement);
      }
      await closeAllOverlays();
      await saveRailItems(items);
    },
  });

  await showContextMenu(entries, x, y);
}

async function openWorkspaceContextMenu(x: number, y: number) {
  const hasInactiveAwake = state.services.some(
    (s) => s.id !== state.activeServiceId && !state.sleepingIds.includes(s.id)
  );

  const entries: MenuEntry[] = [
    { label: "Add a service…", onClick: () => openAddModal() },
    {
      label: "Add separator",
      onClick: async () => {
        await closeAllOverlays();
        await addRailSeparator();
      },
    },
    {
      label: "Add folder…",
      onClick: async () => {
        await closeAllOverlays();
        await addRailFolder();
      },
    },
    { sep: true },
  ];

  if (hasInactiveAwake) {
    entries.push({
      label: "Sleep all inactive services (save RAM)",
      onClick: async () => {
        state = await invoke<AppStateSnapshot>("sleep_all_inactive");
        await closeAllOverlays();
        renderSidebar();
        void refreshRamStats();
      },
    });
  }

  entries.push({ label: "Settings…", onClick: () => openSettingsModal() });

  await showContextMenu(entries, x, y);
}

async function openTitlebarContextMenu(x: number, y: number) {
  await showContextMenu(
    [
      { label: "Minimize", onClick: async () => { await closeAllOverlays(); await appWindow.minimize(); } },
      { label: "Maximize / Restore", onClick: async () => { await closeAllOverlays(); await appWindow.toggleMaximize(); } },
      {
        label: "Switch to native Windows titlebar",
        onClick: async () => {
          await saveSettingsPatch({ customTitlebar: false });
          await closeAllOverlays();
        },
      },
      { sep: true },
      { label: "Close Trelli", danger: true, onClick: () => appWindow.close() },
    ],
    x,
    y
  );
}

async function quickUpdateServiceField(
  svc: ServiceInstance,
  patch: Partial<{ desktopNotifications: boolean; hideBadge: boolean; muted: boolean; soundMuted: boolean }>
) {
  state = await invoke<AppStateSnapshot>("update_service", {
    payload: {
      id: svc.id,
      name: svc.name,
      iconColor: svc.iconColor,
      emojiTag: svc.emojiTag ?? null,
      zoomFactor: svc.zoomFactor,
      darkMode: svc.darkMode,
      muted: patch.muted ?? svc.muted,
      soundMuted: patch.soundMuted ?? Boolean(svc.soundMuted),
      desktopNotifications: patch.desktopNotifications ?? svc.desktopNotifications !== false,
      hideBadge: patch.hideBadge ?? Boolean(svc.hideBadge),
      muteDuringQuietHours: svc.muteDuringQuietHours,
      autoSleepSeconds:
        svc.autoSleepSeconds ?? (svc.autoSleepMinutes ? svc.autoSleepMinutes * 60 : 0),
      sleepOnMinimize: svc.sleepOnMinimize,
      startAsleep: svc.startAsleep,
      group: svc.group ?? null,
      dividerAfter: svc.dividerAfter,
      customCss: svc.customCss ?? "",
    },
  });
  renderSidebar();
  if (!modalSettingsEl.classList.contains("hidden")) {
    renderSettingsModal();
  }
}

async function saveSettingsPatch(patch: Partial<AppSettings>) {
  const next: AppSettings = { ...state.settings, ...patch };
  state = await invoke<AppStateSnapshot>("update_settings", { settings: next });
  renderSidebar();
  renderSettingsModal();
}

async function addCatalogService(svc: CatalogService) {
  const existingCount = state.services.filter((s) => s.catalogId === svc.id).length;
  const displayName = existingCount > 0 ? `${svc.name} (${existingCount + 1})` : svc.name;

  try {
    state = await invoke<AppStateSnapshot>("add_service", {
      payload: {
        catalogId: svc.id,
        name: displayName,
        url: svc.url,
        iconColor: svc.color,
        iconLabel: svc.short,
        emojiTag: null,
      },
    });
    modalAddEl.classList.add("hidden");
    renderSidebar();
  } catch (err) {
    await uiAlert("Failed to add service", String(err));
  }
}

async function switchService(id: string) {
  stopMediaTests();
  modalAddEl.classList.add("hidden");
  modalServiceEl.classList.add("hidden");
  modalSettingsEl.classList.add("hidden");
  modalQuickEl.classList.add("hidden");
  modalRamEl.classList.add("hidden");
  modalQuickStartEl.classList.add("hidden");
  modalQuitEl.classList.add("hidden");
  contextMenuEl.classList.add("hidden");
  state = await invoke<AppStateSnapshot>("switch_service", { id });
  renderSidebar();
}

async function wakeServiceBackground(id: string) {
  state = await invoke<AppStateSnapshot>("wake_service", { id });
  renderSidebar();
}

async function sleepService(id: string) {
  state = await invoke<AppStateSnapshot>("sleep_service", { id });
  renderSidebar();
}

async function removeServiceById(id: string) {
  const svc = state.services.find((s) => s.id === id);
  if (
    state.settings.confirmBeforeRemove &&
    !(await uiConfirm(
      "Remove Service",
      `Remove "${svc?.name ?? "this service"}" and its isolated local profile?`,
      "Remove",
      true
    ))
  ) {
    return;
  }
  state = await invoke<AppStateSnapshot>("remove_service", { id });
  await closeAllOverlays();
  renderSidebar();
}

async function reloadService(id?: string) {
  await invoke("reload_service", { id: id ?? null });
}

// Titlebar window buttons
document.getElementById("tb-min")!.addEventListener("click", () => void appWindow.minimize());
document.getElementById("tb-max")!.addEventListener("click", () => void appWindow.toggleMaximize());
document.getElementById("tb-close")!.addEventListener("click", () => void appWindow.close());

// Sidebar buttons
document.getElementById("btn-add-service")!.addEventListener("click", () => void openAddModal());
document.getElementById("btn-empty-add")!.addEventListener("click", () => void openAddModal());
document.getElementById("btn-reload")!.addEventListener("click", () => void reloadService());
btnDndEl.addEventListener("click", () => {
  void saveSettingsPatch({ globalMute: !state.settings.globalMute });
});
btnUiModeEl.addEventListener("click", () => {
  const next: UiMode = (state.settings.uiMode || "dark") === "dark" ? "light" : "dark";
  void saveSettingsPatch({ uiMode: next });
});
document.getElementById("btn-settings")!.addEventListener("click", () => void openSettingsModal());

// Close modal buttons & backdrop clicks
document.querySelectorAll("[data-close]").forEach((btn) => {
  btn.addEventListener("click", () => void closeAllOverlays());
});

[modalAddEl, modalServiceEl, modalSettingsEl, modalQuickEl, modalQuitEl, modalRamEl, modalQuickStartEl].forEach((backdrop) => {
  backdrop.addEventListener("click", (e) => {
    if (e.target === backdrop) void closeAllOverlays();
  });
});

// Live RAM Stats Bubble & Popover
async function refreshRamStats() {
  try {
    const stats = await invoke<RamStats>("get_ram_stats");
    const physMb = Math.round(stats.totalWorkingSetMb);
    ramPillTextEl.textContent = `${physMb} MB`;
    btnRamStatsEl.classList.remove("ram-ok", "ram-warn", "ram-high");
    btnRamStatsEl.classList.add(`ram-${stats.level}`);
    const pctPart =
      stats.systemRamGb > 0
        ? ` · ${stats.systemRamPct.toFixed(1)}% of ${Math.round(stats.systemRamGb)} GB`
        : "";
    ramTotalValEl.textContent = `${stats.totalWorkingSetMb.toFixed(0)} MiB`;
    ramEngineValEl.textContent = `${Math.round(stats.engineSharedMb ?? 0)} MiB`;
    ramShellValEl.textContent = `Shell ${stats.rootPrivateMb.toFixed(1)} MiB · ${stats.processCount} procs${pctPart}`;

    const ramBySvc = new Map((stats.serviceRam || []).map((r) => [r.serviceId, r]));
    ramServiceListEl.innerHTML = "";
    for (const svc of state.services) {
      const sleeping = state.sleepingIds.includes(svc.id);
      const poppedOut = (state.poppedOutIds || []).includes(svc.id);
      const entry = ramBySvc.get(svc.id);
      const mb = entry ? entry.ramMb : null;
      const ramBadgeClass =
        mb === null ? "" : mb >= 350 ? "ram-high" : mb >= 150 ? "ram-warn" : "ram-ok";
      const ramPillHtml = sleeping
        ? `<span class="ram-tab-pill">0 MiB</span>`
        : mb !== null
          ? `<span class="ram-tab-pill ${ramBadgeClass}" title="${entry!.sharedRenderer ? "Shared WebView2 renderer process (pro-rated)" : "Dedicated WebView2 renderer Private Working Set"}">${mb.toFixed(1)} MiB${entry!.sharedRenderer ? " ~" : ""}</span>`
          : `<span class="ram-tab-pill">Active</span>`;
      const statusText = sleeping
        ? "🌙 Sleeping (0 MiB)"
        : poppedOut
          ? "↗ Popped-out Window"
          : entry?.sharedRenderer
            ? "● Active (shared renderer)"
            : "● Active WebView2";

      const row = document.createElement("div");
      row.className = "settings-svc-row";
      row.innerHTML = `
        <div class="settings-svc-left">
          <div class="catalog-icon" style="--svc-color:${safeCssHexColor(svc.iconColor)}">
            ${glyphFor(svc.catalogId, svc.iconLabel, safeCssHexColor(svc.iconColor))}
          </div>
          <div>
            <div class="catalog-name">${escapeHtml(svc.name)}</div>
            <div class="settings-svc-url">${statusText}</div>
          </div>
        </div>
        <div class="svc-row-badges" style="gap:8px">
          ${ramPillHtml}
          <button class="ghost-btn">${poppedOut ? "Dock" : sleeping ? "Wake" : "Sleep"}</button>
        </div>
      `;
      row.querySelector("button")!.addEventListener("click", async () => {
        if (poppedOut) {
          state = await invoke<AppStateSnapshot>("dock_popout_service", { id: svc.id });
          renderSidebar();
        } else if (sleeping) {
          await wakeServiceBackground(svc.id);
        } else {
          await sleepService(svc.id);
        }
        setTimeout(() => void refreshRamStats(), 450);
      });
      ramServiceListEl.appendChild(row);
    }
  } catch {
    // ignore transient stats read error
  }
}

btnRamStatsEl.addEventListener("click", async () => {
  await closeAllOverlays();
  await refreshRamStats();
  modalRamEl.classList.remove("hidden");
  await setOverlayOpen(true);
});

document.getElementById("btn-ram-refresh")!.addEventListener("click", () => void refreshRamStats());

// Address Bar controls
document.getElementById("addr-back")!.addEventListener("click", () => void invoke("navigate_service", { direction: "back" }));
document.getElementById("addr-fwd")!.addEventListener("click", () => void invoke("navigate_service", { direction: "forward" }));
document.getElementById("addr-reload")!.addEventListener("click", () => void reloadService());
document.getElementById("addr-copy")!.addEventListener("click", () => {
  if (addrUrlEl.value) void navigator.clipboard.writeText(addrUrlEl.value);
});

// Simple / Advanced Settings, Expanded Sidebar & Address Bar toggles
setSettingsModeEl.querySelectorAll("button").forEach((btn) => {
  btn.addEventListener("click", () => {
    void saveSettingsPatch({ simpleSettings: btn.dataset.simple === "true" });
  });
});
setExpandedSidebarEl.addEventListener("change", () => {
  const showNames = setExpandedSidebarEl.checked;
  void saveSettingsPatch({
    expandedSidebar: showNames,
    showHorizontalLabels: showNames,
    miniMode: showNames ? false : state.settings.miniMode,
  });
});
setAddressBarEl.addEventListener("change", () => {
  void saveSettingsPatch({ showAddressBar: setAddressBarEl.checked });
});

function renderLinkRulesList() {
  linkRulesListEl.innerHTML = "";
  const rules = state.settings.linkRules || [];
  if (rules.length === 0) {
    linkRulesListEl.innerHTML = `<p class="muted" style="font-size:12px">No custom link rules yet.</p>`;
    return;
  }
  rules.forEach((rule, idx) => {
    const row = document.createElement("div");
    row.className = "settings-svc-row";
    const desc =
      rule.action === "in-app"
        ? "Keep In-App"
        : rule.action === "custom-app"
          ? `Open in ${rule.appPath || "default browser"}`
          : "Default Browser";
    row.innerHTML = `
      <div>
        <div class="catalog-name">${escapeHtml(rule.pattern)}</div>
        <div class="settings-svc-url">${escapeHtml(desc)}</div>
      </div>
      <button class="danger-btn">Remove</button>
    `;
    row.querySelector("button")!.addEventListener("click", () => {
      const next = [...rules];
      next.splice(idx, 1);
      void saveSettingsPatch({ linkRules: next });
    });
    linkRulesListEl.appendChild(row);
  });
}

setSpellcheckEl.addEventListener("change", () => {
  void saveSettingsPatch({ spellcheckEnabled: setSpellcheckEl.checked });
});
setEcoModeEl.addEventListener("change", () => {
  void saveSettingsPatch({ ecoMode: setEcoModeEl.checked });
});
setLazyStartupEl.addEventListener("change", () => {
  void saveSettingsPatch({ lazyStartup: setLazyStartupEl.checked });
});
setAdaptiveMemEl.addEventListener("change", () => {
  void saveSettingsPatch({
    adaptiveMemorySaver: setAdaptiveMemEl.checked,
    memorySaverPreset: setAdaptiveMemEl.checked ? "adaptive" : state.settings.memorySaverPreset,
  });
});
setMemPresetEl.querySelectorAll("button").forEach((btn) => {
  btn.addEventListener("click", () => {
    const preset = btn.dataset.mem as "balanced" | "lazy-on-demand" | "adaptive" | undefined;
    if (!preset) return;
    if (preset === "balanced") {
      void saveSettingsPatch({
        memorySaverPreset: "balanced",
        lazyStartup: false,
        adaptiveMemorySaver: false,
      });
    } else if (preset === "lazy-on-demand") {
      void saveSettingsPatch({
        memorySaverPreset: "lazy-on-demand",
        lazyStartup: true,
        adaptiveMemorySaver: false,
      });
    } else {
      void saveSettingsPatch({
        memorySaverPreset: "adaptive",
        lazyStartup: true,
        adaptiveMemorySaver: true,
      });
    }
  });
});
setNotifSoundEl.addEventListener("change", () => {
  void saveSettingsPatch({ notificationSound: setNotifSoundEl.value });
  void playNotificationSound(setNotifSoundEl.value, state.settings.preferredSpeakerId);
});
document.getElementById("btn-test-notif-sound")!.addEventListener("click", () => {
  void playNotificationSound(setNotifSoundEl.value, state.settings.preferredSpeakerId);
});
document.getElementById("btn-test-speaker")!.addEventListener("click", () => {
  const spk = setSpeakerDeviceEl.value || null;
  void playNotificationSound(
    setNotifSoundEl.value === "none" ? "glass-drop" : setNotifSoundEl.value,
    spk
  );
});

// ===== Audio & Video Hardware Controller (modularized in src/media.ts) =====
const { stopMediaTests, populateMediaDevices } = createMediaController(
  {
    setMicDeviceEl,
    setCamDeviceEl,
    setSpeakerDeviceEl,
    micMeterWrapEl,
    micMeterFillEl,
    btnTestMicEl,
    btnTestCamEl,
    camPreviewVideoEl,
  },
  () => state.settings,
  saveSettingsPatch
);

document.getElementById("btn-refresh-devices")!.addEventListener("click", () => {
  void populateMediaDevices(true);
});

setSleepModeEl.querySelectorAll("button").forEach((btn) => {
  btn.addEventListener("click", () => {
    const mode = btn.dataset.sleep as "deep" | "fast" | undefined;
    if (mode) void saveSettingsPatch({ sleepMode: mode });
  });
});
setDefaultSleepEl.addEventListener("change", () => {
  const secs = Number(setDefaultSleepEl.value) || 0;
  void saveSettingsPatch({ defaultAutoSleepSeconds: secs > 0 ? secs : null });
});
svcEditSleepEl.addEventListener("change", () => {
  const isCustom = svcEditSleepEl.value === "custom";
  svcEditSleepCustomEl.classList.toggle("hidden", !isCustom);
  if (isCustom && !svcEditSleepCustomEl.value) {
    svcEditSleepCustomEl.value = "30";
    svcEditSleepCustomEl.focus();
  }
});
setGlobalHotkeyEl.addEventListener("change", () => {
  void saveSettingsPatch({ globalHotkeyEnabled: setGlobalHotkeyEl.checked });
});
setAutoSleepWsEl.addEventListener("change", () => {
  void saveSettingsPatch({ autoSleepHiddenWorkspace: setAutoSleepWsEl.checked });
});
titlebarSplitPill.addEventListener("click", async () => {
  state = await invoke<AppStateSnapshot>("set_split_service", { id: null });
  renderSidebar();
});

async function refreshStorageStats() {
  storageCacheSummaryEl.textContent = "Calculating profile & cache footprint…";
  try {
    const stats = await invoke<StorageStats>("get_storage_stats");
    storageCacheSummaryEl.textContent = `Total profile data: ${stats.totalMb.toFixed(1)} MiB · Clearable cache: ${stats.cacheMb.toFixed(1)} MiB (cookies & logins are never touched).`;
  } catch {
    storageCacheSummaryEl.textContent = "Could not inspect profile storage.";
  }
}

document.getElementById("btn-refresh-storage")!.addEventListener("click", () => {
  void refreshStorageStats();
});
document.getElementById("btn-clear-cache")!.addEventListener("click", async () => {
  try {
    const freed = await invoke<number>("clear_app_cache");
    storageCacheSummaryEl.textContent = `Cleared ${freed.toFixed(1)} MiB of cache! All logins preserved.`;
    setTimeout(() => void refreshStorageStats(), 1200);
  } catch (err) {
    await uiAlert("Failed to clear cache", String(err));
  }
});

setUiFontEl.addEventListener("change", () => {
  void saveSettingsPatch({ uiFont: setUiFontEl.value as UiFont });
});
document.getElementById("btn-browse-dl-dir")!.addEventListener("click", async () => {
  try {
    const picked = await invoke<string | null>("pick_download_dir");
    if (picked) {
      setDownloadDirEl.value = picked;
      await saveSettingsPatch({ downloadDir: picked });
    }
  } catch (err) {
    await uiAlert("Folder picker error", String(err));
  }
});
setDownloadDirEl.addEventListener("change", () => {
  const dir = setDownloadDirEl.value.trim();
  void saveSettingsPatch({ downloadDir: dir || null });
});
document.getElementById("btn-clear-dl-dir")!.addEventListener("click", () => {
  setDownloadDirEl.value = "";
  void saveSettingsPatch({ downloadDir: null });
});
document.getElementById("btn-preview-splash")!.addEventListener("click", () => {
  playSplashOnce();
});
document.getElementById("btn-add-rule")!.addEventListener("click", () => {
  const pattern = rulePatternEl.value.trim();
  if (!pattern) return;
  const action = ruleActionEl.value as LinkRule["action"];
  const appPath = ruleAppEl.value.trim() || null;
  const next: LinkRule[] = [...(state.settings.linkRules || []), { pattern, action, appPath }];
  rulePatternEl.value = "";
  ruleAppEl.value = "";
  void saveSettingsPatch({ linkRules: next });
});

document.getElementById("btn-confirm-quit-yes")!.addEventListener("click", () => {
  void invoke("quit_app");
});

// Search & Custom URL form
searchInputEl.addEventListener("input", () => renderCatalog(searchInputEl.value));

customFormEl.addEventListener("submit", async (e) => {
  e.preventDefault();
  const name = customNameEl.value.trim();
  const url = customUrlEl.value.trim();
  if (!name || !url) return;

  const color = COLOR_SWATCHES[state.services.length % COLOR_SWATCHES.length];
  const short = name
    .split(/\s+/)
    .map((w) => w[0])
    .join("")
    .slice(0, 2)
    .toUpperCase();

  try {
    state = await invoke<AppStateSnapshot>("add_service", {
      payload: {
        catalogId: "custom",
        name,
        url,
        iconColor: color,
        iconLabel: short || "WB",
        emojiTag: null,
      },
    });
    customNameEl.value = "";
    customUrlEl.value = "";
    modalAddEl.classList.add("hidden");
    renderSidebar();
  } catch (err) {
    await uiAlert("Error", String(err));
  }
});

// Per-service modal actions
document.getElementById("svc-btn-save")!.addEventListener("click", async () => {
  if (!editingServiceId) return;
  const name = svcEditNameEl.value.trim();
  if (!name) return;

  state = await invoke<AppStateSnapshot>("update_service", {
    payload: {
      id: editingServiceId,
      name,
      iconColor: editingColor,
      emojiTag: editingEmoji,
      zoomFactor: editingZoom,
      darkMode: editingDarkMode,
      desktopNotifications: svcEditDesktopNotifEl.checked,
      hideBadge: svcEditHideBadgeEl.checked,
      muted: svcEditMutedEl.checked,
      muteDuringQuietHours: svcEditQuietEl.checked,
      autoSleepSeconds:
        svcEditSleepEl.value === "custom"
          ? Math.max(5, Number(svcEditSleepCustomEl.value) || 30)
          : Number(svcEditSleepEl.value) || 0,
      sleepOnMinimize: svcEditSleepMinEl.checked,
      startAsleep: svcEditStartAsleepEl.checked,
      keepActiveForNotifications: svcEditKeepActiveEl.checked,
      permissions: {
        microphone: svcPermMicEl.value as PermissionState,
        camera: svcPermCamEl.value as PermissionState,
        clipboardRead: svcPermClipEl.value as PermissionState,
        notifications: svcPermNotifEl.value as PermissionState,
        originGrants: editingOriginGrants,
      },
      group: svcEditGroupEl.value.trim() || null,
      dividerAfter: svcEditDividerEl.checked,
      customCss: svcEditCssEl.value,
      customUserAgent: svcEditUaEl.value.trim(),
      proxyServer: svcEditProxyEl.value.trim(),
    },
  });
  await closeAllOverlays();
  renderSidebar();
});

svcEditUaPresetEl.addEventListener("change", () => {
  const val = svcEditUaPresetEl.value;
  if (!val) {
    svcEditUaEl.value = "";
  } else if (UA_PRESETS[val]) {
    svcEditUaEl.value = UA_PRESETS[val];
  } else {
    svcEditUaEl.focus();
  }
});

svcEditUaEl.addEventListener("input", () => {
  const v = svcEditUaEl.value.trim();
  const matched = Object.entries(UA_PRESETS).find(([, p]) => p === v)?.[0];
  svcEditUaPresetEl.value = !v ? "" : matched ?? "custom";
});

document.getElementById("btn-save-adblock-rules")!.addEventListener("click", async () => {
  const rules = setAdblockRulesEl.value
    .split(/\r?\n/)
    .map((l) => l.trim())
    .filter(Boolean);
  try {
    state = await invoke<AppStateSnapshot>("set_adblock_custom_rules", { rules });
    renderSettingsModal();
    await uiAlert("Ad-Blocker Updated", `Applied ${state.adblockRuleCount} active filter rules.`);
  } catch (err) {
    await uiAlert("Invalid Ad-Blocker Rules", String(err));
  }
});

document.getElementById("svc-btn-mark-read")!.addEventListener("click", async () => {
  if (!editingServiceId) return;
  const id = editingServiceId;
  await invoke("mark_service_read", { id });
  await closeAllOverlays();
});

document.getElementById("svc-btn-reload")!.addEventListener("click", async () => {
  if (!editingServiceId) return;
  const id = editingServiceId;
  await closeAllOverlays();
  await reloadService(id);
});

document.getElementById("svc-btn-remove")!.addEventListener("click", async () => {
  if (!editingServiceId) return;
  await removeServiceById(editingServiceId);
});

document.getElementById("svc-zoom-out")!.addEventListener("click", () => {
  editingZoom = Math.max(0.5, Math.round((editingZoom - 0.1) * 100) / 100);
  svcZoomLabelEl.textContent = `${Math.round(editingZoom * 100)}%`;
});
document.getElementById("svc-zoom-in")!.addEventListener("click", () => {
  editingZoom = Math.min(2.0, Math.round((editingZoom + 0.1) * 100) / 100);
  svcZoomLabelEl.textContent = `${Math.round(editingZoom * 100)}%`;
});
document.getElementById("svc-zoom-reset")!.addEventListener("click", () => {
  editingZoom = 1.0;
  svcZoomLabelEl.textContent = "100%";
});

svcDarkModeEl.querySelectorAll("button").forEach((btn) => {
  btn.addEventListener("click", () => {
    const dm = btn.dataset.dm as DarkModePolicy | undefined;
    if (!dm) return;
    editingDarkMode = dm;
    svcDarkModeEl.querySelectorAll("button").forEach((b) => b.classList.toggle("active", b === btn));
  });
});

// App settings controls
document.querySelectorAll(".settings-tab").forEach((tab) => {
  tab.addEventListener("click", () => {
    const name = (tab as HTMLElement).dataset.tab;
    if (name === "audio-video") {
      void populateMediaDevices(false);
    } else {
      stopMediaTests();
      if (name === "storage") {
        void refreshStorageStats();
      }
    }
    document.querySelectorAll(".settings-tab").forEach((t) => t.classList.toggle("active", t === tab));
    document.querySelectorAll(".settings-pane").forEach((p) => {
      p.classList.toggle("active", (p as HTMLElement).dataset.pane === name);
    });
  });
});

setLaunchStartupEl.addEventListener("change", () => {
  void saveSettingsPatch({ launchOnStartup: setLaunchStartupEl.checked });
});
setStartMinimizedEl.addEventListener("change", () => {
  void saveSettingsPatch({ startMinimized: setStartMinimizedEl.checked });
});
setAllowMediaEl.addEventListener("change", () => {
  void saveSettingsPatch({ allowMediaCalls: setAllowMediaEl.checked });
});
setAlwaysOnTopEl.addEventListener("change", () => {
  void saveSettingsPatch({ alwaysOnTop: setAlwaysOnTopEl.checked });
});
setFlashTaskbarEl.addEventListener("change", () => {
  void saveSettingsPatch({ flashTaskbarOnUnread: setFlashTaskbarEl.checked });
});
setConfirmQuitEl.addEventListener("change", () => {
  void saveSettingsPatch({ confirmOnQuit: setConfirmQuitEl.checked });
});
setMinimizeTrayEl.addEventListener("change", () => {
  void saveSettingsPatch({ minimizeToTray: setMinimizeTrayEl.checked });
});
setGlobalMuteEl.addEventListener("change", () => {
  void saveSettingsPatch({ globalMute: setGlobalMuteEl.checked });
});
btnTestBadgeEl.addEventListener("click", async () => {
  try {
    await invoke("test_unread_badge");
  } catch (err) {
    await uiAlert("Error", String(err));
  }
});
btnPause1hEl.addEventListener("click", async () => {
  state = await invoke<AppStateSnapshot>("pause_notifications_1h");
  renderSidebar();
  renderSettingsModal();
});
setQuietEnabledEl.addEventListener("change", () => {
  void saveSettingsPatch({ quietHoursEnabled: setQuietEnabledEl.checked });
});
setQuietStartEl.addEventListener("change", () => {
  void saveSettingsPatch({ quietHoursStart: setQuietStartEl.value });
});
setQuietEndEl.addEventListener("change", () => {
  void saveSettingsPatch({ quietHoursEnd: setQuietEndEl.value });
});
setAdblockEl.addEventListener("change", () => {
  void saveSettingsPatch({ adblockEnabled: setAdblockEl.checked });
});
setCustomTitlebarEl.addEventListener("change", () => {
  void saveSettingsPatch({ customTitlebar: setCustomTitlebarEl.checked });
});
setShowSplashEl.addEventListener("change", () => {
  void saveSettingsPatch({ showSplash: setShowSplashEl.checked });
});
setUiModeEl.querySelectorAll("button").forEach((btn) => {
  btn.addEventListener("click", () => {
    const uiMode = btn.dataset.mode as UiMode | undefined;
    if (uiMode) void saveSettingsPatch({ uiMode });
  });
});

document.getElementById("btn-open-quickstart")!.addEventListener("click", async () => {
  await closeAllOverlays();
  qsNeverAgainEl.checked = Boolean(state.settings.quickStartDismissed);
  modalQuickStartEl.classList.remove("hidden");
  await setOverlayOpen(true);
});

document.getElementById("btn-qs-done")!.addEventListener("click", async () => {
  await saveSettingsPatch({ quickStartDismissed: qsNeverAgainEl.checked });
  await closeAllOverlays();
});

setMiniModeEl.addEventListener("change", () => {
  const mini = setMiniModeEl.checked;
  void saveSettingsPatch({
    miniMode: mini,
    expandedSidebar: mini ? false : state.settings.expandedSidebar,
    showHorizontalLabels: mini ? false : state.settings.showHorizontalLabels,
  });
});
setActiveGlowEl.addEventListener("change", () => {
  void saveSettingsPatch({ showActiveGlow: setActiveGlowEl.checked });
});
setTitlebarPillEl.addEventListener("change", () => {
  void saveSettingsPatch({ showTitlebarPill: setTitlebarPillEl.checked });
});

setTileShapeEl.querySelectorAll("button").forEach((btn) => {
  btn.addEventListener("click", () => {
    const tileShape = btn.dataset.shape as TileShape | undefined;
    if (tileShape) void saveSettingsPatch({ tileShape });
  });
});
setTrayStyleEl.querySelectorAll("button").forEach((btn) => {
  btn.addEventListener("click", () => {
    const trayIconStyle = btn.dataset.tray as TrayIconStyle | undefined;
    if (trayIconStyle) void saveSettingsPatch({ trayIconStyle });
  });
});
setGlassBlurEl.querySelectorAll("button").forEach((btn) => {
  btn.addEventListener("click", () => {
    const glassBlur = btn.dataset.blur as GlassBlur | undefined;
    if (glassBlur) void saveSettingsPatch({ glassBlur });
  });
});

setIconGapEl.addEventListener("input", () => {
  const val = Number(setIconGapEl.value);
  iconGapValEl.textContent = `${val}px`;
  document.documentElement.style.setProperty("--icon-gap", `${val}px`);
});
setIconGapEl.addEventListener("change", () => {
  void saveSettingsPatch({ iconGap: Number(setIconGapEl.value) });
});

// Backup & Restore Settings
document.getElementById("btn-export-backup")!.addEventListener("click", async () => {
  const json = await invoke<string>("export_config_json");
  const blob = new Blob([json], { type: "application/json" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  const date = new Date().toISOString().slice(0, 10);
  a.href = url;
  a.download = `trelli-backup-${date}.json`;
  a.click();
  URL.revokeObjectURL(url);
});

document.getElementById("btn-import-backup")!.addEventListener("click", () => {
  importBackupFileEl.value = "";
  importBackupFileEl.click();
});

importBackupFileEl.addEventListener("change", async () => {
  const file = importBackupFileEl.files?.[0];
  if (!file) return;
  try {
    const text = await file.text();
    state = await invoke<AppStateSnapshot>("import_config_json", { json: text });
    renderSidebar();
    renderSettingsModal();
    await uiAlert("Backup Restored", "Configuration restored successfully! Existing local logins were preserved.");
  } catch (err) {
    await uiAlert("Restore Failed", String(err));
  }
});

// About & Live GitHub Update Checker + 1-Click Installer
let latestReleaseUrl = "https://github.com/theblaydrunner/trelli/releases/latest";
let latestInstallerUrl: string | null = null;
let latestVersionTag = "";

document.getElementById("btn-check-updates")!.addEventListener("click", async () => {
  updateStatusEl.textContent = "Checking GitHub Releases…";
  btnOpenReleasesEl.classList.add("hidden");
  btnInstallUpdateEl.classList.add("hidden");
  latestInstallerUrl = null;
  const controller = new AbortController();
  const timer = window.setTimeout(() => controller.abort(), 10000);
  try {
    const res = await fetch("https://api.github.com/repos/theblaydrunner/trelli/releases/latest", {
      headers: { Accept: "application/vnd.github+json" },
      signal: controller.signal,
    });
    if (!res.ok) throw new Error(`GitHub API returned HTTP ${res.status}`);
    const data = (await res.json()) as {
      tag_name?: string;
      html_url?: string;
      assets?: { name?: string; browser_download_url?: string }[];
    };
    const latestTag = (data.tag_name ?? "").replace(/^v/i, "").trim();
    if (!latestTag) {
      throw new Error("Release metadata did not include a valid version tag");
    }
    latestVersionTag = latestTag;
    const candidateUrl = data.html_url ?? "";
    latestReleaseUrl = isTrustedReleaseUrl(candidateUrl)
      ? candidateUrl
      : "https://github.com/theblaydrunner/trelli/releases/latest";

    const setupAsset = (data.assets || []).find(
      (a) =>
        typeof a.name === "string" &&
        a.name.endsWith("_x64-setup.exe") &&
        typeof a.browser_download_url === "string" &&
        a.browser_download_url.startsWith("https://github.com/theblaydrunner/trelli/releases/download/")
    );
    if (setupAsset?.browser_download_url) {
      latestInstallerUrl = setupAsset.browser_download_url;
    }

    const cmp = compareSemver(latestTag, state.version);
    if (cmp > 0) {
      if (state.isPortableInstall) {
        updateStatusEl.textContent = `New update available: v${latestTag} (you have v${state.version}, Portable edition). Download the Portable ZIP from GitHub Releases to replace your trelli.exe, or install the Windows Installer below.`;
        btnInstallUpdateEl.textContent = "Install Windows Installer";
      } else {
        updateStatusEl.textContent = `New update available: v${latestTag} (you have v${state.version}). Your logins & settings are preserved.`;
        btnInstallUpdateEl.textContent = "Install Update Now (1-Click)";
      }
      if (latestInstallerUrl) {
        btnInstallUpdateEl.classList.remove("hidden");
      }
      btnOpenReleasesEl.classList.remove("hidden");
    } else if (cmp < 0) {
      updateStatusEl.textContent = `You're running a newer build (v${state.version}) than the latest release (v${latestTag}).`;
    } else {
      updateStatusEl.textContent = `You're up to date (v${state.version}).`;
    }
  } catch (err) {
    if (err instanceof DOMException && err.name === "AbortError") {
      updateStatusEl.textContent = "Update check timed out after 10 seconds. Check your internet connection.";
    } else {
      updateStatusEl.textContent = `Could not check for updates: ${String(err)}`;
    }
  } finally {
    window.clearTimeout(timer);
  }
});

btnInstallUpdateEl.addEventListener("click", async () => {
  if (!latestInstallerUrl) return;
  const ok = await uiConfirm(
    `Install Trelli v${latestVersionTag}?`,
    "Trelli will download the official Windows installer from GitHub Releases, launch it, and close so the update can finish cleanly. All local logins and settings are preserved.",
    "Download & Install",
    false
  );
  if (!ok) return;
  btnInstallUpdateEl.disabled = true;
  updateStatusEl.textContent = `Downloading Trelli v${latestVersionTag} installer from GitHub Releases…`;
  try {
    await invoke("download_and_install_update", { assetUrl: latestInstallerUrl });
  } catch (err) {
    btnInstallUpdateEl.disabled = false;
    updateStatusEl.textContent = `Auto-install failed: ${String(err)}`;
    await uiAlert("Update Download Failed", String(err));
  }
});

btnOpenReleasesEl.addEventListener("click", () => {
  void invoke("open_external_url", { url: latestReleaseUrl });
});
document.getElementById("btn-open-github")!.addEventListener("click", () => {
  void invoke("open_external_url", { url: "https://github.com/theblaydrunner/trelli" });
});
document.getElementById("btn-open-issues")!.addEventListener("click", () => {
  void invoke("open_external_url", { url: "https://github.com/theblaydrunner/trelli/issues" });
});
setOpenExternalEl.addEventListener("change", () => {
  void saveSettingsPatch({ openExternalInBrowser: setOpenExternalEl.checked });
});
setShortcutHintsEl.addEventListener("change", () => {
  void saveSettingsPatch({ showShortcutHints: setShortcutHintsEl.checked });
});
setConfirmRemoveEl.addEventListener("change", () => {
  void saveSettingsPatch({ confirmBeforeRemove: setConfirmRemoveEl.checked });
});

setSidebarWidthEl.addEventListener("input", () => {
  const val = Number(setSidebarWidthEl.value);
  sidebarWidthValEl.textContent = `${val}px`;
  document.documentElement.style.setProperty("--sidebar-width", `${val}px`);
});
setSidebarWidthEl.addEventListener("change", () => {
  void saveSettingsPatch({ sidebarWidth: Number(setSidebarWidthEl.value) });
});

setIconSizeEl.addEventListener("input", () => {
  const val = Number(setIconSizeEl.value);
  iconSizeValEl.textContent = `${val}px`;
  document.documentElement.style.setProperty("--icon-size", `${val}px`);
});
setIconSizeEl.addEventListener("change", () => {
  void saveSettingsPatch({ iconSize: Number(setIconSizeEl.value) });
});

setDefaultDarkModeEl.querySelectorAll("button").forEach((btn) => {
  btn.addEventListener("click", () => {
    const dm = btn.dataset.dm as DarkModePolicy | undefined;
    if (dm) void saveSettingsPatch({ defaultDarkMode: dm });
  });
});

setIconPackEl.querySelectorAll("button").forEach((btn) => {
  btn.addEventListener("click", () => {
    const pack = btn.dataset.pack as IconPack | undefined;
    if (pack) void saveSettingsPatch({ iconPack: pack });
  });
});

setLayoutModeEl.querySelectorAll("button").forEach((btn) => {
  btn.addEventListener("click", () => {
    const layoutMode = btn.dataset.layout as LayoutMode | undefined;
    if (layoutMode) void saveSettingsPatch({ layoutMode });
  });
});

setThemeEl.querySelectorAll("button").forEach((btn) => {
  btn.addEventListener("click", () => {
    const theme = btn.dataset.theme as ThemeId | undefined;
    if (theme) void saveSettingsPatch({ theme });
  });
});

document.getElementById("btn-open-data-dir")!.addEventListener("click", () => {
  void invoke("open_data_folder");
});

// Suppress WebView2's default browser right-click menu on Trelli chrome
// and show context-aware desktop menus instead (keep native menu on text inputs).
document.addEventListener("contextmenu", (e) => {
  const target = e.target as HTMLElement | null;
  if (!target) return;
  if (target.closest("input, textarea, [contenteditable]")) return;

  e.preventDefault();
  if (target.closest("#titlebar")) {
    void openTitlebarContextMenu(e.clientX, e.clientY);
  } else if (target.closest("#sidebar, #stage")) {
    void openWorkspaceContextMenu(e.clientX, e.clientY);
  }
});

window.addEventListener("click", (e) => {
  if (!contextMenuEl.classList.contains("hidden") && !contextMenuEl.contains(e.target as Node)) {
    void closeAllOverlays();
  }
});

async function adjustActiveZoom(delta: number | "reset") {
  const active = state.services.find((s) => s.id === state.activeServiceId);
  if (!active) return;
  const current = active.zoomFactor || 1.0;
  const next = delta === "reset" ? 1.0 : Math.min(2.0, Math.max(0.5, current + delta));
  state = await invoke<AppStateSnapshot>("set_service_zoom", {
    id: active.id,
    zoomFactor: next,
  });
}

// Draggable sidebar resize handle (works smoothly for Left, Right, Top & Bottom layouts)
// Temporarily lifts overlay during drag so child WebView2 never steals mouse events,
// scales icons proportionally, and auto-snaps into Mini Mode at the smallest position!
sidebarResizerEl.addEventListener("mousedown", (e) => {
  e.preventDefault();
  sidebarResizerEl.classList.add("resizing");
  document.body.style.cursor =
    state.settings.layoutMode === "horizontal-top" || state.settings.layoutMode === "horizontal-bottom"
      ? "row-resize"
      : "col-resize";

  const mode = state.settings.layoutMode || "vertical-left";
  const isHorizontal = mode === "horizontal-top" || mode === "horizontal-bottom";

  let liveWidth = state.settings.sidebarWidth;
  let liveIcon = state.settings.iconSize || 42;
  let snappedMini = state.settings.miniMode;

  // Hide child webview briefly during drag so mousemove never gets trapped by WebView2 HWND
  void setOverlayOpen(true);

  const onMove = (ev: MouseEvent) => {
    if (isHorizontal) {
      const tbH = state.settings.customTitlebar ? 36 : 0;
      const barH =
        mode === "horizontal-top"
          ? ev.clientY - tbH
          : window.innerHeight - ev.clientY;
      const rawIcon = Math.max(24, Math.min(64, Math.round(barH - 18)));
      snappedMini = rawIcon <= 28;
      liveIcon = snappedMini ? 28 : rawIcon;

      document.documentElement.dataset.mini = snappedMini ? "true" : "false";
      if (snappedMini) {
        document.documentElement.style.removeProperty("--icon-size");
      } else {
        document.documentElement.style.setProperty("--icon-size", `${liveIcon}px`);
      }
      setIconSizeEl.value = String(liveIcon);
      iconSizeValEl.textContent = `${liveIcon}px`;
    } else {
      const rawW =
        mode === "vertical-left"
          ? ev.clientX
          : window.innerWidth - ev.clientX;
      const clampedW = Math.max(40, Math.min(110, Math.round(rawW)));
      snappedMini = clampedW <= 48;
      liveWidth = snappedMini ? 44 : clampedW;
      // Scale icons proportionally as the sidebar stretches!
      liveIcon = snappedMini ? 28 : Math.max(28, Math.min(64, Math.round(clampedW - 20)));

      document.documentElement.dataset.mini = snappedMini ? "true" : "false";
      if (snappedMini) {
        document.documentElement.style.removeProperty("--sidebar-width");
        document.documentElement.style.removeProperty("--icon-size");
      } else {
        document.documentElement.style.setProperty("--sidebar-width", `${liveWidth}px`);
        document.documentElement.style.setProperty("--icon-size", `${liveIcon}px`);
      }
      setSidebarWidthEl.value = String(liveWidth);
      sidebarWidthValEl.textContent = `${liveWidth}px`;
      setIconSizeEl.value = String(liveIcon);
      iconSizeValEl.textContent = `${liveIcon}px`;
    }
  };

  const onUp = async () => {
    sidebarResizerEl.classList.remove("resizing");
    document.body.style.cursor = "";
    window.removeEventListener("mousemove", onMove);
    window.removeEventListener("mouseup", onUp);

    if (isHorizontal) {
      await saveSettingsPatch({ miniMode: snappedMini, iconSize: liveIcon });
    } else {
      await saveSettingsPatch({
        miniMode: snappedMini,
        sidebarWidth: liveWidth,
        iconSize: liveIcon,
      });
    }
    await setOverlayOpen(false);
  };

  window.addEventListener("mousemove", onMove);
  window.addEventListener("mouseup", onUp);
});

// v1.3: Draggable Split-View Resize Gutter (double-click resets to 50/50)
splitResizerEl.addEventListener("dblclick", async () => {
  document.documentElement.style.setProperty("--split-ratio", "50%");
  state = await invoke<AppStateSnapshot>("set_split_ratio", { ratio: 0.5 });
});

splitResizerEl.addEventListener("mousedown", (e) => {
  e.preventDefault();
  const stageEl = document.getElementById("stage")!;
  const rect = stageEl.getBoundingClientRect();
  if (rect.width <= 10) return;

  splitResizerEl.classList.add("dragging");
  document.body.style.cursor = "col-resize";
  let liveRatio = state.settings.splitRatio || 0.5;
  void setOverlayOpen(true);

  const onMove = (ev: MouseEvent) => {
    const raw = (ev.clientX - rect.left) / rect.width;
    liveRatio = Math.max(0.2, Math.min(0.8, Math.round(raw * 200) / 200));
    document.documentElement.style.setProperty("--split-ratio", `${(liveRatio * 100).toFixed(2)}%`);
  };

  const onUp = async () => {
    splitResizerEl.classList.remove("dragging");
    document.body.style.cursor = "";
    window.removeEventListener("mousemove", onMove);
    window.removeEventListener("mouseup", onUp);
    state = await invoke<AppStateSnapshot>("set_split_ratio", { ratio: liveRatio });
    await setOverlayOpen(false);
  };

  window.addEventListener("mousemove", onMove);
  window.addEventListener("mouseup", onUp);
});

// Ctrl+K Quick Switcher
interface QuickItem {
  label: string;
  sub: string;
  run: () => void | Promise<void>;
}

function renderQuickResults(query = "") {
  const q = query.trim().toLowerCase();
  const items: QuickItem[] = [
    ...state.services.map((s) => ({
      label: `${s.emojiTag ? `${s.emojiTag} ` : ""}${s.name}`,
      sub: state.sleepingIds.includes(s.id) ? "Wake sleeping service" : "Switch to service",
      run: () => switchService(s.id),
    })),
    {
      label: "Add a Service…",
      sub: "Ctrl+N",
      run: () => openAddModal(),
    },
    {
      label: state.settings.miniMode ? "Exit Mini Mode" : "Enable Mini Mode",
      sub: "Appearance",
      run: async () => {
        await saveSettingsPatch({ miniMode: !state.settings.miniMode });
        await closeAllOverlays();
      },
    },
    {
      label: state.settings.globalMute ? "Disable Do Not Disturb" : "Enable Do Not Disturb",
      sub: "Notifications",
      run: async () => {
        await saveSettingsPatch({ globalMute: !state.settings.globalMute });
        await closeAllOverlays();
      },
    },
    {
      label: "Open Settings",
      sub: "Ctrl+,",
      run: () => openSettingsModal(),
    },
  ].filter((it) => !q || it.label.toLowerCase().includes(q) || it.sub.toLowerCase().includes(q));

  quickResultsEl.innerHTML = "";
  items.forEach((it, idx) => {
    const row = document.createElement("button");
    row.className = "quick-row" + (idx === 0 ? " selected" : "");
    row.innerHTML = `<span>${escapeHtml(it.label)}</span><span class="quick-row-sub">${escapeHtml(it.sub)}</span>`;
    row.addEventListener("click", () => void it.run());
    quickResultsEl.appendChild(row);
  });
}

async function openQuickSwitcher() {
  await closeAllOverlays();
  quickInputEl.value = "";
  renderQuickResults("");
  modalQuickEl.classList.remove("hidden");
  await setOverlayOpen(true);
  quickInputEl.focus();
}

quickInputEl.addEventListener("input", () => renderQuickResults(quickInputEl.value));
quickInputEl.addEventListener("keydown", (e) => {
  if (e.key === "Enter") {
    e.preventDefault();
    const first = quickResultsEl.querySelector<HTMLButtonElement>(".quick-row");
    first?.click();
  }
});

function handleShortcutAction(action: string) {
  if (action.startsWith("switch:")) {
    const idx = Number(action.slice(7));
    if (state.services[idx]) void switchService(state.services[idx].id);
  } else if (action === "quick-switcher") {
    void openQuickSwitcher();
  } else if (action === "reload") {
    void reloadService();
  } else if (action === "add") {
    void openAddModal();
  } else if (action === "settings") {
    void openSettingsModal();
  } else if (action === "next-unread") {
    void invoke<AppStateSnapshot | null>("jump_next_unread").then((snap) => {
      if (snap) {
        state = snap;
        renderSidebar();
      }
    });
  } else if (action === "zoom:in") {
    void adjustActiveZoom(0.1);
  } else if (action === "zoom:out") {
    void adjustActiveZoom(-0.1);
  } else if (action === "zoom:reset") {
    void adjustActiveZoom("reset");
  }
}

window.addEventListener("keydown", (e) => {
  if (e.key === "Escape" && anyOverlayOpen()) {
    void closeAllOverlays();
    return;
  }

  if (e.ctrlKey && !e.shiftKey && !e.altKey) {
    const num = Number(e.key);
    if (num >= 1 && num <= 9) {
      e.preventDefault();
      handleShortcutAction(`switch:${num - 1}`);
    } else if (e.key.toLowerCase() === "k") {
      e.preventDefault();
      handleShortcutAction("quick-switcher");
    } else if (e.key.toLowerCase() === "r") {
      e.preventDefault();
      handleShortcutAction("reload");
    } else if (e.key.toLowerCase() === "n") {
      e.preventDefault();
      handleShortcutAction("add");
    } else if (e.key.toLowerCase() === "u") {
      e.preventDefault();
      handleShortcutAction("next-unread");
    } else if (e.key === ",") {
      e.preventDefault();
      handleShortcutAction("settings");
    }
  }
});

function playSplashOnce() {
  splashScreenEl.classList.add("hidden");
  // Force reflow so the CSS animation restarts cleanly on manual preview
  void splashScreenEl.offsetWidth;
  splashScreenEl.classList.remove("hidden");
  setTimeout(() => splashScreenEl.classList.add("hidden"), 1180);
}

async function init() {
  if (new URLSearchParams(window.location.search).get("mode") === "island") {
    await initIslandOverlayMode(
      () => state,
      (s) => {
        state = s;
      },
      applyChromeSettings,
      isPausedNow,
      glyphFor
    );
    return;
  }

  renderQuickPicks();
  state = await invoke<AppStateSnapshot>("get_state");
  renderSidebar();

  // Play Neon Splash for ~1.15s on first launch only (can be replayed anytime via Preview in Appearance)
  if (state.settings.showSplash !== false && !state.settings.splashShownOnce) {
    playSplashOnce();
    void saveSettingsPatch({ splashShownOnce: true });
  }

  if (!state.settings.quickStartDismissed) {
    setTimeout(async () => {
      if (!anyOverlayOpen()) {
        modalQuickStartEl.classList.remove("hidden");
        await setOverlayOpen(true);
      }
    }, 1250);
  }

  // Live RAM stats refresh every 15s (zero polling spam)
  void refreshRamStats();
  setInterval(() => void refreshRamStats(), 15000);

  // Listen for actions dispatched from the transparent Dynamic Notch overlay window.
  await listen<string>("trelli://island-action", (event) => {
    const act = event.payload;
    if (act === "add") {
      void openAddModal();
    } else if (act === "settings") {
      void openSettingsModal();
    } else if (act === "toggle-mode") {
      const nextMode: UiMode = state.settings.uiMode === "light" ? "dark" : "light";
      void saveSettingsPatch({ uiMode: nextMode });
    } else if (act === "toggle-dnd") {
      void saveSettingsPatch({ globalMute: !state.settings.globalMute });
    }
  });

  // Listen for native WebView2 accelerator shortcuts from focused child services.
  await listen<string>("trelli://shortcut", (event) => {
    handleShortcutAction(event.payload);
  });

  // Live state sync for tray menu toggles & event-driven unread badge updates.
  await listen<AppStateSnapshot>("trelli://state-sync", (event) => {
    state = event.payload;
    renderSidebar();
    if (!modalSettingsEl.classList.contains("hidden")) {
      renderSettingsModal();
    }
  });

  // Play notification sound when an unmuted service's unread count increases.
  await listen<string>("trelli://play-sound", (event) => {
    void playNotificationSound(event.payload, state.settings.preferredSpeakerId);
  });

  // Live Address Bar URL sync when navigating inside a service webview.
  await listen<{ id: string; url: string }>("trelli://service-url", (event) => {
    if (event.payload.id === state.activeServiceId) {
      addrUrlEl.value = event.payload.url;
    }
  });

  // Track per-origin WebView2 permission requests for the Privacy & Permissions panel.
  await listen<{ serviceId: string; origin: string; kind: string; decision: string }>(
    "trelli://permission-request",
    (event) => {
      const { serviceId, origin, kind, decision } = event.payload;
      const list = recentPermOrigins.get(serviceId) ?? [];
      const filtered = list.filter((r) => !(r.origin === origin && r.kind === kind));
      filtered.unshift({ origin, kind, decision });
      recentPermOrigins.set(serviceId, filtered.slice(0, 16));
      if (editingServiceId === serviceId && !modalServiceEl.classList.contains("hidden")) {
        renderOriginGrants(serviceId);
      }
    }
  );

  // Confirm quit dialog trigger from Rust when Confirm on Quit is enabled.
  await listen("trelli://confirm-quit", async () => {
    await closeAllOverlays();
    modalQuitEl.classList.remove("hidden");
    await setOverlayOpen(true);
  });
}

void init();
