<script lang="ts">
  import { onMount, tick } from "svelte";
  import { app, run } from "../lib/state.svelte";
  import { ui } from "../lib/ui.svelte";
  import { api } from "../lib/api";
  import { HOUR, MIN, addDays, hm, longDay, overlap, startOfDay, startOfWeek, timeOf, weekday } from "../lib/time";
  import type { Entry } from "../lib/types";
  import Icon from "../components/Icon.svelte";

  const PX = 64; // pixels per hour
  const SNAP = 5 * MIN;

  let scroller: HTMLDivElement;
  let canvas: HTMLDivElement;

  let dayEnd = $derived(addDays(app.day, 1));
  let isToday = $derived(app.day === app.today);

  let week = $derived.by(() => {
    const start = startOfWeek(app.day, app.data.settings.weekStart);
    return Array.from({ length: 7 }, (_, i) => {
      const from = addDays(start, i);
      const to = addDays(start, i + 1);
      let ms = 0;
      for (const e of app.live) ms += overlap(e.start, e.end, from, to);
      return { from, ms };
    });
  });
  let weekMax = $derived(Math.max(6 * HOUR, ...week.map((d) => d.ms)));

  // ----- drag state -----------------------------------------------------------
  type Drag = { kind: "create" | "move" | "start" | "end"; id?: string; y0: number; t0: number; start: number; end: number; moved: boolean };
  let drag = $state<Drag | null>(null);

  let dayEntries = $derived(app.live.filter((e) => e.end > app.day && e.start < dayEnd));
  let total = $derived(dayEntries.reduce((s, e) => s + overlap(e.start, e.end, app.day, dayEnd), 0));

  /** Entries with drag preview applied, laid out in columns where they overlap. */
  let blocks = $derived.by(() => {
    const list = dayEntries.map((e) =>
      drag && drag.id === e.id && drag.kind !== "create" ? { ...e, start: drag.start, end: drag.end } : e,
    );
    list.sort((a, b) => a.start - b.start || b.end - a.end);
    const out: { e: Entry; col: number; cols: number }[] = [];
    let cluster: { e: Entry; col: number; cols: number }[] = [];
    let colsEnd: number[] = [];
    let clusterEnd = -Infinity;
    const flush = () => {
      for (const b of cluster) b.cols = colsEnd.length;
      out.push(...cluster);
      cluster = [];
      colsEnd = [];
    };
    for (const e of list) {
      if (e.start >= clusterEnd) flush();
      let col = colsEnd.findIndex((end) => end <= e.start);
      if (col < 0) { col = colsEnd.length; colsEnd.push(e.end); } else colsEnd[col] = e.end;
      cluster.push({ e, col, cols: 1 });
      clusterEnd = Math.max(clusterEnd, e.end);
    }
    flush();
    return out;
  });

  const y = (t: number) => ((Math.max(t, app.day) - app.day) / HOUR) * PX;
  const snap = (t: number) => Math.round(t / SNAP) * SNAP;

  function timeAt(clientY: number) {
    const r = canvas.getBoundingClientRect();
    const t = app.day + ((clientY - r.top) / PX) * HOUR;
    return Math.min(dayEnd, Math.max(app.day, t));
  }

  function downEmpty(e: PointerEvent) {
    if (e.button !== 0 || e.target !== canvas) return;
    const t = snap(timeAt(e.clientY));
    drag = { kind: "create", y0: e.clientY, t0: t, start: t, end: t, moved: false };
    canvas.setPointerCapture(e.pointerId);
  }

  function downEntry(e: PointerEvent, entry: Entry, kind: "move" | "start" | "end") {
    if (e.button !== 0) return;
    e.stopPropagation();
    if (entry.id === "running") {
      ui.entry = { mode: "running" };
      return;
    }
    drag = { kind, id: entry.id, y0: e.clientY, t0: timeAt(e.clientY), start: entry.start, end: entry.end, moved: false };
    canvas.setPointerCapture(e.pointerId);
  }

  function moveDrag(e: PointerEvent) {
    if (!drag) return;
    if (Math.abs(e.clientY - drag.y0) > 3) drag.moved = true;
    if (!drag.moved) return;
    const t = timeAt(e.clientY);
    const orig = drag.id ? app.data.entries.find((x) => x.id === drag!.id) : null;
    if (drag.kind === "create") {
      const s = snap(t);
      drag.start = Math.min(drag.t0, s);
      drag.end = Math.max(drag.t0, s);
    } else if (orig) {
      const delta = snap(t - drag.t0);
      if (drag.kind === "move") { drag.start = orig.start + delta; drag.end = orig.end + delta; }
      else if (drag.kind === "start") drag.start = Math.min(snap(t), orig.end - SNAP);
      else drag.end = Math.max(snap(t), orig.start + SNAP);
    }
  }

  function upDrag() {
    const d = drag;
    drag = null;
    if (!d) return;
    if (d.kind === "create") {
      if (d.moved && d.end - d.start >= SNAP) {
        ui.entry = { mode: "new", context: app.lastContext(), start: d.start, end: d.end, note: "" };
      } else if (!d.moved) {
        const s = Math.floor(d.t0 / (15 * MIN)) * 15 * MIN;
        ui.entry = { mode: "new", context: app.lastContext(), start: s, end: s + 30 * MIN, note: "" };
      }
      return;
    }
    const orig = app.data.entries.find((x) => x.id === d.id);
    if (!orig) return;
    if (!d.moved) ui.entry = { mode: "edit", entry: orig };
    else if (d.start !== orig.start || d.end !== orig.end) run(api.updateEntry(orig.id, orig.context, d.start, d.end, orig.note));
  }

  function go(n: number) {
    app.day = addDays(app.day, n);
  }

  async function scrollToContent() {
    await tick();
    if (!scroller) return;
    const first = dayEntries.length ? Math.min(...dayEntries.map((e) => e.start)) : null;
    const target = isToday ? Math.min(app.now - 3 * HOUR, first ?? Infinity) : (first ?? app.day + 8 * HOUR);
    scroller.scrollTo({ top: Math.max(0, y(target) - 40), behavior: "instant" as ScrollBehavior });
  }

  onMount(scrollToContent);
  let lastDay = app.day;
  $effect(() => {
    if (app.day !== lastDay) {
      lastDay = app.day;
      scrollToContent();
    }
  });

  function keys(e: KeyboardEvent) {
    if (ui.anyOpen || e.target instanceof HTMLInputElement) return;
    if (e.key === "ArrowLeft") go(-1);
    else if (e.key === "ArrowRight") go(1);
    else if (e.key.toLowerCase() === "t") app.day = app.today;
  }

  function addEntry() {
    const base = isToday ? Math.floor(app.now / SNAP) * SNAP : app.day + 10 * HOUR;
    ui.entry = { mode: "new", context: app.lastContext(), start: base - HOUR, end: base, note: "" };
  }
