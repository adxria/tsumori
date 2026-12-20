<script lang="ts">
  import { app, type View } from "../lib/state.svelte";
  import { ui } from "../lib/ui.svelte";
  import { windowControl } from "../lib/api";
  import { clock } from "../lib/time";
  import Icon from "./Icon.svelte";

  const tabs: { id: View; label: string }[] = [
    { id: "track", label: "Track" },
    { id: "timeline", label: "Timeline" },
    { id: "insights", label: "Insights" },
  ];

  let elapsed = $derived(app.data.running ? clock(app.now - app.data.running.start) : null);
</script>

<header data-tauri-drag-region>
  <span class="logo" data-tauri-drag-region>積もり</span>

  <nav>
    {#each tabs as t}
      <button class:on={app.view === t.id} onclick={() => (app.view = t.id)}>{t.label}</button>
    {/each}
  </nav>

  <div class="grow" data-tauri-drag-region></div>

  {#if elapsed && app.view !== "track"}
    <button class="now" onclick={() => (app.view = "track")} title="Back to the timer">
      <span class="dot" style:--c={app.color(app.data.running?.context)}></span>
      <span class="who">{app.name(app.data.running?.context)}</span>
      <span class="num">{elapsed[0]}<span class="sec">:{elapsed[1]}</span></span>
    </button>
  {/if}

  <button class="hint" onclick={() => (ui.palette = true)} title="Switch context or run a command">
    <span class="kbd">Ctrl K</span> to switch
  </button>
  <button class="icon-btn" onclick={() => (ui.settings = true)} title="Settings (Ctrl ,)" aria-label="Settings"><Icon name="gear" size={16} /></button>

  <div class="win">
    <button onclick={() => windowControl("minimize")} aria-label="Minimize"><Icon name="minimize" size={13} stroke={1.2} /></button>
    <button onclick={() => windowControl("maximize")} aria-label="Maximize"><Icon name="maximize" size={11} stroke={1.2} /></button>
    <button class="close" onclick={() => windowControl("close")} aria-label="Close"><Icon name="close" size={13} stroke={1.2} /></button>
  </div>
</header>

<style>
  header { height: 48px; display: flex; align-items: center; gap: 8px; padding-left: 28px; }
  .logo { font-family: var(--font-jp); font-weight: 700; font-size: 17px; letter-spacing: 0.08em; margin-right: 24px; }
  nav { display: flex; gap: 22px; }
  nav button {
    padding: 4px 0 3px; color: var(--dim); font-weight: 500; font-size: 13.5px;
    border-bottom: 1.5px solid transparent; transition: color 120ms, border-color 200ms;
  }
  nav button:hover { color: var(--text); }
  nav button.on { color: var(--text); border-color: var(--accent); }
  .grow { flex: 1; align-self: stretch; }

  .now { display: flex; align-items: center; gap: 8px; height: 30px; padding: 0 12px; border-radius: 15px; font-size: 13px; color: var(--soft); }
  .now:hover { background: var(--hover); }
  .who { max-width: 160px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .sec { color: var(--faint); }

  .hint { display: flex; align-items: center; gap: 7px; height: 30px; padding: 0 10px; border-radius: 15px; color: var(--faint); font-size: 12.5px; }
  .hint:hover { color: var(--muted); background: var(--hover); }

  .win { display: flex; align-self: stretch; margin-left: 6px; }
  .win button { width: 46px; display: grid; place-items: center; color: var(--dim); transition: background 100ms, color 100ms; }
  .win button:hover { background: rgb(255 255 255 / 0.06); color: var(--text); }
  .win .close:hover { background: #c42b1c; color: #fff; }
</style>
