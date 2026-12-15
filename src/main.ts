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
  RamStats,
  ServiceInstance,
  ThemeId,
  TileShape,
  TrayIconStyle,
  UiFont,
  UiMode,
} from "./types";

let state: AppStateSnapshot = {
  services: [],
  activeServiceId: null,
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
    notificationSound: "glass-drop",
    preferredMicId: null,
    preferredCamId: null,
    preferredSpeakerId: null,
    showShortcutHints: true,
    confirmBeforeRemove: true,
  },
  dataDir: "",
  version: "1.0.0",
  blockedRequests: 0,
  unreadCounts: {},
  sleepingIds: [],
  inQuietHours: false,
};

let editingServiceId: string | null = null;
let editingColor = COLOR_SWATCHES[0];
let editingEmoji: string | null = null;
let editingZoom = 1.0;
let editingDarkMode: DarkModePolicy = "native-dark";
let draggedServiceId: string | null = null;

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
const svcEditMutedEl = document.getElementById("svc-edit-muted") as HTMLInputElement;
const svcEditQuietEl = document.getElementById("svc-edit-quiet") as HTMLInputElement;
const svcEditSleepEl = document.getElementById("svc-edit-sleep") as HTMLSelectElement;
const svcEditGroupEl = document.getElementById("svc-edit-group") as HTMLInputElement;
const svcEditDividerEl = document.getElementById("svc-edit-divider") as HTMLInputElement;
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
const islandGripEl = document.getElementById("island-grip")!;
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
const setHorizLabelsEl = document.getElementById("set-horiz-labels") as HTMLInputElement;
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
  document.documentElement.dataset.mini = state.settings.miniMode ? "true" : "false";
  document.documentElement.dataset.expandedSidebar = state.settings.expandedSidebar ? "true" : "false";
  document.documentElement.dataset.simpleSettings = state.settings.simpleSettings ? "true" : "false";
  document.documentElement.dataset.tileShape = state.settings.tileShape || "squircle";
  document.documentElement.dataset.glassBlur = state.settings.glassBlur || "full";
  document.documentElement.dataset.activeGlow = state.settings.showActiveGlow === false ? "false" : "true";
  document.documentElement.dataset.horizLabels = state.settings.showHorizontalLabels ? "true" : "false";
  document.documentElement.style.setProperty("--icon-gap", `${state.settings.iconGap || 9}px`);
  const islandPct = state.settings.islandOffsetPct ?? 50;
  document.documentElement.style.setProperty("--island-offset", `${Math.max(0, Math.min(72, islandPct * 0.72))}%`);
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
}

function isPausedNow(): boolean {
  const until = state.settings.pauseUntilEpoch;
  return typeof until === "number" && until > Math.floor(Date.now() / 1000);
}

