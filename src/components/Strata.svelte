<script lang="ts">
  import { app } from "../lib/state.svelte";
  import { ui } from "../lib/ui.svelte";
  import { addDays, hm, overlap, timeOf, words } from "../lib/time";
  import Icon from "./Icon.svelte";

  const MAX_LAYERS = 7;

  let dayEnd = $derived(addDays(app.today, 1));
  // Newest on top, like sediment.
  let todays = $derived(
    app.live
      .filter((e) => e.end > app.today && e.start < dayEnd)
      .map((e) => ({ ...e, ms: overlap(e.start, e.end, app.today, dayEnd) }))
      .sort((a, b) => b.start - a.start),
  );
  let total = $derived(todays.reduce((s, e) => s + e.ms, 0));
  let shown = $derived(todays.slice(0, MAX_LAYERS));
  let hidden = $derived(todays.slice(MAX_LAYERS));
  let longest = $derived(Math.max(30 * 60_000, ...shown.map((e) => e.ms)));

  const thickness = (ms: number) => Math.round(12 + (ms / longest) * 24);
  const reach = (ms: number) => 14 + (ms / longest) * 50;

  function open(id: string) {
    if (id === "running") ui.entry = { mode: "running" };
    else {
      const e = app.data.entries.find((x) => x.id === id);
      if (e) ui.entry = { mode: "edit", entry: e };
    }
  }

  function add() {
    const end = Math.floor(app.now / 300_000) * 300_000;
    ui.entry = { mode: "new", context: app.lastContext(), start: end - 3_600_000, end, note: "" };
  }
</script>

<section class="strata">
  <header>
    <span class="label">Today, layer by layer</span>
    <span class="total num">{hm(total)}</span>
  </header>

  <div class="layers">
    {#each shown as e (e.id)}
      {@const live = e.id === "running"}
      <button class="layer" class:live onclick={() => open(e.id)} title="{timeOf(e.start)} – {live ? 'now' : timeOf(e.end)}">
        <span class="bar" style:height="{thickness(e.ms)}px" style:width="{reach(e.ms)}%" style:--c={app.color(e.context)}></span>
        <span class="tag">
          <span class="who">{app.name(e.context)}</span>
          <span class="num">{hm(e.ms)}{live ? " · now" : ""}</span>
        </span>
      </button>
    {:else}
      <div class="empty">
        <span class="bar ghost"></span>
        <p>Nothing has settled yet today. Start the timer, or add something you did earlier.</p>
      </div>
    {/each}
    {#if hidden.length}
      <button class="more" onclick={() => { app.day = app.today; app.view = "timeline"; }}>
        <span class="sediment"></span>
        {hidden.length} earlier · {hm(hidden.reduce((s, e) => s + e.ms, 0))}
      </button>
    {/if}
  </div>

  <footer>
    <button class="btn sm ghost" onclick={add}><Icon name="plus" size={13} /> Add entry</button>
    {#if app.data.settings.focusEnabled && app.focused > 0}
      <span class="focus">{words(app.focused)} focused since your last break</span>
    {/if}
  </footer>
</section>

<style>
  .strata { display: flex; flex-direction: column; min-width: 0; }
  header { display: flex; align-items: baseline; justify-content: space-between; }
  .total { font-size: 22px; font-weight: 500; }

  .layers { display: flex; flex-direction: column; gap: 3px; margin-top: 16px; }
  .layer { display: flex; align-items: center; gap: 14px; text-align: left; border-radius: 9px; }
  .bar {
    display: block; flex: none; border-radius: 8px; background: var(--c);
    transition: width 500ms cubic-bezier(0.2, 0.7, 0.3, 1), height 500ms cubic-bezier(0.2, 0.7, 0.3, 1), filter 120ms;
  }
  .layer:hover .bar { filter: brightness(1.12); }
  .layer.live .bar {
    background: linear-gradient(90deg, var(--c), color-mix(in srgb, var(--c) 70%, white));
    box-shadow: 0 0 26px color-mix(in srgb, var(--c) 40%, transparent);
  }
  .tag { display: flex; gap: 7px; flex: 1; min-width: 90px; font-size: 12.5px; white-space: nowrap; }
  .who { color: var(--muted); overflow: hidden; text-overflow: ellipsis; }
  .tag .num { color: var(--faint); }
  .layer.live .who { color: var(--text); }
  .layer.live .num { color: var(--dim); }

  .more { display: flex; align-items: center; gap: 14px; margin-top: 3px; color: var(--faint); font-size: 12.5px; text-align: left; }
  .more:hover { color: var(--text); }
  .sediment { width: 22%; height: 8px; border-radius: 5px; background: repeating-linear-gradient(90deg, #3a3733 0 6px, #2e2c29 6px 10px); }

  .empty { display: grid; gap: 14px; }
  .bar.ghost { width: 70%; height: 30px; background: none; border: 1px dashed var(--line-strong); }
  .empty p { margin: 0; max-width: 300px; color: var(--faint); font-size: 12.5px; }

  footer { display: flex; align-items: center; gap: 12px; margin-top: 14px; margin-left: -12px; }
  .focus { font-size: 12px; color: var(--faint); }
</style>
