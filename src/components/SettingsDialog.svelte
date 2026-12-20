<script lang="ts">
  import { onMount } from "svelte";
  import { app, run, toast } from "../lib/state.svelte";
  import { ui } from "../lib/ui.svelte";
  import { api, inTauri } from "../lib/api";
  import { chime } from "../lib/sound";
  import type { Settings } from "../lib/types";
  import Modal from "./Modal.svelte";
  import Icon from "./Icon.svelte";

  let autostart = $state(false);
  let folder = $state("");

  onMount(async () => {
    autostart = (await run(api.getAutostart())) ?? false;
    folder = (await run(api.dataFolder())) ?? "";
  });

  const s = $derived(app.data.settings);
  function set<K extends keyof Settings>(k: K, v: Settings[K]) {
    run(api.updateSettings({ ...app.data.settings, [k]: v }));
  }

  let percent = $state(app.data.settings.breakPercent);
  const example = $derived(Math.round((50 * percent) / 100));

  async function toggleAutostart() {
    const next = !autostart;
    const ok = await run(api.setAutostart(next).then(() => true));
    if (ok) autostart = next;
  }

  async function exportJson() {
    if (await run(api.exportJson())) toast("Backup exported");
  }
  async function exportCsv() {
    if (await run(api.exportCsv())) toast("Entries exported");
  }
  async function importJson() {
    if (await run(api.importJson())) toast("Backup imported. Your previous data was saved to the backups folder.");
  }

  const version = __APP_VERSION__;
</script>

<Modal title="Settings" onclose={() => (ui.settings = false)} width={520}>
  <div class="sections">
    <section>
      <h3>Focus</h3>
      <div class="row">
        <div class="txt"><b>Earn breaks while you work</b><small>Each break lasts a share of the time you tracked since the last one.</small></div>
        <button class="toggle" class:on={s.focusEnabled} onclick={() => set("focusEnabled", !s.focusEnabled)} aria-label="Toggle focus breaks"></button>
      </div>
      <div class="row" class:disabled={!s.focusEnabled}>
        <div class="txt"><b>Break length</b><small>{example} min of break for every 50 min of focus.</small></div>
        <div class="slider">
          <input type="range" min="5" max="50" step="1" bind:value={percent} onchange={() => set("breakPercent", percent)} style:--p="{((percent - 5) / 45) * 100}%" />
          <span class="num">{percent}%</span>
        </div>
      </div>
      <div class="row">
        <div class="txt"><b>Chime when a break ends</b><small>A notification is always shown.</small></div>
        <button class="btn small ghost" onclick={chime}>Preview</button>
        <button class="toggle" class:on={s.sound} onclick={() => set("sound", !s.sound)} aria-label="Toggle chime"></button>
      </div>
    </section>

    <section>
      <h3>General</h3>
      <div class="row">
        <div class="txt"><b>Start with Windows</b><small>Opens quietly in the tray when you sign in.</small></div>
        <button class="toggle" class:on={autostart} onclick={toggleAutostart} aria-label="Toggle start with Windows" disabled={!inTauri}></button>
      </div>
      <div class="row">
        <div class="txt"><b>Keep running in the tray</b><small>Closing the window hides it instead of quitting.</small></div>
        <button class="toggle" class:on={s.closeToTray} onclick={() => set("closeToTray", !s.closeToTray)} aria-label="Toggle close to tray"></button>
      </div>
      <div class="row">
        <div class="txt"><b>Week starts on</b></div>
        <div class="seg">
          <button class:on={s.weekStart === 1} onclick={() => set("weekStart", 1)}>Monday</button>
          <button class:on={s.weekStart === 0} onclick={() => set("weekStart", 0)}>Sunday</button>
        </div>
      </div>
    </section>

    <section>
      <h3>Data</h3>
      <p class="note">Everything stays on this computer. A daily backup of the last two weeks is kept automatically.</p>
      <div class="buttons">
        <button class="btn small" onclick={exportJson}><Icon name="download" size={14} /> Export backup</button>
        <button class="btn small" onclick={importJson}><Icon name="upload" size={14} /> Import backup</button>
        <button class="btn small ghost" onclick={exportCsv}>Export CSV</button>
      </div>
      {#if folder}<p class="path"><Icon name="folder" size={13} /> <span>{folder}</span></p>{/if}
    </section>

    <section class="about">
      <span class="jp">積もり</span>
      <span>Tsumori {version}</span>
      <span class="keys"><span class="kbd">Ctrl K</span> switch · <span class="kbd">Ctrl N</span> new entry · <span class="kbd">1</span><span class="kbd">2</span><span class="kbd">3</span> views</span>
    </section>
  </div>
</Modal>

<style>
  .sections { display: grid; gap: 22px; }
  h3 { margin: 0 0 6px; font-size: 11px; font-weight: 600; letter-spacing: 0.08em; text-transform: uppercase; color: var(--faint); }
  .row { display: flex; align-items: center; gap: 14px; padding: 10px 0; border-bottom: 1px solid var(--line); }
  section > .row:last-child { border-bottom: 0; }
  .row.disabled { opacity: 0.4; pointer-events: none; }
  .txt { flex: 1; display: grid; gap: 1px; }
  .txt b { font-weight: 500; }
  .txt small { color: var(--faint); font-size: 12.5px; }
  .slider { display: flex; align-items: center; gap: 10px; }
  .slider span { width: 34px; text-align: right; font-weight: 600; }
  input[type="range"] {
    -webkit-appearance: none; appearance: none; width: 140px; height: 4px; border-radius: 4px;
    background: linear-gradient(to right, var(--accent) var(--p), #2c2c33 var(--p));
  }
  input[type="range"]::-webkit-slider-thumb {
    -webkit-appearance: none; width: 16px; height: 16px; border-radius: 50%; background: #fff;
    box-shadow: 0 1px 4px rgb(0 0 0 / 0.4); cursor: pointer;
  }
  .note { margin: 4px 0 12px; color: var(--muted); }
  .buttons { display: flex; gap: 8px; flex-wrap: wrap; }
  .path { display: flex; align-items: center; gap: 8px; margin: 12px 0 0; color: var(--faint); font-size: 12px; user-select: text; }
  .path span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .about { display: flex; align-items: center; gap: 10px; padding-top: 14px; border-top: 1px solid var(--line); color: var(--faint); font-size: 12px; }
  .jp { font-family: var(--font-jp); font-weight: 700; color: var(--muted); font-size: 14px; }
  .keys { margin-left: auto; display: flex; align-items: center; gap: 4px; }
</style>
