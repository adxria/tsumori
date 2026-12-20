<script lang="ts">
  import { onMount } from "svelte";
  import { fly } from "svelte/transition";
  import { app, toasts } from "./lib/state.svelte";
  import { ui } from "./lib/ui.svelte";
  import { api, listen } from "./lib/api";
  import { chime } from "./lib/sound";
  import TitleBar from "./components/TitleBar.svelte";
  import Track from "./views/Track.svelte";
  import Timeline from "./views/Timeline.svelte";
  import Insights from "./views/Insights.svelte";
  import EntryDialog from "./components/EntryDialog.svelte";
  import ContextDialog from "./components/ContextDialog.svelte";
  import DeleteDialog from "./components/DeleteDialog.svelte";
  import Palette from "./components/Palette.svelte";
  import SettingsDialog from "./components/SettingsDialog.svelte";

  onMount(async () => {
    await app.init();
    await listen("break-ended", () => {
      if (app.data.settings.sound) chime();
    });
    requestAnimationFrame(() => api.ready());
  });

  function keys(e: KeyboardEvent) {
    const typing = e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement;
    if (e.ctrlKey && e.key.toLowerCase() === "k") {
      e.preventDefault();
      ui.palette = !ui.palette;
      return;
    }
    if (ui.anyOpen || typing) return;
    if (e.ctrlKey && e.key === ",") { e.preventDefault(); ui.settings = true; }
    else if (e.ctrlKey && e.key.toLowerCase() === "n") {
      e.preventDefault();
      const end = Math.floor(Date.now() / 300_000) * 300_000;
      ui.entry = { mode: "new", context: app.lastContext(), start: end - 3_600_000, end, note: "" };
    }
    else if (e.key === "1" && !e.ctrlKey) app.view = "track";
    else if (e.key === "2" && !e.ctrlKey) app.view = "timeline";
    else if (e.key === "3" && !e.ctrlKey) app.view = "insights";
  }
</script>

<svelte:window onkeydown={keys} />

<div class="shell" style:--accent={app.accent}>
  <TitleBar />
  <main>
    {#if app.loaded}
      {#if app.view === "track"}<Track />
      {:else if app.view === "timeline"}<Timeline />
      {:else}<Insights />{/if}
    {/if}
  </main>

  {#if ui.entry}<EntryDialog draft={ui.entry} />{/if}
  {#if ui.context}<ContextDialog draft={ui.context} />{/if}
  {#if ui.deleting}<DeleteDialog id={ui.deleting} />{/if}
  {#if ui.palette}<Palette />{/if}
  {#if ui.settings}<SettingsDialog />{/if}

  <div class="toasts">
    {#each toasts as t (t.id)}
      <div class="toast" class:error={t.kind === "error"} transition:fly={{ y: 12, duration: 180 }}>{t.text}</div>
    {/each}
  </div>
</div>

<style>
  .shell {
    /* Re-derived here so they follow the live accent, not the default. */
    --accent-soft: color-mix(in srgb, var(--accent) 16%, transparent);
    --accent-text: color-mix(in srgb, var(--accent) 70%, white);
    height: 100%;
    display: grid;
    grid-template-rows: auto 1fr;
    background:
      radial-gradient(1200px 500px at 15% -10%, color-mix(in srgb, var(--accent) 7%, transparent), transparent 60%),
      var(--bg);
  }
  main { min-height: 0; overflow: hidden; }
  .toasts {
    position: fixed; bottom: 20px; left: 50%; transform: translateX(-50%);
    display: grid; gap: 8px; z-index: 80; pointer-events: none;
  }
  .toast {
    padding: 10px 16px; border-radius: 12px; background: #26262d; border: 1px solid var(--line-strong);
    box-shadow: var(--shadow-lg); font-weight: 500; max-width: 460px; text-align: center;
  }
  .toast.error { background: #3a1f22; border-color: #5a2a2f; color: #ffc9c9; }
</style>