function renderSidebar() {
  applyChromeSettings();
  serviceListEl.innerHTML = "";

  const silenced = state.settings.globalMute || isPausedNow();
  btnDndEl.classList.toggle("dnd-active", silenced);
  btnDndEl.title = state.settings.globalMute
    ? "Do Not Disturb ON (click to unmute)"
    : isPausedNow()
      ? "Notifications paused for 1h (click to toggle DND)"
      : "Notifications active (click to toggle DND)";

  state.services.forEach((svc, idx) => {
    const isSleeping = state.sleepingIds.includes(svc.id);
    const btn = document.createElement("button");
    btn.className =
      "service-item" +
      (svc.id === state.activeServiceId ? " active" : "") +
      (isSleeping ? " sleeping" : "");
    btn.style.setProperty("--svc-color", svc.iconColor);
    btn.draggable = true;
    btn.dataset.id = svc.id;

    const hint = state.settings.showShortcutHints && idx < 9 ? ` (Ctrl+${idx + 1})` : "";
    const statusTag = isSleeping ? " [Sleeping — click to wake]" : svc.muted ? " [Muted]" : "";
    btn.title = `${svc.name}${statusTag}${hint}`;

    const unread = state.unreadCounts[svc.id] || 0;
    const isMutedEffective =
      svc.muted || silenced || (state.inQuietHours && svc.muteDuringQuietHours);
    const unreadHtml =
      unread > 0
        ? `<span class="unread-badge${isMutedEffective ? " muted" : ""}">${unread > 99 ? "99+" : unread}</span>`
        : "";
    const sleepHtml = isSleeping ? `<span class="sleep-pill">🌙</span>` : "";
    const badgeHtml = svc.emojiTag ? `<span class="emoji-badge">${svc.emojiTag}</span>` : "";
    const audioMuteHtml = svc.audioMuted ? `<span class="audio-mute-pill" title="Tab audio muted">🔇</span>` : "";
    const labelHtml = `<span class="service-pill-label">${svc.name}</span>`;
    btn.innerHTML = `${glyphFor(svc.catalogId, svc.iconLabel, svc.iconColor)}${labelHtml}${unreadHtml}${sleepHtml}${badgeHtml}${audioMuteHtml}`;

    btn.addEventListener("click", () => {
      void switchService(svc.id);
    });

    // Middle-click puts an active service to sleep to reclaim RAM immediately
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

    btn.addEventListener("dragstart", (e) => {
      draggedServiceId = svc.id;
      btn.classList.add("dragging");
      e.dataTransfer?.setData("text/plain", svc.id);
    });

    btn.addEventListener("dragend", () => {
      draggedServiceId = null;
      btn.classList.remove("dragging");
      serviceListEl.querySelectorAll(".drag-over").forEach((el) => el.classList.remove("drag-over"));
    });

    btn.addEventListener("dragover", (e) => {
      e.preventDefault();
      if (draggedServiceId && draggedServiceId !== svc.id) {
        btn.classList.add("drag-over");
      }
    });

    btn.addEventListener("dragleave", () => {
      btn.classList.remove("drag-over");
    });

    btn.addEventListener("drop", async (e) => {
      e.preventDefault();
      btn.classList.remove("drag-over");
      if (!draggedServiceId || draggedServiceId === svc.id) return;

      const ids = state.services.map((s) => s.id);
      const fromIdx = ids.indexOf(draggedServiceId);
      const toIdx = ids.indexOf(svc.id);
      if (fromIdx === -1 || toIdx === -1) return;

      ids.splice(fromIdx, 1);
      ids.splice(toIdx, 0, draggedServiceId);

      state = await invoke<AppStateSnapshot>("reorder_services", { orderedIds: ids });
      renderSidebar();
    });

    serviceListEl.appendChild(btn);

    // Visual divider: manual dividerAfter OR automatic divider when group changes
    const nextSvc = state.services[idx + 1];
    const groupChanged =
      nextSvc && (svc.group || "") !== (nextSvc.group || "") && (svc.group || nextSvc.group);
    if (svc.dividerAfter || groupChanged) {
      const div = document.createElement("div");
      div.className = "rail-divider";
      serviceListEl.appendChild(div);
    }
  });

  emptyStateEl.classList.toggle("hidden", state.services.length > 0);
}

