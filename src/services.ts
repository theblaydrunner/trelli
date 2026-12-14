import type { CatalogCategory, CatalogService } from "./types";

export const CATALOG_CATEGORIES: CatalogCategory[] = [
  "Personal",
  "Work & Business",
  "AI Assistants",
  "Selling / Business",
];

export const SERVICE_CATALOG: CatalogService[] = [
  // Personal
  {
    id: "whatsapp",
    name: "WhatsApp",
    url: "https://web.whatsapp.com",
    category: "Personal",
    color: "#25D366",
    short: "WA",
    featured: true,
  },
  {
    id: "telegram",
    name: "Telegram",
    url: "https://web.telegram.org/a/",
    category: "Personal",
    color: "#26A5E4",
    short: "TG",
  },
  {
    id: "instagram",
    name: "Instagram",
    url: "https://www.instagram.com/direct/inbox/",
    category: "Personal",
    color: "#E1306C",
    short: "IG",
    subtitle: "Direct messages",
  },
  {
    id: "messenger",
    name: "Messenger",
    url: "https://www.messenger.com",
    category: "Personal",
    color: "#0084FF",
    short: "MG",
    featured: true,
  },
  {
    id: "tiktok",
    name: "TikTok",
    url: "https://www.tiktok.com/messages",
    category: "Personal",
    color: "#1F2937",
    short: "TT",
    subtitle: "Direct messages",
  },
  {
    id: "wechat",
    name: "WeChat",
    url: "https://wx.qq.com",
    category: "Personal",
    color: "#07C160",
    short: "WC",
    subtitle: "WeChat for Web",
  },
  {
    id: "discord",
    name: "Discord",
    url: "https://discord.com/app",
    category: "Personal",
    color: "#5865F2",
    short: "DC",
  },
  {
    id: "x-dms",
    name: "X",
    url: "https://x.com/messages",
    category: "Personal",
    color: "#18181B",
    short: "X",
    subtitle: "Direct messages",
  },
  {
    id: "google-messages",
    name: "Google Messages",
    url: "https://messages.google.com/web",
    category: "Personal",
    color: "#1A73E8",
    short: "GM",
    subtitle: "Android SMS",
    featured: true,
  },

  // Work & Business
  {
    id: "gmail",
    name: "Gmail",
    url: "https://mail.google.com",
    category: "Work & Business",
    color: "#EA4335",
    short: "M",
  },
  {
    id: "outlook",
    name: "Outlook",
    url: "https://outlook.live.com/mail/",
    category: "Work & Business",
    color: "#0078D4",
    short: "OL",
    subtitle: "Hotmail / Outlook.com",
  },
  {
    id: "slack",
    name: "Slack",
    url: "https://app.slack.com/client",
    category: "Work & Business",
    color: "#4A154B",
    short: "SL",
  },
  {
    id: "teams",
    name: "Microsoft Teams",
    url: "https://teams.microsoft.com",
    category: "Work & Business",
    color: "#5B5FC7",
    short: "TM",
  },
  {
    id: "google-chat",
    name: "Google Chat",
    url: "https://chat.google.com",
    category: "Work & Business",
    color: "#00AC47",
    short: "GC",
  },
  {
    id: "linkedin",
    name: "LinkedIn",
    url: "https://www.linkedin.com/messaging/",
    category: "Work & Business",
    color: "#0A66C2",
    short: "IN",
    subtitle: "Messaging",
  },
  {
    id: "proton-mail",
    name: "Proton Mail",
    url: "https://mail.proton.me",
    category: "Work & Business",
    color: "#6D4AFF",
    short: "PM",
  },
  {
    id: "icloud-mail",
    name: "iCloud Mail",
    url: "https://www.icloud.com/mail/",
    category: "Work & Business",
    color: "#3693F3",
    short: "IC",
  },

  // AI Assistants
  {
    id: "chatgpt",
    name: "ChatGPT",
    url: "https://chatgpt.com",
    category: "AI Assistants",
    color: "#10A37F",
    short: "GP",
  },
  {
    id: "claude",
    name: "Claude",
    url: "https://claude.ai",
    category: "AI Assistants",
    color: "#D97757",
    short: "CL",
  },
  {
    id: "gemini",
    name: "Gemini",
    url: "https://gemini.google.com",
    category: "AI Assistants",
    color: "#2563EB",
    short: "GE",
  },
  {
    id: "perplexity",
    name: "Perplexity",
    url: "https://www.perplexity.ai",
    category: "AI Assistants",
    color: "#20808D",
    short: "PX",
  },
  {
    id: "copilot",
    name: "Microsoft Copilot",
    url: "https://copilot.microsoft.com",
    category: "AI Assistants",
    color: "#0284C7",
    short: "CP",
  },
  {
    id: "deepseek",
    name: "DeepSeek",
    url: "https://chat.deepseek.com",
    category: "AI Assistants",
    color: "#4F46E5",
    short: "DS",
  },
  {
    id: "grok",
    name: "Grok",
    url: "https://grok.com",
    category: "AI Assistants",
    color: "#27272A",
    short: "GK",
  },

  // Selling / Business
  {
    id: "whatsapp-business",
    name: "WhatsApp Business",
    url: "https://web.whatsapp.com",
    category: "Selling / Business",
    color: "#128C7E",
    short: "WB",
    subtitle: "Dedicated business profile",
  },
  {
    id: "meta-business",
    name: "Meta Business Suite",
    url: "https://business.facebook.com/latest/inbox/all",
    category: "Selling / Business",
    color: "#0866FF",
    short: "MB",
    subtitle: "Unified Meta inbox",
  },
  {
    id: "shopee-seller",
    name: "Shopee Seller",
    url: "https://seller.shopee.com",
    category: "Selling / Business",
    color: "#EE4D2D",
    short: "SH",
  },
  {
    id: "tiktok-shop",
    name: "TikTok Shop Seller",
    url: "https://seller.tiktok.com",
    category: "Selling / Business",
    color: "#111827",
    short: "TS",
  },
  {
    id: "lazada-seller",
    name: "Lazada Seller",
    url: "https://sellercenter.lazada.com",
    category: "Selling / Business",
    color: "#0F146D",
    short: "LZ",
  },
  {
    id: "temu-seller",
    name: "Temu Seller",
    url: "https://seller.temu.com",
    category: "Selling / Business",
    color: "#FB7701",
    short: "TE",
  },
  {
    id: "carousell",
    name: "Carousell",
    url: "https://www.carousell.com/inbox/",
    category: "Selling / Business",
    color: "#D9232E",
    short: "CR",
    subtitle: "Seller chat",
  },
];

