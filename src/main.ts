import { invoke } from "@tauri-apps/api/core";
import { STARTER_CATALOG, renderServiceGlyph } from "./services";
import type { AppStateSnapshot, CatalogService } from "./types";

let state: AppStateSnapshot = {
  services: [],
  activeServiceId: null,
  sidebarWidth: 64,
};

let contextTargetId: string | null = null;

const serviceListEl = document.getElementById("service-list")!;
const emptyStateEl = document.getElementById("empty-state")!;
const quickPicksEl = document.getElementById("quick-picks")!;
const modalBackdropEl = document.getElementById("modal-backdrop")!;
const catalogGridEl = document.getElementById("catalog-grid")!;
const searchInputEl = document.getElementById("service-search") as HTMLInputElement;
const customFormEl = document.getElementById("custom-service-form") as HTMLFormElement;
const customNameEl = document.getElementById("custom-name") as HTMLInputElement;
const customUrlEl = document.getElementById("custom-url") as HTMLInputElement;
const contextMenuEl = document.getElementById("context-menu")!;

async function setOverlayOpen(open: boolean) {
  await invoke("set_overlay_open", { open });
}

function renderSidebar() {
  serviceListEl.innerHTML = "";

  state.services.forEach((svc, idx) => {
    const btn = document.createElement("button");
    btn.className = "service-item" + (svc.id === state.activeServiceId ? " active" : "");
    btn.style.background = svc.iconColor;
    btn.title = `${svc.name}${idx < 9 ? ` (Ctrl+${idx + 1})` : ""}`;
    btn.innerHTML = renderServiceGlyph(svc.catalogId, svc.iconLabel);

    btn.addEventListener("click", () => {
      void switchService(svc.id);
    });

    btn.addEventListener("contextmenu", (e) => {
      e.preventDefault();
      void openContextMenu(svc.id, e.clientX, e.clientY);
    });

    serviceListEl.appendChild(btn);
  });

  emptyStateEl.classList.toggle("hidden", state.services.length > 0);
}

function renderQuickPicks() {
  quickPicksEl.innerHTML = "";
  STARTER_CATALOG.filter((s) => s.featured).forEach((svc) => {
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
  const items = STARTER_CATALOG.filter(
    (s) => !q || s.name.toLowerCase().includes(q) || s.category.toLowerCase().includes(q)
  );

  catalogGridEl.innerHTML = "";
  items.forEach((svc) => {
    const card = document.createElement("button");
    card.className = "catalog-card";
    card.innerHTML = `
      <div class="catalog-icon" style="background:${svc.color}">
        ${renderServiceGlyph(svc.id, svc.short)}
      </div>
      <div class="catalog-meta">
        <div class="catalog-name">${svc.name}</div>
        <div class="catalog-cat">${svc.category}</div>
      </div>
    `;
    card.addEventListener("click", () => {
      void addCatalogService(svc);
    });
    catalogGridEl.appendChild(card);
  });
}

async function openModal() {
  closeContextMenu(false);
  modalBackdropEl.classList.remove("hidden");
  searchInputEl.value = "";
  renderCatalog("");
  await setOverlayOpen(true);
  searchInputEl.focus();
}

async function closeModal() {
  modalBackdropEl.classList.add("hidden");
  await setOverlayOpen(false);
}

async function openContextMenu(serviceId: string, x: number, y: number) {
  contextTargetId = serviceId;
  contextMenuEl.style.left = `${Math.min(x + 6, window.innerWidth - 180)}px`;
  contextMenuEl.style.top = `${Math.min(y, window.innerHeight - 130)}px`;
  contextMenuEl.classList.remove("hidden");
  await setOverlayOpen(true);
}

function closeContextMenu(restoreWebview = true) {
  if (contextMenuEl.classList.contains("hidden")) return;
  contextMenuEl.classList.add("hidden");
  contextTargetId = null;
  if (restoreWebview && modalBackdropEl.classList.contains("hidden")) {
    void setOverlayOpen(false);
  }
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
      },
    });
    modalBackdropEl.classList.add("hidden");
    renderSidebar();
  } catch (err) {
    alert(`Failed to add service: ${String(err)}`);
  }
}

async function switchService(id: string) {
  closeContextMenu(false);
  modalBackdropEl.classList.add("hidden");
  state = await invoke<AppStateSnapshot>("switch_service", { id });
  renderSidebar();
}

async function reloadService(id?: string) {
  await invoke("reload_service", { id: id ?? null });
}

document.getElementById("btn-add-service")!.addEventListener("click", () => {
  void openModal();
});

document.getElementById("btn-empty-add")!.addEventListener("click", () => {
  void openModal();
});

document.getElementById("btn-reload")!.addEventListener("click", () => {
  void reloadService();
});

document.getElementById("btn-close-modal")!.addEventListener("click", () => {
  void closeModal();
});

modalBackdropEl.addEventListener("click", (e) => {
  if (e.target === modalBackdropEl) {
    void closeModal();
  }
});

searchInputEl.addEventListener("input", () => {
  renderCatalog(searchInputEl.value);
});

customFormEl.addEventListener("submit", async (e) => {
  e.preventDefault();
  const name = customNameEl.value.trim();
  const url = customUrlEl.value.trim();
  if (!name || !url) return;

  const palette = ["#6366f1", "#0ea5e9", "#10b981", "#f59e0b", "#ec4899", "#8b5cf6"];
  const color = palette[state.services.length % palette.length];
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
      },
    });
    customNameEl.value = "";
    customUrlEl.value = "";
    modalBackdropEl.classList.add("hidden");
    renderSidebar();
  } catch (err) {
    alert(String(err));
  }
});

contextMenuEl.addEventListener("click", async (e) => {
  const target = (e.target as HTMLElement).closest("button");
  if (!target || !contextTargetId) return;
  const action = target.dataset.action;
  const id = contextTargetId;
  closeContextMenu(true);

  if (action === "reload") {
    await reloadService(id);
  } else if (action === "rename") {
    const svc = state.services.find((s) => s.id === id);
    const next = prompt("Rename service:", svc?.name ?? "");
    if (next && next.trim()) {
      state = await invoke<AppStateSnapshot>("rename_service", { id, name: next.trim() });
      renderSidebar();
    }
  } else if (action === "remove") {
    state = await invoke<AppStateSnapshot>("remove_service", { id });
    renderSidebar();
  }
});

window.addEventListener("click", (e) => {
  if (!contextMenuEl.contains(e.target as Node)) {
    closeContextMenu(true);
  }
});

window.addEventListener("keydown", (e) => {
  if (e.key === "Escape") {
    if (!modalBackdropEl.classList.contains("hidden")) {
      void closeModal();
    }
    closeContextMenu(true);
    return;
  }

  if (e.ctrlKey && !e.shiftKey && !e.altKey) {
    const num = Number(e.key);
    if (num >= 1 && num <= 9 && state.services[num - 1]) {
      e.preventDefault();
      void switchService(state.services[num - 1].id);
    } else if (e.key.toLowerCase() === "r") {
      e.preventDefault();
      void reloadService();
    } else if (e.key.toLowerCase() === "n") {
      e.preventDefault();
      void openModal();
    }
  }
});

async function init() {
  renderQuickPicks();
  renderCatalog();
  state = await invoke<AppStateSnapshot>("get_state");
  renderSidebar();
}

void init();
