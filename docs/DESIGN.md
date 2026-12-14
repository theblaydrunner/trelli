# Trelli Design System & Engineering Standards

Grounded in principles from **Impeccable** (craft, anti-slop discipline), **Design with Intent** (user-first flows, accessibility, edge cases), and **Superpowers** (plan → build → verify → pause & review).

---

## 1. Visual Craft Principles (Impeccable)
- **Zero "AI Slop":** Avoid generic purple-to-blue gradient defaults, muddy low-contrast cards, uncalibrated padding, or decorative noise. Every pixel must earn its place.
- **Tactile Restraint:** Crisp 1px borders (`rgba(255,255,255,0.08)` in dark, `rgba(0,0,0,0.08)` in light), intentional elevation hierarchy (canvas → chrome → surface → elevated overlay), and purposeful accent usage.
- **Typography & Hierarchy:** Native Windows UI font (`Segoe UI Variable` / `Segoe UI` / system-ui), tabular numerals (`font-variant-numeric: tabular-nums`) for unread badges & RAM metrics, clear size/weight steps.
- **Motion with Purpose:** Fast, crisp transitions (`120ms–160ms cubic-bezier(0.2, 0, 0, 1)`). Instant tab switching must feel *instant* — zero sluggish fades.

## 2. UX & Experience Guardrails (Design with Intent)
- **Clarity for Multi-Account:** Two accounts of the same app must be distinguishable in <200ms (emoji tile tags, color accents, clear tooltips, `"Add another · you have N"`).
- **Non-Happy-Path First:** Always design empty states, offline/failed loads, sleeping states, muted states, quiet-hours states, and long service names cleanly.
- **Keyboard-First Accessibility:** Every core action reachable via keyboard (`Ctrl+1..9`, `Ctrl+K`, `Ctrl+R`, `Ctrl+N`, `Esc`), visible focus rings for keyboard navigation, proper ARIA roles/labels.
- **Moddable Without Chaos:** Layouts (Vertical Left/Right, Horizontal Top, Compact) and Themes (OLED, Classic, Ocean, Forest, Lavender, Sakura, Paper, Apple Glass) must share clean CSS custom properties so every component adapts seamlessly without visual breakage.

## 3. Versioned Release Discipline (Superpowers + Argus)
Every version (`v0.2` → `v1.0`) follows the same tight loop:
1. **Spec & Review:** Confirm the exact version scope before writing code.
2. **Build Clean:** Modular Rust + Vanilla TypeScript, zero dead code, `tsc --noEmit` + `cargo clippy` + Rust unit tests.
3. **Verify & Benchmark:** Test live in Windows + measure real memory footprint via **Argus**.
4. **Pause & Review:** Show screenshots, benchmarks, and changes to the user before tagging and publishing to GitHub (updating `README.md`, `CHANGELOG.md`, NSIS installer, and portable `.zip`).
