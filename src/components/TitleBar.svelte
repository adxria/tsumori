<script lang="ts">
  import { app, type View } from "../lib/state.svelte";
  import { ui } from "../lib/ui.svelte";
  import { windowControl } from "../lib/api";
  import { clock } from "../lib/time";
  import Icon from "./Icon.svelte";
  import Mark from "./Mark.svelte";

  const tabs: { id: View; label: string }[] = [
    { id: "track", label: "Track" },
    { id: "timeline", label: "Timeline" },
    { id: "insights", label: "Insights" },
  ];

  let elapsed = $derived(app.data.running ? clock(app.now - app.data.running.start) : null);
</script>

<header data-tauri-drag-region>
  <div class="brand" data-tauri-drag-region>
    <Mark size={18} />
    <span class="name" data-tauri-drag-region>積もり</span>
  </div>

  <nav>
    {#each tabs as t}
      <button class:on={app.view === t.id} onclick={() => (app.view = t.id)}>{t.label}</button>
    {/each}
  </nav>

  <div class="grow" data-tauri-drag-region></div>

  {#if elapsed && app.view !== "track"}
    <button class="pill" onclick={() => (app.view = "track")} title="Currently tracking">
      <span class="dot live" style:--c={app.color(app.data.running?.context)}></span>
      <span class="pill-name">{app.name(app.data.running?.context)}</span>
      <span class="num">{elapsed[0]}<span class="sec">:{elapsed[1]}</span></span>
    </button>
  {/if}

  <button class="search" onclick={() => (ui.palette = true)} title="Switch context">
    <Icon name="search" size={14} />
    <span>Switch to…</span>
    <span class="kbd">Ctrl K</span>
  </button>
  <button class="icon-btn" onclick={() => (ui.settings = true)} title="Settings (Ctrl ,)"><Icon name="gear" size={16} /></button>

  <div class="win">
    <button onclick={() => windowControl("minimize")} aria-label="Minimize"><Icon name="minimize" size={14} stroke={1.3} /></button>
    <button onclick={() => windowControl("maximize")} aria-label="Maximize"><Icon name="maximize" size={12} stroke={1.3} /></button>
    <button class="close" onclick={() => windowControl("close")} aria-label="Close"><Icon name="close" size={14} stroke={1.3} /></button>
  </div>
</header>

<style>
  header {
    height: 52px;
    display: flex;
    align-items: center;
    gap: 6px;
    padding-left: 18px;
  }
  .brand { display: flex; align-items: center; gap: 9px; margin-right: 22px; }
  .name {
    font-family: var(--font-jp);
    font-size: 17px;
    font-weight: 700;
    letter-spacing: 0.06em;
  }
  nav { display: flex; gap: 2px; }
  nav button {
    height: 30px; padding: 0 12px; border-radius: 8px;
    color: var(--muted); font-weight: 500;
    transition: color 120ms, background 120ms;
  }
  nav button:hover { color: var(--text); }
  nav button.on { color: var(--text); background: var(--hover); }
  .grow { flex: 1; align-self: stretch; }

  .pill {
    display: flex; align-items: center; gap: 8px;
    height: 30px; padding: 0 12px; border-radius: 15px; margin-right: 4px;
    background: var(--accent-soft); color: var(--accent-text); font-weight: 500;
  }
  .pill-name { max-width: 160px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .sec { opacity: 0.55; }
  .live { animation: pulse 2s ease-in-out infinite; }
  @keyframes pulse { 50% { opacity: 0.35; } }

  .search {
    display: flex; align-items: center; gap: 8px;
    height: 30px; padding: 0 6px 0 10px; border-radius: 8px;
    color: var(--faint); border: 1px solid var(--line);
    transition: border-color 120ms, color 120ms;
  }
  .search:hover { color: var(--muted); border-color: var(--line-strong); }
  .search span:not(.kbd) { padding-right: 18px; }

  .win { display: flex; align-self: stretch; margin-left: 8px; }
  .win button {
    width: 46px; display: grid; place-items: center; color: var(--muted);
    transition: background 100ms, color 100ms;
  }
  .win button:hover { background: rgb(255 255 255 / 0.06); color: var(--text); }
  .win .close:hover { background: #c42b1c; color: #fff; }
</style>
