import type { CatalogService } from "./types";

export const STARTER_CATALOG: CatalogService[] = [
  {
    id: "whatsapp",
    name: "WhatsApp",
    url: "https://web.whatsapp.com",
    category: "Messaging",
    color: "#25D366",
    short: "WA",
    featured: true,
  },
  {
    id: "messenger",
    name: "Messenger",
    url: "https://www.messenger.com",
    category: "Messaging",
    color: "#0084FF",
    short: "MG",
    featured: true,
  },
  {
    id: "google-messages",
    name: "Google Messages",
    url: "https://messages.google.com/web",
    category: "Messaging",
    color: "#1A73E8",
    short: "GM",
    featured: true,
  },
  {
    id: "telegram",
    name: "Telegram",
    url: "https://web.telegram.org/a/",
    category: "Messaging",
    color: "#26A5E4",
    short: "TG",
  },
  {
    id: "discord",
    name: "Discord",
    url: "https://discord.com/app",
    category: "Messaging",
    color: "#5865F2",
    short: "DC",
  },
  {
    id: "instagram",
    name: "Instagram DMs",
    url: "https://www.instagram.com/direct/inbox/",
    category: "Messaging",
    color: "#E4405F",
    short: "IG",
  },
  {
    id: "gmail",
    name: "Gmail",
    url: "https://mail.google.com",
    category: "Work",
    color: "#EA4335",
    short: "M",
  },
  {
    id: "slack",
    name: "Slack",
    url: "https://app.slack.com/client",
    category: "Work",
    color: "#4A154B",
    short: "SL",
  },
  {
    id: "chatgpt",
    name: "ChatGPT",
    url: "https://chatgpt.com",
    category: "AI",
    color: "#10A37F",
    short: "GP",
  },
  {
    id: "claude",
    name: "Claude",
    url: "https://claude.ai",
    category: "AI",
    color: "#D97757",
    short: "CL",
  },
  {
    id: "gemini",
    name: "Gemini",
    url: "https://gemini.google.com",
    category: "AI",
    color: "#4285F4",
    short: "GE",
  },
];

export function renderServiceGlyph(catalogId: string, fallbackShort: string): string {
  switch (catalogId) {
    case "whatsapp":
      return `<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 11.5a8.38 8.38 0 0 1-.9 3.8 8.5 8.5 0 0 1-7.6 4.7 8.38 8.38 0 0 1-3.8-.9L3 21l1.9-5.7a8.38 8.38 0 0 1-.9-3.8 8.5 8.5 0 0 1 4.7-7.6 8.38 8.38 0 0 1 3.8-.9h.5a8.48 8.48 0 0 1 8 8v.5z"/></svg>`;
    case "messenger":
      return `<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2C6.48 2 2 6.14 2 11.25c0 2.9 1.44 5.49 3.7 7.18V22l3.38-1.86c.92.25 1.9.39 2.92.39 5.52 0 10-4.14 10-9.28S17.52 2 12 2z"/><path d="M7.5 13.5l3-3.2 2.2 1.8 3.8-3.2-3 3.2-2.2-1.8-3.8 3.2z" fill="currentColor" stroke="none"/></svg>`;
    case "google-messages":
      return `<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/><line x1="8" y1="9" x2="16" y2="9"/><line x1="8" y1="13" x2="13" y2="13"/></svg>`;
    case "telegram":
      return `<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M22 2L11 13"/><path d="M22 2l-7 20-4-9-9-4 20-7z"/></svg>`;
    case "gmail":
      return `<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="5" width="18" height="14" rx="2"/><path d="M3 7l9 6 9-6"/></svg>`;
    default:
      return `<span class="glyph-text">${fallbackShort.slice(0, 2).toUpperCase()}</span>`;
  }
}