</script>

<svelte:window onkeydown={keys} />

<div class="timeline">
  <header>
    <div class="nav">
      <button class="icon-btn" onclick={() => go(-1)} aria-label="Previous day"><Icon name="left" size={16} /></button>
      <button class="icon-btn" onclick={() => go(1)} aria-label="Next day"><Icon name="right" size={16} /></button>
    </div>
    <h2>{longDay(app.day)}</h2>
    {#if !isToday}<button class="btn small ghost" onclick={() => (app.day = startOfDay(app.now))}>Today</button>{/if}
    <div class="grow"></div>
    <span class="total">Tracked <b class="num">{hm(total)}</b></span>
    <button class="btn small" onclick={addEntry}><Icon name="plus" size={14} /> Add entry</button>
  </header>

  <div class="week">
    {#each week as d (d.from)}
      <button class="day" class:on={d.from === app.day} class:today={d.from === app.today} onclick={() => (app.day = d.from)}>
        <span class="wd">{weekday(d.from)} <span class="dn">{new Date(d.from).getDate()}</span></span>
        <span class="dt num">{hm(d.ms)}</span>
        <span class="meter"><span style:width="{(d.ms / weekMax) * 100}%"></span></span>
      </button>
    {/each}
  </div>

  <div class="panel board">
    <div class="scroller" bind:this={scroller}>
      <div class="grid" style:height="{24 * PX}px">
        <div class="gutter">
          {#each Array(24) as _, h}
            <span class="hour num" style:top="{h * PX}px">{h === 0 ? "" : timeOf(app.day + h * HOUR)}</span>
          {/each}
        </div>
        <div
          class="canvas"
          bind:this={canvas}
          role="grid"
          tabindex="-1"
          onpointerdown={downEmpty}
          onpointermove={moveDrag}
          onpointerup={upDrag}
          onpointercancel={() => (drag = null)}
          class:creating={drag?.kind === "create"}
        >
          {#each Array(24) as _, h}
            <div class="line" style:top="{h * PX}px"></div>
          {/each}

          {#each blocks as b (b.e.id)}
            {@const e = b.e}
            {@const top = y(e.start)}
            {@const height = Math.max(6, y(Math.min(e.end, dayEnd)) - top)}
            <div
              class="block"
              class:live={e.id === "running"}
              class:compact={height < 38}
              class:dragging={drag?.id === e.id && drag.moved}
              style:top="{top}px"
              style:height="{height}px"
              style:left="calc({(b.col / b.cols) * 100}% + 4px)"
              style:width="calc({100 / b.cols}% - 8px)"
              style:--c={app.color(e.context)}
              role="button"
              tabindex="0"
              onpointerdown={(ev) => downEntry(ev, e, "move")}
            >
              {#if e.id !== "running"}
                <span class="edge top" role="presentation" onpointerdown={(ev) => downEntry(ev, e, "start")}></span>
                <span class="edge bottom" role="presentation" onpointerdown={(ev) => downEntry(ev, e, "end")}></span>
              {/if}
              <span class="b-name">{app.name(e.context)}</span>
              <span class="b-time num">{timeOf(e.start)} – {e.id === "running" ? "now" : timeOf(e.end)} · {hm(e.end - e.start)}</span>
              {#if e.note && height >= 56}<span class="b-note">{e.note}</span>{/if}
            </div>
          {/each}

          {#if drag?.kind === "create" && drag.moved}
            <div class="ghost" style:top="{y(drag.start)}px" style:height="{y(drag.end) - y(drag.start)}px">
              <span class="num">{timeOf(drag.start)} – {timeOf(drag.end)} · {hm(drag.end - drag.start)}</span>
            </div>
          {/if}

          {#if isToday}
            <div class="now" style:top="{y(app.now)}px"><span class="num">{timeOf(app.now)}</span></div>
          {/if}
        </div>
      </div>
    </div>
    {#if dayEntries.length === 0}
      <p class="hint">Drag across the day to add an entry.</p>
    {/if}
  </div>
</div>

<style>
  .timeline { height: 100%; display: grid; grid-template-rows: auto auto minmax(0, 1fr); gap: 14px; padding: 4px 20px 20px; }
  header { display: flex; align-items: center; gap: 10px; }
  .nav { display: flex; gap: 2px; margin-left: -6px; }
  h2 { margin: 0; font-size: 19px; font-weight: 600; letter-spacing: -0.005em; }
  .grow { flex: 1; }
  .total { color: var(--faint); margin-right: 6px; }
  .total b { color: var(--text); font-weight: 600; margin-left: 4px; }

  .week { display: grid; grid-template-columns: repeat(7, 1fr); gap: 8px; }
  .day {
    display: grid; gap: 4px; padding: 10px 12px; border-radius: 12px; text-align: left;
    background: var(--surface); border: 1px solid var(--line);
    transition: background 120ms, border-color 120ms;
  }
  .day:hover { background: var(--raised); }
  .day.on { border-color: color-mix(in srgb, var(--accent) 45%, transparent); background: var(--raised); }
  .wd { font-size: 12px; color: var(--faint); }
  .dn { color: var(--muted); }
  .day.today .wd, .day.today .dn { color: var(--accent-text); }
  .dt { font-size: 15px; font-weight: 500; }
  .meter { height: 3px; border-radius: 3px; background: var(--bg); overflow: hidden; }
  .meter span { display: block; height: 100%; background: color-mix(in srgb, var(--accent) 60%, #555); border-radius: 3px; }
  .day.on .meter span { background: var(--accent); }

  .board { position: relative; overflow: hidden; min-height: 0; }
  .scroller { height: 100%; overflow-y: auto; }
  .grid { position: relative; display: grid; grid-template-columns: 64px 1fr; margin: 10px 0; }
  .gutter { position: relative; }
  .hour { position: absolute; right: 12px; transform: translateY(-50%); font-size: 11px; color: var(--faint); }
  .canvas { position: relative; margin-right: 14px; cursor: crosshair; touch-action: none; }
  .line { position: absolute; left: 0; right: 0; height: 1px; background: var(--line); pointer-events: none; }

  .block {
    position: absolute; overflow: hidden; cursor: grab;
    display: grid; align-content: start; gap: 1px; padding: 6px 10px;
    border-radius: 8px;
    background: color-mix(in srgb, var(--c) 17%, var(--surface));
    border: 1px solid color-mix(in srgb, var(--c) 28%, transparent);
    box-shadow: inset 3px 0 0 var(--c);
    transition: box-shadow 120ms, background 120ms;
  }
  .block:hover { background: color-mix(in srgb, var(--c) 24%, var(--surface)); }
  .block.dragging { cursor: grabbing; z-index: 5; box-shadow: inset 3px 0 0 var(--c), 0 8px 24px rgb(0 0 0 / 0.4); }
  .block.live {
    cursor: pointer;
    background: linear-gradient(to bottom, color-mix(in srgb, var(--c) 20%, var(--surface)), color-mix(in srgb, var(--c) 10%, var(--surface)));
    border-bottom-style: dashed;
  }
  .block.compact { padding-top: 2px; padding-bottom: 2px; grid-auto-flow: column; justify-content: start; gap: 10px; align-items: center; }
  .b-name { font-weight: 600; font-size: 12.5px; line-height: 1.35; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .b-time { font-size: 11.5px; color: color-mix(in srgb, var(--c) 45%, var(--muted)); white-space: nowrap; }
  .b-note { font-size: 12px; color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .edge { position: absolute; left: 0; right: 0; height: 7px; cursor: ns-resize; z-index: 2; }
  .edge.top { top: -2px; }
  .edge.bottom { bottom: -2px; }

  .ghost {
    position: absolute; left: 4px; right: 4px; border-radius: 8px; pointer-events: none;
    background: var(--accent-soft); border: 1px dashed color-mix(in srgb, var(--accent) 60%, transparent);
    display: grid; place-items: center; color: var(--accent-text); font-size: 12px; font-weight: 500;
  }

  .now { position: absolute; left: -6px; right: 0; height: 2px; background: var(--accent); pointer-events: none; z-index: 4; }
  .now::before { content: ""; position: absolute; left: 0; top: -3px; width: 8px; height: 8px; border-radius: 50%; background: var(--accent); }
  .now span {
    position: absolute; right: 6px; top: -9px; padding: 1px 6px; border-radius: 6px;
    background: var(--accent); color: #17110f; font-size: 10.5px; font-weight: 600;
  }

  .hint { position: absolute; bottom: 14px; left: 0; right: 0; margin: 0; text-align: center; color: var(--faint); pointer-events: none; }
</style>
