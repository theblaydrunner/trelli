export type NotificationSoundId =
  | "none"
  | "glass-drop"
  | "soft-ping"
  | "double-chime"
  | "subtle-pop"
  | "retro-bell";

/**
 * Synthesizes crisp, zero-asset notification chimes using Web Audio API
 * and routes them to the user's preferred speaker/headset when set.
 */
export async function playNotificationSound(
  sound: NotificationSoundId | string,
  speakerId?: string | null
): Promise<void> {
  if (!sound || sound === "none") return;

  const AudioCtx = window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
  if (!AudioCtx) return;

  const ctx = new AudioCtx();
  try {
    if (speakerId && "setSinkId" in ctx && typeof (ctx as unknown as { setSinkId: (id: string) => Promise<void> }).setSinkId === "function") {
      await (ctx as unknown as { setSinkId: (id: string) => Promise<void> }).setSinkId(speakerId).catch(() => {});
    }

    const now = ctx.currentTime;
    const tone = (
      freq: number,
      start: number,
      dur: number,
      type: OscillatorType = "sine",
      gainPeak = 0.22,
      endFreq?: number
    ) => {
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = type;
      osc.frequency.setValueAtTime(freq, start);
      if (endFreq) {
        osc.frequency.exponentialRampToValueAtTime(endFreq, start + dur);
      }
      gain.gain.setValueAtTime(0.0001, start);
      gain.gain.exponentialRampToValueAtTime(gainPeak, start + 0.015);
      gain.gain.exponentialRampToValueAtTime(0.0001, start + dur);
      osc.connect(gain);
      gain.connect(ctx.destination);
      osc.start(start);
      osc.stop(start + dur + 0.02);
    };

    switch (sound) {
      case "glass-drop":
        tone(1046.5, now, 0.22, "sine", 0.18, 1318.5);
        tone(1568.0, now + 0.06, 0.28, "triangle", 0.12);
        break;
      case "soft-ping":
        tone(880, now, 0.32, "sine", 0.2);
        tone(1760, now, 0.18, "sine", 0.07);
        break;
      case "double-chime":
        tone(784, now, 0.16, "sine", 0.18);
        tone(1046.5, now + 0.13, 0.28, "sine", 0.2);
        break;
      case "subtle-pop":
        tone(420, now, 0.09, "sine", 0.24, 720);
        break;
      case "retro-bell":
        tone(987.77, now, 0.12, "triangle", 0.16);
        tone(1318.51, now + 0.1, 0.3, "triangle", 0.18);
        break;
      default:
        tone(1046.5, now, 0.22, "sine", 0.18);
        break;
    }

    setTimeout(() => {
      void ctx.close().catch(() => {});
    }, 650);
  } catch {
    void ctx.close().catch(() => {});
  }
}
