<script lang="ts">
  import { app } from "../lib/state.svelte";
  import { ui } from "../lib/ui.svelte";
  import { DAY, addDays, hm, overlap, startOfWeek, timeOf, weekday, words } from "../lib/time";
  import Icon from "./Icon.svelte";

  let dayEnd = $derived(addDays(app.today, 1));
  let todays = $derived(
    app.live.filter((e) => e.end > app.today && e.start < dayEnd).sort((a, b) => b.start - a.start),
  );
  let total = $derived(todays.reduce((s, e) => s + overlap(e.start, e.end, app.today, dayEnd), 0));
  let span = $derived(dayEnd - app.today);

  // Ribbon window: 6:00–24:00 unless something happened earlier.
  let ribbonStart = $derived.by(() => {
    const first = todays.length ? Math.min(...todays.map((e) => Math.max(e.start, app.today))) : Infinity;
    const six = app.today + 6 * 3_600_000;
    return first < six ? app.today : six;
  });

  let week = $derived.by(() => {
    const start = startOfWeek(app.today, app.data.settings.weekStart);
    const days = Array.from({ length: 7 }, (_, i) => {
      const from = addDays(start, i);
      const to = addDays(start, i + 1);
      let ms = 0;
      for (const e of app.live) ms += overlap(e.start, e.end, from, to);
      return { from, ms, today: from === app.today, future: from > app.today };
    });
    const max = Math.max(4 * 3_600_000, ...days.map((d) => d.ms));
    return { days, max, total: days.reduce((s, d) => s + d.ms, 0) };
  });

  function openEntry(id: string) {
    if (id === "running") ui.entry = { mode: "running" };
    else {
      const e = app.data.entries.find((x) => x.id === id);
      if (e) ui.entry = { mode: "edit", entry: e };
    }
  }

  function addEntry() {
    const end = Math.floor(app.now / 300_000) * 300_000;
    ui.entry = { mode: "new", context: app.lastContext(), start: end - 3_600_000, end, note: "" };
  }

  function showDay(t: number) {
    app.day = t;
    app.view = "timeline";
  }
</script>