function renderQuickPicks() {
  quickPicksEl.innerHTML = "";
  SERVICE_CATALOG.filter((s) => s.featured).forEach((svc) => {
    const btn = document.createElement("button");
    btn.className = "quick-pick-btn";
    btn.innerHTML = `<span class="dot" style="background:${svc.color}"></span><span>+ ${svc.name}</span>`;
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
        <div class="catalog-icon" style="--svc-color:${svc.color}">
          ${renderServiceGlyph(svc.id, svc.short)}
        </div>
        <div class="catalog-meta">
          <div class="catalog-name">${svc.name}</div>
          ${subText ? `<div class="catalog-sub ${count > 0 ? "added" : ""}">${subText}</div>` : ""}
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

function renderServiceEditorPreview(svc: ServiceInstance) {
  svcPreviewTileEl.style.setProperty("--svc-color", editingColor);
  const badgeHtml = editingEmoji ? `<span class="emoji-badge">${editingEmoji}</span>` : "";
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
  svcEditMutedEl.checked = Boolean(svc.muted);
  svcEditQuietEl.checked = Boolean(svc.muteDuringQuietHours);
  svcEditSleepEl.value = String(svc.autoSleepMinutes || 0);
  svcEditGroupEl.value = svc.group ?? "";
  svcEditDividerEl.checked = Boolean(svc.dividerAfter);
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
  svcModalStatusEl.innerHTML = `<span class="status-dot"></span><span>Running · ${host}</span>`;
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
  setNotifSoundEl.value = state.settings.notificationSound || "glass-drop";
  setDownloadDirEl.value = state.settings.downloadDir ?? "";
  setUiFontEl.value = state.settings.uiFont || "theme-default";
  renderLinkRulesList();
  setSettingsModeEl.querySelectorAll("button").forEach((b) => {
    b.classList.toggle("active", (b.dataset.simple === "true") === Boolean(state.settings.simpleSettings));
  });
  setUiModeEl.querySelectorAll("button").forEach((b) => {
    b.classList.toggle("active", b.dataset.mode === (state.settings.uiMode || "dark"));
  });
  setActiveGlowEl.checked = state.settings.showActiveGlow !== false;
  setHorizLabelsEl.checked = Boolean(state.settings.showHorizontalLabels);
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
          <div class="catalog-icon" style="--svc-color:${svc.iconColor}">
            ${renderServiceGlyph(svc.catalogId, svc.iconLabel)}
          </div>
          <div style="min-width:0">
            <div class="catalog-name">${svc.emojiTag ? `${svc.emojiTag} ` : ""}${svc.name}</div>
            <div class="settings-svc-url">${isSleeping ? "🌙 Sleeping · " : ""}${svc.url}</div>
          </div>
        </div>
        <div class="svc-row-badges">
          ${svc.group ? `<span class="group-pill-inline">${svc.group}</span>` : ""}
          ${unread > 0 ? `<button class="unread-pill-inline" data-mark-read="${svc.id}" title="Click to mark as read">${unread} unread ×</button>` : ""}
          <button class="ghost-btn" data-customize="${svc.id}">Customize</button>
        </div>
      `;
      row.querySelector(`[data-customize="${svc.id}"]`)!.addEventListener("click", () => {
        void openServiceSettingsModal(svc.id);
      });
      const markBtn = row.querySelector(`[data-mark-read="${svc.id}"]`);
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
  onClick?: () => void | Promise<void>;
}

async function showContextMenu(items: MenuEntry[], x: number, y: number) {
  contextMenuEl.innerHTML = "";
  for (const item of items) {
    if (item.sep) {
      const sep = document.createElement("div");
      sep.className = "context-sep";
      contextMenuEl.appendChild(sep);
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
    contextMenuEl.appendChild(btn);
  }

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
  const entries: MenuEntry[] = [
    ...(unread > 0
      ? [
          {
            label: `Mark as read (${unread})`,
            onClick: async () => {
              await closeAllOverlays();
              await invoke("mark_service_read", { id: svc.id });
            },
          },
        ]
      : [
          {
            label: "Mark as read",
            onClick: async () => {
              await closeAllOverlays();
              await invoke("mark_service_read", { id: svc.id });
            },
          },
        ]),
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
      label: svc.audioMuted ? "Unmute tab audio" : "Mute tab audio",
      onClick: async () => {
        await closeAllOverlays();
        state = await invoke<AppStateSnapshot>("toggle_service_audio_mute", { id: svc.id });
        renderSidebar();
      },
    },
    {
      label: "Customize name, tag & color…",
      onClick: () => openServiceSettingsModal(svc.id),
    },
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
    {
      label: "Refresh service",
      onClick: async () => {
        await closeAllOverlays();
        await reloadService(svc.id);
      },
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

async function openWorkspaceContextMenu(x: number, y: number) {
  const activeSvc = state.services.find((s) => s.id === state.activeServiceId);
  const hasInactiveAwake = state.services.some(
    (s) => s.id !== state.activeServiceId && !state.sleepingIds.includes(s.id)
  );

  const entries: MenuEntry[] = [
    { label: "Add a service…", onClick: () => openAddModal() },
  ];

  if (activeSvc) {
    entries.push({
      label: activeSvc.dividerAfter
        ? `Remove divider after ${activeSvc.name}`
        : `Add divider after ${activeSvc.name}`,
      onClick: async () => {
        state = await invoke<AppStateSnapshot>("update_service", {
          payload: {
            id: activeSvc.id,
            name: activeSvc.name,
            iconColor: activeSvc.iconColor,
            emojiTag: activeSvc.emojiTag ?? null,
            zoomFactor: activeSvc.zoomFactor,
            darkMode: activeSvc.darkMode,
            muted: activeSvc.muted,
            muteDuringQuietHours: activeSvc.muteDuringQuietHours,
            autoSleepMinutes: activeSvc.autoSleepMinutes ?? 0,
            group: activeSvc.group ?? null,
            dividerAfter: !activeSvc.dividerAfter,
          },
        });
        await closeAllOverlays();
        renderSidebar();
      },
    });
  }

  entries.push({
    label: "Manage groups & services…",
    onClick: () => openSettingsModal("services"),
  });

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

  entries.push({ sep: true });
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
    alert(`Failed to add service: ${String(err)}`);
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
    !confirm(`Remove "${svc?.name ?? "this service"}" and its isolated local profile?`)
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
    ramPillTextEl.textContent = `${Math.round(stats.totalPrivateMb)} MB`;
    btnRamStatsEl.classList.remove("ram-ok", "ram-warn", "ram-high");
    btnRamStatsEl.classList.add(`ram-${stats.level}`);
    ramTotalValEl.textContent = `${stats.totalPrivateMb.toFixed(0)} MiB`;
    ramShellValEl.textContent = `${stats.rootPrivateMb.toFixed(1)} MiB · ${stats.processCount} procs`;

    ramServiceListEl.innerHTML = "";
    for (const svc of state.services) {
      const sleeping = state.sleepingIds.includes(svc.id);
      const row = document.createElement("div");
      row.className = "settings-svc-row";
      row.innerHTML = `
        <div class="settings-svc-left">
          <div class="catalog-icon" style="--svc-color:${svc.iconColor}">
            ${glyphFor(svc.catalogId, svc.iconLabel, svc.iconColor)}
          </div>
          <div>
            <div class="catalog-name">${svc.name}</div>
            <div class="settings-svc-url">${sleeping ? "🌙 Sleeping (0 MiB)" : "● Active WebView2"}</div>
          </div>
        </div>
        <button class="ghost-btn">${sleeping ? "Wake" : "Sleep"}</button>
      `;
      row.querySelector("button")!.addEventListener("click", async () => {
        if (sleeping) {
          await wakeServiceBackground(svc.id);
        } else {
          await sleepService(svc.id);
        }
        setTimeout(() => void refreshRamStats(), 400);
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
  void saveSettingsPatch({
    expandedSidebar: setExpandedSidebarEl.checked,
    miniMode: setExpandedSidebarEl.checked ? false : state.settings.miniMode,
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
        <div class="catalog-name">${rule.pattern}</div>
        <div class="settings-svc-url">${desc}</div>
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

// ===== Audio & Video Hardware Enumeration + Live Mic / Camera Tests =====
let micTestStream: MediaStream | null = null;
let micTestCtx: AudioContext | null = null;
let micTestRaf = 0;
let camTestStream: MediaStream | null = null;

function stopMediaTests() {
  if (micTestRaf) {
    cancelAnimationFrame(micTestRaf);
    micTestRaf = 0;
  }
  if (micTestStream) {
    micTestStream.getTracks().forEach((t) => t.stop());
    micTestStream = null;
  }
  if (micTestCtx) {
    void micTestCtx.close().catch(() => {});
    micTestCtx = null;
  }
  micMeterWrapEl.classList.add("hidden");
  micMeterFillEl.style.width = "0%";
  btnTestMicEl.textContent = "Test Mic";

  if (camTestStream) {
    camTestStream.getTracks().forEach((t) => t.stop());
    camTestStream = null;
  }
  camPreviewVideoEl.srcObject = null;
  camPreviewVideoEl.classList.add("hidden");
  btnTestCamEl.textContent = "Test Camera";
}

async function populateMediaDevices(requestPermission = false) {
  if (!navigator.mediaDevices?.enumerateDevices) return;
  if (requestPermission) {
    try {
      const s = await navigator.mediaDevices.getUserMedia({ audio: true });
      s.getTracks().forEach((t) => t.stop());
    } catch {
      // user may have no mic or denied permission
    }
  }

  try {
    const devices = await navigator.mediaDevices.enumerateDevices();
    const fillSelect = (
      sel: HTMLSelectElement,
      kind: MediaDeviceKind,
      defaultLabel: string,
      savedId: string | null | undefined
    ) => {
      sel.innerHTML = "";
      const defOpt = document.createElement("option");
      defOpt.value = "";
      defOpt.textContent = defaultLabel;
      sel.appendChild(defOpt);

      let idx = 1;
      for (const d of devices) {
        if (d.kind !== kind || !d.deviceId || d.deviceId === "default" || d.deviceId === "communications") {
          continue;
        }
        const opt = document.createElement("option");
        opt.value = d.deviceId;
        opt.textContent = d.label || `${defaultLabel.replace("System Default ", "")} ${idx++}`;
        sel.appendChild(opt);
      }
      sel.value = savedId || "";
    };

    fillSelect(setMicDeviceEl, "audioinput", "System Default Microphone", state.settings.preferredMicId);
    fillSelect(setCamDeviceEl, "videoinput", "System Default Camera", state.settings.preferredCamId);
    fillSelect(setSpeakerDeviceEl, "audiooutput", "System Default Speaker", state.settings.preferredSpeakerId);
  } catch {
    // ignore enumeration error
  }
}

document.getElementById("btn-refresh-devices")!.addEventListener("click", () => {
  void populateMediaDevices(true);
});
setMicDeviceEl.addEventListener("change", () => {
  void saveSettingsPatch({ preferredMicId: setMicDeviceEl.value || null });
});
setCamDeviceEl.addEventListener("change", () => {
  void saveSettingsPatch({ preferredCamId: setCamDeviceEl.value || null });
});
setSpeakerDeviceEl.addEventListener("change", () => {
  void saveSettingsPatch({ preferredSpeakerId: setSpeakerDeviceEl.value || null });
});

btnTestMicEl.addEventListener("click", async () => {
  if (micTestStream) {
    stopMediaTests();
    return;
  }
  try {
    const micId = setMicDeviceEl.value;
    micTestStream = await navigator.mediaDevices.getUserMedia({
      audio: micId ? { deviceId: { exact: micId } } : true,
    });
    void populateMediaDevices(false);
    const AudioCtx = window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
    micTestCtx = new AudioCtx();
    const src = micTestCtx.createMediaStreamSource(micTestStream);
    const analyser = micTestCtx.createAnalyser();
    analyser.fftSize = 256;
    src.connect(analyser);
    const data = new Uint8Array(analyser.frequencyBinCount);

    micMeterWrapEl.classList.remove("hidden");
    btnTestMicEl.textContent = "Stop Mic";

    const tick = () => {
      if (!micTestStream) return;
      analyser.getByteTimeDomainData(data);
      let peak = 0;
      for (let i = 0; i < data.length; i++) {
        const amp = Math.abs(data[i] - 128) / 128;
        if (amp > peak) peak = amp;
      }
      micMeterFillEl.style.width = `${Math.min(100, Math.round(peak * 220))}%`;
      micTestRaf = requestAnimationFrame(tick);
    };
    tick();
  } catch (err) {
    alert(`Could not access microphone: ${String(err)}`);
    stopMediaTests();
  }
});

btnTestCamEl.addEventListener("click", async () => {
  if (camTestStream) {
    stopMediaTests();
    return;
  }
  try {
    const camId = setCamDeviceEl.value;
    camTestStream = await navigator.mediaDevices.getUserMedia({
      video: camId ? { deviceId: { exact: camId } } : true,
    });
    void populateMediaDevices(false);
    camPreviewVideoEl.srcObject = camTestStream;
    camPreviewVideoEl.classList.remove("hidden");
    btnTestCamEl.textContent = "Stop Camera";
  } catch (err) {
    alert(`Could not access camera: ${String(err)}`);
    stopMediaTests();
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
    alert(`Could not open folder picker: ${String(err)}`);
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

// Drag Dynamic Island pill anywhere horizontally along the top edge
islandGripEl.addEventListener("mousedown", (e) => {
  e.preventDefault();
  let pct = state.settings.islandOffsetPct ?? 50;
  const onMove = (ev: MouseEvent) => {
    pct = Math.max(0, Math.min(100, Math.round((ev.clientX / window.innerWidth) * 100)));
    document.documentElement.style.setProperty("--island-offset", `${Math.max(0, Math.min(72, pct * 0.72))}%`);
  };
  const onUp = () => {
    window.removeEventListener("mousemove", onMove);
    window.removeEventListener("mouseup", onUp);
    void saveSettingsPatch({ islandOffsetPct: pct });
  };
  window.addEventListener("mousemove", onMove);
  window.addEventListener("mouseup", onUp);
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
    alert(String(err));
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
      muted: svcEditMutedEl.checked,
      muteDuringQuietHours: svcEditQuietEl.checked,
      autoSleepMinutes: Number(svcEditSleepEl.value) || 0,
      group: svcEditGroupEl.value.trim() || null,
      dividerAfter: svcEditDividerEl.checked,
    },
  });
  await closeAllOverlays();
  renderSidebar();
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
    alert(String(err));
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
  void saveSettingsPatch({ miniMode: setMiniModeEl.checked });
});
setActiveGlowEl.addEventListener("change", () => {
  void saveSettingsPatch({ showActiveGlow: setActiveGlowEl.checked });
});
setHorizLabelsEl.addEventListener("change", () => {
  void saveSettingsPatch({ showHorizontalLabels: setHorizLabelsEl.checked });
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
    alert("Backup restored successfully!");
  } catch (err) {
    alert(`Restore failed: ${String(err)}`);
  }
});

// About & Live GitHub Update Checker
let latestReleaseUrl = "https://github.com/theblaydrunner/trelli/releases/latest";

document.getElementById("btn-check-updates")!.addEventListener("click", async () => {
  updateStatusEl.textContent = "Checking GitHub Releases…";
  btnOpenReleasesEl.classList.add("hidden");
  try {
    const res = await fetch("https://api.github.com/repos/theblaydrunner/trelli/releases/latest", {
      headers: { Accept: "application/vnd.github+json" },
    });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const data = (await res.json()) as { tag_name?: string; html_url?: string };
    const latestTag = (data.tag_name ?? "").replace(/^v/i, "");
    latestReleaseUrl = data.html_url || latestReleaseUrl;

    if (latestTag && latestTag !== state.version) {
      updateStatusEl.textContent = `New update available: v${latestTag} (you have v${state.version}).`;
      btnOpenReleasesEl.classList.remove("hidden");
    } else {
      updateStatusEl.textContent = `You're up to date (v${state.version}).`;
    }
  } catch (err) {
    updateStatusEl.textContent = `Could not check for updates: ${String(err)}`;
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
    row.innerHTML = `<span>${it.label}</span><span class="quick-row-sub">${it.sub}</span>`;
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

async function initIslandOverlayMode() {
  document.documentElement.dataset.windowMode = "island";
  const islandRoot = document.getElementById("island-root")!;
  const islandList = document.getElementById("island-service-list")!;
  const islandGrip = document.getElementById("island-win-grip")!;
  const btnDnd = document.getElementById("island-btn-dnd")!;
  islandRoot.classList.remove("hidden");

  const renderIsland = () => {
    applyChromeSettings();
    btnDnd.classList.toggle("dnd-active", state.settings.globalMute || isPausedNow());
    islandList.innerHTML = "";
    state.services.forEach((svc, idx) => {
      const btn = document.createElement("button");
      const isSleeping = state.sleepingIds.includes(svc.id);
      const isActive = svc.id === state.activeServiceId && !isSleeping;
      btn.className = `service-item${isActive ? " active" : ""}${isSleeping ? " sleeping" : ""}`;
      btn.style.setProperty("--svc-color", svc.iconColor);
      btn.title = `${svc.name}${isSleeping ? " (Sleeping — click to wake)" : " (Middle-click to sleep)"}`;

      const unread = state.unreadCounts[svc.id] || 0;
      const badgeHtml =
        unread > 0
          ? `<span class="unread-badge${svc.muted ? " muted" : ""}">${unread > 99 ? "99+" : unread}</span>`
          : "";
      const sleepHtml = isSleeping ? `<span class="sleep-pill">🌙</span>` : "";
      btn.innerHTML = `${glyphFor(svc.catalogId, svc.iconLabel, svc.iconColor)}${badgeHtml}${sleepHtml}`;

      btn.addEventListener("click", () => {
        void invoke("switch_service", { id: svc.id });
      });
      btn.addEventListener("auxclick", (ev) => {
        if (ev.button === 1) {
          ev.preventDefault();
          void invoke("sleep_service", { id: svc.id });
        }
      });
      islandList.appendChild(btn);

      const next = state.services[idx + 1];
      if (next && (svc.dividerAfter || (svc.group && next.group && svc.group !== next.group))) {
        const sep = document.createElement("div");
        sep.className = "island-sep";
        islandList.appendChild(sep);
      }
    });
  };

  // Smooth horizontal drag of the transparent Dynamic Notch across the top of the webpage
  islandGrip.addEventListener("mousedown", (e) => {
    e.preventDefault();
    const startScreenX = e.screenX;
    const startPct = state.settings.islandOffsetPct ?? 50;
    let currentPct = startPct;

    const onMove = (ev: MouseEvent) => {
      const dx = ev.screenX - startScreenX;
      // Scale drag sensitivity gently across typical desktop window widths (~1000px travel)
      currentPct = Math.max(0, Math.min(100, Math.round(startPct + (dx / 9.5))));
      void invoke("set_island_offset", { offsetPct: currentPct, persist: false });
    };
    const onUp = () => {
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", onUp);
      state.settings.islandOffsetPct = currentPct;
      void invoke("set_island_offset", { offsetPct: currentPct, persist: true });
    };
    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", onUp);
  });

  document.getElementById("island-btn-add")!.addEventListener("click", () => {
    void invoke("island_action", { action: "add" });
  });
  document.getElementById("island-btn-reload")!.addEventListener("click", () => {
    void invoke("reload_service", { id: null });
  });
  document.getElementById("island-btn-mode")!.addEventListener("click", () => {
    void invoke("island_action", { action: "toggle-mode" });
  });
  btnDnd.addEventListener("click", () => {
    void invoke("island_action", { action: "toggle-dnd" });
  });
  document.getElementById("island-btn-settings")!.addEventListener("click", () => {
    void invoke("island_action", { action: "settings" });
  });

  state = await invoke<AppStateSnapshot>("get_state");
  renderIsland();

  await listen<AppStateSnapshot>("trelli://state-sync", (event) => {
    state = event.payload;
    renderIsland();
  });
}

async function init() {
  if (new URLSearchParams(window.location.search).get("mode") === "island") {
    await initIslandOverlayMode();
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

  // Confirm quit dialog trigger from Rust when Confirm on Quit is enabled.
  await listen("trelli://confirm-quit", async () => {
    await closeAllOverlays();
    modalQuitEl.classList.remove("hidden");
    await setOverlayOpen(true);
  });
}

void init();
