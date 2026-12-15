import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { safeCssHexColor } from "./sanitize";
import type { AppStateSnapshot } from "./types";

export async function initIslandOverlayMode(
  getState: () => AppStateSnapshot,
  setState: (s: AppStateSnapshot) => void,
  applyChromeSettings: () => void,
  isPausedNow: () => boolean,
  glyphFor: (catalogId: string, short: string, color: string) => string
) {
  document.documentElement.dataset.windowMode = "island";
  const islandRoot = document.getElementById("island-root")!;
  const islandList = document.getElementById("island-service-list")!;
  const islandGrip = document.getElementById("island-win-grip")!;
  const btnDnd = document.getElementById("island-btn-dnd")!;
  islandRoot.classList.remove("hidden");

  const renderIsland = () => {
    const state = getState();
    applyChromeSettings();
    btnDnd.classList.toggle("dnd-active", state.settings.globalMute || isPausedNow());
    islandList.innerHTML = "";
    const activeWs = state.settings.activeWorkspace;
    const visibleServices = activeWs
      ? state.services.filter((s) => (s.group || "").toLowerCase() === activeWs.toLowerCase())
      : state.services;

    visibleServices.forEach((svc, idx) => {
      const btn = document.createElement("button");
      const isSleeping = state.sleepingIds.includes(svc.id);
      const isActive = svc.id === state.activeServiceId && !isSleeping;
      btn.className = `service-item${isActive ? " active" : ""}${isSleeping ? " sleeping" : ""}`;
      const safeColor = safeCssHexColor(svc.iconColor);
      btn.style.setProperty("--svc-color", safeColor);
      btn.title = `${svc.name}${isSleeping ? " (Sleeping — click to wake)" : " (Middle-click to sleep)"}`;

      const unread = svc.hideBadge ? 0 : state.unreadCounts[svc.id] || 0;
      const badgeHtml =
        unread > 0
          ? `<span class="unread-badge${svc.muted ? " muted" : ""}">${unread > 99 ? "99+" : unread}</span>`
          : "";
      const sleepHtml = isSleeping ? `<span class="sleep-pill">🌙</span>` : "";
      btn.innerHTML = `${glyphFor(svc.catalogId, svc.iconLabel, safeColor)}${badgeHtml}${sleepHtml}`;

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

      const next = visibleServices[idx + 1];
      if (next && (svc.dividerAfter || (svc.group && next.group && svc.group !== next.group))) {
        const sep = document.createElement("div");
        sep.className = "island-sep";
        islandList.appendChild(sep);
      }
    });
  };

  islandGrip.addEventListener("mousedown", (e) => {
    e.preventDefault();
    const startScreenX = e.screenX;
    const startPct = getState().settings.islandOffsetPct ?? 50;
    let currentPct = startPct;

    const onMove = (ev: MouseEvent) => {
      const dx = ev.screenX - startScreenX;
      currentPct = Math.max(0, Math.min(100, Math.round(startPct + dx / 9.5)));
      void invoke("set_island_offset", { offsetPct: currentPct, persist: false });
    };
    const onUp = () => {
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", onUp);
      getState().settings.islandOffsetPct = currentPct;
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

  setState(await invoke<AppStateSnapshot>("get_state"));
  renderIsland();

  await listen<AppStateSnapshot>("trelli://state-sync", (event) => {
    setState(event.payload);
    renderIsland();
  });
}