<aside>
  <section class="panel today">
    <div class="head">
      <span class="label">Today</span>
      <button class="icon-btn" title="Add an entry (Ctrl N)" onclick={addEntry}><Icon name="plus" size={16} /></button>
    </div>
    <div class="big num">{hm(total)}</div>
    <p class="caption">{todays.length === 0 ? "Nothing tracked yet" : `${todays.length} ${todays.length === 1 ? "entry" : "entries"}`}</p>

    <button class="ribbon" onclick={() => showDay(app.today)} title="Open in timeline">
      {#each todays as e (e.id)}
        {@const s = Math.max(e.start, ribbonStart)}
        {#if e.end > ribbonStart}
          <span
            class="seg"
            class:live={e.id === "running"}
            style:left="{((s - ribbonStart) / (dayEnd - ribbonStart)) * 100}%"
            style:width="max(3px, {((Math.min(e.end, dayEnd) - s) / (dayEnd - ribbonStart)) * 100}%)"
            style:--c={app.color(e.context)}
          ></span>
        {/if}
      {/each}
      <span class="nowline" style:left="{((app.now - ribbonStart) / (dayEnd - ribbonStart)) * 100}%"></span>
    </button>
    <div class="ticks num">
      <span>{ribbonStart === app.today ? "0" : "6"}</span><span>12</span><span>18</span><span>24</span>
    </div>

    <div class="entries">
      {#each todays.slice(0, 7) as e (e.id)}
        <button class="entry" onclick={() => openEntry(e.id)}>
          <span class="dot" style:--c={app.color(e.context)}></span>
          <span class="what">
            <span class="ctx">{app.name(e.context)}</span>
            {#if e.note}<span class="note">{e.note}</span>{/if}
          </span>
          <span class="when num">{timeOf(e.start)}{#if e.id !== "running"}–{timeOf(e.end)}{/if}</span>
          <span class="dur num" class:live={e.id === "running"}>{hm(e.end - e.start)}</span>
        </button>
      {/each}
      {#if todays.length > 7}
        <button class="more" onclick={() => showDay(app.today)}>{todays.length - 7} more in the timeline</button>
      {/if}
    </div>
  </section>

  <section class="panel week">
    <div class="head">
      <span class="label">This week</span>
      <span class="wk num">{words(week.total)}</span>
    </div>
    <div class="bars">
      {#each week.days as d (d.from)}
        <button class="bar" class:today={d.today} class:future={d.future} onclick={() => showDay(d.from)} title="{weekday(d.from)} · {hm(d.ms)}">
          <span class="col"><span class="fill" style:height="{Math.max(d.ms ? 4 : 0, (d.ms / week.max) * 100)}%"></span></span>
          <span class="wd">{weekday(d.from).slice(0, 2)}</span>
        </button>
      {/each}
    </div>
  </section>
</aside>

<style>
  aside { display: grid; grid-template-rows: 1fr auto; gap: 16px; min-height: 0; }
  .panel { padding: 16px 18px; min-height: 0; }
  .today { display: flex; flex-direction: column; overflow: hidden; }
  .head { display: flex; align-items: center; justify-content: space-between; height: 24px; }
  .head .icon-btn { margin-right: -8px; }
  .big { font-family: var(--font-display); font-size: 40px; font-weight: 300; line-height: 1.1; margin-top: 6px; letter-spacing: -0.01em; }
  .caption { margin: 0 0 14px; color: var(--faint); font-size: 12.5px; }

  .ribbon { position: relative; display: block; width: 100%; height: 10px; border-radius: 5px; background: var(--bg); overflow: hidden; }
  .ribbon .seg { position: absolute; top: 0; bottom: 0; background: var(--c); border-radius: 2px; }
  .ribbon .seg.live { opacity: 0.85; }
  .nowline { position: absolute; top: 0; bottom: 0; width: 2px; margin-left: -1px; background: var(--text); opacity: 0.5; }
  .ticks { display: flex; justify-content: space-between; margin: 5px 0 12px; font-size: 10.5px; color: var(--faint); }

  .entries { display: grid; gap: 1px; overflow-y: auto; margin: 0 -8px; min-height: 0; }
  .entry { display: flex; align-items: center; gap: 10px; padding: 8px; border-radius: 9px; text-align: left; }
  .entry:hover { background: var(--hover); }
  .what { flex: 1; min-width: 0; display: grid; }
  .ctx, .note { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ctx { font-weight: 500; }
  .note { color: var(--faint); font-size: 12px; }
  .when { color: var(--faint); font-size: 12px; }
  .dur { min-width: 38px; text-align: right; font-weight: 500; }
  .dur.live { color: var(--accent-text); }
  .more { padding: 8px; color: var(--faint); font-size: 12.5px; border-radius: 8px; }
  .more:hover { color: var(--text); background: var(--hover); }

  .wk { color: var(--muted); font-weight: 500; }
  .bars { display: grid; grid-template-columns: repeat(7, 1fr); gap: 6px; margin-top: 12px; }
  .bar { display: grid; gap: 6px; justify-items: center; }
  .col { position: relative; width: 100%; height: 64px; border-radius: 7px; background: var(--bg); overflow: hidden; display: flex; align-items: flex-end; }
  .fill { width: 100%; background: color-mix(in srgb, var(--accent) 45%, #3a3a44); border-radius: 7px 7px 3px 3px; transition: height 300ms; }
  .bar.today .fill { background: var(--accent); }
  .bar:hover .col { background: var(--hover); }
  .wd { font-size: 11px; color: var(--faint); }
  .bar.today .wd { color: var(--accent-text); font-weight: 600; }
  .bar.future { opacity: 0.5; }
</style>