export const EMOJI_TAGS: string[] = [
  "👨‍👩‍👧", "❤️", "🏠", "💼", "🛍️", "📦", "💰", "⚡",
  "⭐", "🔥", "🌸", "🐶", "⚽", "🎮", "✈️", "🎵",
  "🏢", "💻", "📱", "🧠", "🚀", "📌", "🔔", "🌙",
];

export const COLOR_SWATCHES: string[] = [
  "#25D366",
  "#14B8A6",
  "#0EA5E9",
  "#2563EB",
  "#5865F2",
  "#8B5CF6",
  "#E1306C",
  "#EF4444",
  "#F97316",
  "#F59E0B",
  "#52525B",
];

export function renderServiceGlyph(catalogId: string, fallbackShort: string): string {
  switch (catalogId) {
    case "whatsapp":
    case "whatsapp-business":
      return `<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M21 11.5a8.38 8.38 0 0 1-.9 3.8 8.5 8.5 0 0 1-7.6 4.7 8.38 8.38 0 0 1-3.8-.9L3 21l1.9-5.7a8.38 8.38 0 0 1-.9-3.8 8.5 8.5 0 0 1 4.7-7.6 8.38 8.38 0 0 1 3.8-.9h.5a8.48 8.48 0 0 1 8 8v.5z"/><path d="M9.5 9.5c.3 1.8 2.2 3.7 4 4l1.2-1.2 1.8.8v1.4c0 .5-.4.9-.9.9-4.1-.2-7.4-3.5-7.6-7.6 0-.5.4-.9.9-.9h1.4l.8 1.8-1.6.8z"/></svg>`;
    case "messenger":
      return `<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2C6.48 2 2 6.14 2 11.25c0 2.9 1.44 5.49 3.7 7.18V22l3.38-1.86c.92.25 1.9.39 2.92.39 5.52 0 10-4.14 10-9.28S17.52 2 12 2z"/><path d="M7.5 13.5l3-3.2 2.2 1.8 3.8-3.2-3 3.2-2.2-1.8-3.8 3.2z" fill="currentColor" stroke="none"/></svg>`;
    case "google-messages":
    case "google-chat":
      return `<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/><line x1="8" y1="9" x2="16" y2="9"/><line x1="8" y1="13" x2="13" y2="13"/></svg>`;
    case "telegram":
      return `<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M22 2L11 13"/><path d="M22 2l-7 20-4-9-9-4 20-7z"/></svg>`;
    case "instagram":
      return `<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="5"/><circle cx="12" cy="12" r="4"/><circle cx="17.5" cy="6.5" r="1" fill="currentColor" stroke="none"/></svg>`;
    case "tiktok":
    case "tiktok-shop":
      return `<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M9 12a4 4 0 1 0 4 4V4a5 5 0 0 0 5 5"/></svg>`;
    case "wechat":
      return `<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M9 17c-3.8 0-7-2.6-7-5.8C2 8 5.2 5.4 9 5.4c3.9 0 7 2.6 7 5.8"/><path d="M15.5 19.5c-3 0-5.5-2-5.5-4.5s2.5-4.5 5.5-4.5 5.5 2 5.5 4.5c0 1.2-.6 2.3-1.5 3.1L20 20l-2.3-.8c-.7.2-1.4.3-2.2.3z"/></svg>`;
    case "discord":
      return `<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M18.9 5.3A15.8 15.8 0 0 0 15 4l-.5 1a14 14 0 0 0-5 0L9 4a15.8 15.8 0 0 0-3.9 1.3C2.6 9 2 12.6 2.3 16.2A16 16 0 0 0 7 18.6l1-1.6a10 10 0 0 1-1.6-.8l.4-.3a11.3 11.3 0 0 0 10.4 0l.4.3a10 10 0 0 1-1.6.8l1 1.6a16 16 0 0 0 4.7-2.4c.4-4.2-.7-7.8-2.8-10.9z"/><circle cx="9.2" cy="12.2" r="1.2" fill="currentColor" stroke="none"/><circle cx="14.8" cy="12.2" r="1.2" fill="currentColor" stroke="none"/></svg>`;
    case "x-dms":
      return `<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M4 4l16 16M20 4L4 20"/></svg>`;
    case "gmail":
    case "outlook":
    case "proton-mail":
    case "icloud-mail":
      return `<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="5" width="18" height="14" rx="2.5"/><path d="M3.5 7l8.5 6 8.5-6"/></svg>`;
    case "slack":
      return `<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"><path d="M9 4v16M15 4v16M4 9h16M4 15h16"/></svg>`;
    case "teams":
      return `<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><circle cx="15" cy="7" r="2.5"/><path d="M12 20v-7a3 3 0 0 1 6 0v7"/><rect x="3" y="8" width="9" height="9" rx="2"/><path d="M6 11h3M7.5 11v3.5"/></svg>`;
    case "linkedin":
      return `<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="3"/><path d="M8 11v5M8 8v.01M12 16v-5M16 16v-3a2 2 0 0 0-4 0"/></svg>`;
    case "chatgpt":
    case "claude":
    case "deepseek":
      return `<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3v18M4.2 7.5l15.6 9M19.8 7.5l-15.6 9"/><circle cx="12" cy="12" r="3"/></svg>`;
    case "gemini":
    case "copilot":
    case "perplexity":
    case "grok":
      return `<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2l2.6 7.4L22 12l-7.4 2.6L12 22l-2.6-7.4L2 12l7.4-2.6L12 2z"/></svg>`;
    case "meta-business":
      return `<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M18.2 8.5c-2.5 0-4.4 2.3-6.2 5-1.8-2.7-3.7-5-6.2-5A3.8 3.8 0 0 0 2 12.3C2 14.5 3.6 16 5.6 16c2.5 0 4.5-2.4 6.4-5.2 1.9 2.8 3.9 5.2 6.4 5.2 2 0 3.6-1.5 3.6-3.7a3.8 3.8 0 0 0-3.8-3.8z"/></svg>`;
    case "shopee-seller":
    case "lazada-seller":
    case "temu-seller":
    case "carousell":
      return `<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M6 7h12l1.2 12a2 2 0 0 1-2 2H6.8a2 2 0 0 1-2-2L6 7z"/><path d="M9 7V5a3 3 0 0 1 6 0v2"/></svg>`;
    default:
      return `<span class="glyph-text">${fallbackShort.slice(0, 2).toUpperCase()}</span>`;
  }
}
