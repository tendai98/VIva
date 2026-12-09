import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

type GameInfo = {
  folder: string;
  exe: boolean;
  build: string | null;
  runtime: string | null;
  error: string | null;
};

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const folderInput = $<HTMLInputElement>("folder");
const status = $<HTMLDivElement>("status");
const log = $<HTMLDivElement>("log");
const playBtn = $<HTMLButtonElement>("play");
const stopBtn = $<HTMLButtonElement>("stop");
const checkBtn = $<HTMLButtonElement>("check");

function setStatus(html: string) {
  status.innerHTML = html;
}

checkBtn.addEventListener("click", async () => {
  const folder = folderInput.value.trim();
  if (!folder) return;
  setStatus('<span class="dim">Checking…</span>');
  try {
    const info = await invoke<GameInfo>("detect_game", { folder });
    if (info.error) {
      setStatus(`<span class="bad">${info.error}</span>`);
      playBtn.disabled = true;
      return;
    }
    const build = info.build ? `<span class="ok">build ${info.build}</span>` : '<span class="bad">build unknown</span>';
    const rt = info.runtime ? `<span class="ok">runtime found</span>` : '<span class="bad">runtime not found</span>';
    setStatus(`${info.exe ? '<span class="ok">exe found</span>' : '<span class="bad">exe missing</span>'} · ${build} · ${rt}<br><span class="dim">${info.folder}</span>`);
    playBtn.disabled = !(info.exe && info.runtime);
  } catch (e) {
    setStatus(`<span class="bad">${String(e)}</span>`);
  }
});

playBtn.addEventListener("click", async () => {
  try {
    const pid = await invoke<number>("launch", { folder: folderInput.value.trim() });
    log.textContent += `\n[launcher] started pid ${pid}\n`;
    playBtn.disabled = true;
    stopBtn.disabled = false;
  } catch (e) {
    log.textContent += `\n[launcher] error: ${String(e)}\n`;
  }
});

stopBtn.addEventListener("click", async () => {
  await invoke("stop");
  stopBtn.disabled = true;
});

// Runtime log lines stream from the Rust side.
listen<string>("runtime-log", (e) => {
  log.textContent += e.payload + "\n";
  log.scrollTop = log.scrollHeight;
});

listen<number>("runtime-exit", (e) => {
  log.textContent += `\n[launcher] runtime exited ${e.payload}\n`;
  playBtn.disabled = false;
  stopBtn.disabled = true;
});
