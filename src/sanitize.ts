/**
 * Security helpers for safe HTML interpolation, CSS color validation,
 * semantic version comparison, and release URL verification.
 */

const HTML_ESCAPE_MAP: Record<string, string> = {
  "&": "&amp;",
  "<": "&lt;",
  ">": "&gt;",
  '"': "&quot;",
  "'": "&#39;",
};

export function escapeHtml(raw: string | null | undefined): string {
  if (!raw) return "";
  return String(raw).replace(/[&<>"']/g, (ch) => HTML_ESCAPE_MAP[ch] ?? ch);
}

export function safeCssHexColor(raw: string | null | undefined, fallback = "#38BDF8"): string {
  if (!raw) return fallback;
  const trimmed = String(raw).trim();
  return /^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})$/.test(trimmed) ? trimmed : fallback;
}

/**
 * Compares two semantic version strings (e.g. "1.2.12" vs "v1.2.11").
 * Returns > 0 if a > b, < 0 if a < b, 0 if equal.
 */
export function compareSemver(a: string, b: string): number {
  const parse = (v: string) => {
    const clean = v.trim().replace(/^v/i, "");
    const [core, pre] = clean.split("-", 2);
    const parts = core.split(".").map((n) => {
      const parsed = Number.parseInt(n, 10);
      return Number.isFinite(parsed) && parsed >= 0 ? parsed : 0;
    });
    while (parts.length < 3) parts.push(0);
    return { major: parts[0], minor: parts[1], patch: parts[2], pre: pre ?? "" };
  };
  const pa = parse(a);
  const pb = parse(b);
  if (pa.major !== pb.major) return pa.major - pb.major;
  if (pa.minor !== pb.minor) return pa.minor - pb.minor;
  if (pa.patch !== pb.patch) return pa.patch - pb.patch;
  // Stable release > prerelease of same core version
  if (!pa.pre && pb.pre) return 1;
  if (pa.pre && !pb.pre) return -1;
  return pa.pre.localeCompare(pb.pre);
}

export function isTrustedReleaseUrl(raw: string | null | undefined): boolean {
  if (!raw) return false;
  try {
    const u = new URL(raw);
    return (
      u.protocol === "https:" &&
      u.hostname.toLowerCase() === "github.com" &&
      u.pathname.toLowerCase().startsWith("/theblaydrunner/trelli/releases")
    );
  } catch {
    return false;
  }
}
