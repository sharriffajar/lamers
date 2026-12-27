let wasm = null;
let sourceLeft = null;
let sourceRight = null;
let sourceRate = 44100;
let sourceChannels = 1;
let lastUrl = null;

const elStatus = document.getElementById("wasm-status");
const elMeta = document.getElementById("source-meta");
const elBitrate = document.getElementById("bitrate");
const elValBitrate = document.getElementById("val-bitrate");
const elSampleRate = document.getElementById("samplerate");
const elSize = document.getElementById("stat-size");
const elTime = document.getElementById("stat-time");
const elRatio = document.getElementById("stat-ratio");
const elDownload = document.getElementById("btn-download");
const elPlayer = document.getElementById("audio-player");

function generateTone() {
  sourceRate = parseInt(elSampleRate.value, 10);
  sourceChannels = 1;
  const n = sourceRate * 2;
  sourceLeft = new Float32Array(n);
  sourceRight = null;
  for (let i = 0; i < n; i++) {
    sourceLeft[i] = 0.5 * Math.sin(2 * Math.PI * 440 * i / sourceRate);
  }
  elMeta.textContent = `Source: 440 Hz mono sine wave (${sourceRate} Hz, 2.0s)`;
}

function generateChord() {
  sourceRate = parseInt(elSampleRate.value, 10);
  sourceChannels = 2;
  const n = sourceRate * 2;
  sourceLeft = new Float32Array(n);
  sourceRight = new Float32Array(n);
  for (let i = 0; i < n; i++) {
    const t = i / sourceRate;
    sourceLeft[i] = 0.25 * (Math.sin(2 * Math.PI * 261.63 * t) + Math.sin(2 * Math.PI * 329.63 * t));
    sourceRight[i] = 0.25 * (Math.sin(2 * Math.PI * 329.63 * t) + Math.sin(2 * Math.PI * 392.00 * t));
  }
  elMeta.textContent = `Source: C-major stereo chord (${sourceRate} Hz, 2.0s)`;
}

async function encodeNow() {
  if (!wasm || !sourceLeft) return;
  const bitrate = parseInt(elBitrate.value, 10);
  const frames = sourceLeft.length;
  const byteLen = frames * 4;

  const leftPtr = wasm.lamers_alloc(byteLen);
  new Float32Array(wasm.memory.buffer, leftPtr, frames).set(sourceLeft);

  let rightPtr = 0;
  if (sourceChannels === 2 && sourceRight) {
    rightPtr = wasm.lamers_alloc(byteLen);
    new Float32Array(wasm.memory.buffer, rightPtr, frames).set(sourceRight);
  }

  const t0 = performance.now();
  const outLen = wasm.lamers_encode_f32(leftPtr, rightPtr, frames, sourceRate, sourceChannels, bitrate);
  const dt = performance.now() - t0;

  const outPtr = wasm.lamers_out_ptr();
  const mp3Bytes = new Uint8Array(wasm.memory.buffer, outPtr, outLen).slice();

  wasm.lamers_dealloc(leftPtr, byteLen);
  if (rightPtr) wasm.lamers_dealloc(rightPtr, byteLen);

  if (lastUrl) URL.revokeObjectURL(lastUrl);
  const blob = new Blob([mp3Bytes], { type: "audio/mpeg" });
  lastUrl = URL.createObjectURL(blob);

  elPlayer.src = lastUrl;
  elDownload.href = lastUrl;
  elDownload.classList.remove("disabled");

  const pcmBytes = frames * sourceChannels * 2;
  elSize.textContent = `${(outLen / 1024).toFixed(1)} KB`;
  elTime.textContent = `${dt.toFixed(1)} ms`;
  elRatio.textContent = `${(pcmBytes / Math.max(1, outLen)).toFixed(1)}:1`;
}

document.getElementById("btn-tone").addEventListener("click", (e) => {
  document.getElementById("btn-chord").classList.remove("active");
  e.target.classList.add("active");
  generateTone();
});

document.getElementById("btn-chord").addEventListener("click", (e) => {
  document.getElementById("btn-tone").classList.remove("active");
  e.target.classList.add("active");
  generateChord();
});

document.getElementById("file-input").addEventListener("change", async (e) => {
  const file = e.target.files[0];
  if (!file) return;
  const ctx = new (window.AudioContext || window.webkitAudioContext)();
  const decoded = await ctx.decodeAudioData(await file.arrayBuffer());
  sourceRate = [32000, 44100, 48000].includes(decoded.sampleRate) ? decoded.sampleRate : 44100;
  elSampleRate.value = String(sourceRate);
  sourceChannels = decoded.numberOfChannels >= 2 ? 2 : 1;
  sourceLeft = new Float32Array(decoded.getChannelData(0));
  sourceRight = sourceChannels === 2 ? new Float32Array(decoded.getChannelData(1)) : null;
  elMeta.textContent = `Source: ${file.name} (${decoded.sampleRate} Hz, ${sourceChannels}ch, ${decoded.duration.toFixed(2)}s)`;
  await ctx.close();
});

elBitrate.addEventListener("input", () => {
  elValBitrate.textContent = `${elBitrate.value} kbps`;
});

document.getElementById("btn-encode").addEventListener("click", encodeNow);

async function init() {
  try {
    const resp = await fetch("lamers_web.wasm");
    const bytes = await resp.arrayBuffer();
    const { instance } = await WebAssembly.instantiate(bytes, {});
    wasm = instance.exports;
    elStatus.textContent = "WASM Ready";
    elStatus.classList.add("ok");
    generateTone();
  } catch (err) {
    elStatus.textContent = `WASM Error: ${err.message}`;
  }
}

init();
