import type { AppSettings } from "./types";

export interface MediaDomRefs {
  setMicDeviceEl: HTMLSelectElement;
  setCamDeviceEl: HTMLSelectElement;
  setSpeakerDeviceEl: HTMLSelectElement;
  micMeterWrapEl: HTMLElement;
  micMeterFillEl: HTMLElement;
  btnTestMicEl: HTMLElement;
  btnTestCamEl: HTMLElement;
  camPreviewVideoEl: HTMLVideoElement;
}

export function createMediaController(
  refs: MediaDomRefs,
  getSettings: () => AppSettings,
  saveSettingsPatch: (patch: Partial<AppSettings>) => Promise<void>
) {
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
    refs.micMeterWrapEl.classList.add("hidden");
    refs.micMeterFillEl.style.width = "0%";
    refs.btnTestMicEl.textContent = "Test Mic";

    if (camTestStream) {
      camTestStream.getTracks().forEach((t) => t.stop());
      camTestStream = null;
    }
    refs.camPreviewVideoEl.srcObject = null;
    refs.camPreviewVideoEl.classList.add("hidden");
    refs.btnTestCamEl.textContent = "Test Camera";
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
      const s = getSettings();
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

      fillSelect(refs.setMicDeviceEl, "audioinput", "System Default Microphone", s.preferredMicId);
      fillSelect(refs.setCamDeviceEl, "videoinput", "System Default Camera", s.preferredCamId);
      fillSelect(refs.setSpeakerDeviceEl, "audiooutput", "System Default Speaker", s.preferredSpeakerId);
    } catch {
      // ignore enumeration error
    }
  }

  refs.setMicDeviceEl.addEventListener("change", () => {
    void saveSettingsPatch({ preferredMicId: refs.setMicDeviceEl.value || null });
  });
  refs.setCamDeviceEl.addEventListener("change", () => {
    void saveSettingsPatch({ preferredCamId: refs.setCamDeviceEl.value || null });
  });
  refs.setSpeakerDeviceEl.addEventListener("change", () => {
    void saveSettingsPatch({ preferredSpeakerId: refs.setSpeakerDeviceEl.value || null });
  });

  refs.btnTestMicEl.addEventListener("click", async () => {
    if (micTestStream) {
      stopMediaTests();
      return;
    }
    try {
      const micId = refs.setMicDeviceEl.value;
      micTestStream = await navigator.mediaDevices.getUserMedia({
        audio: micId ? { deviceId: { exact: micId } } : true,
      });
      void populateMediaDevices(false);
      const AudioCtx =
        window.AudioContext ||
        (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
      micTestCtx = new AudioCtx();
      const src = micTestCtx.createMediaStreamSource(micTestStream);
      const analyser = micTestCtx.createAnalyser();
      analyser.fftSize = 256;
      src.connect(analyser);
      const data = new Uint8Array(analyser.frequencyBinCount);

      refs.micMeterWrapEl.classList.remove("hidden");
      refs.btnTestMicEl.textContent = "Stop Mic";

      const tick = () => {
        if (!micTestStream) return;
        analyser.getByteTimeDomainData(data);
        let peak = 0;
        for (let i = 0; i < data.length; i++) {
          const amp = Math.abs(data[i] - 128) / 128;
          if (amp > peak) peak = amp;
        }
        refs.micMeterFillEl.style.width = `${Math.min(100, Math.round(peak * 220))}%`;
        micTestRaf = requestAnimationFrame(tick);
      };
      tick();
    } catch (err) {
      alert(`Could not access microphone: ${String(err)}`);
      stopMediaTests();
    }
  });

  refs.btnTestCamEl.addEventListener("click", async () => {
    if (camTestStream) {
      stopMediaTests();
      return;
    }
    try {
      const camId = refs.setCamDeviceEl.value;
      camTestStream = await navigator.mediaDevices.getUserMedia({
        video: camId ? { deviceId: { exact: camId } } : true,
      });
      void populateMediaDevices(false);
      refs.camPreviewVideoEl.srcObject = camTestStream;
      refs.camPreviewVideoEl.classList.remove("hidden");
      refs.btnTestCamEl.textContent = "Stop Camera";
    } catch (err) {
      alert(`Could not access camera: ${String(err)}`);
      stopMediaTests();
    }
  });

  return { stopMediaTests, populateMediaDevices };
}
