<script lang="ts">
  import { flip } from "svelte/animate";
  import { app, run } from "../lib/state.svelte";
  import { ui } from "../lib/ui.svelte";
  import { api } from "../lib/api";
  import { addDays, hm, overlap, startOfWeek } from "../lib/time";
  import { NONE, directTotals, flatten, rollup } from "../lib/tree";
  import Icon from "./Icon.svelte";

  // Three ranges side by side. Closed entries only change on edits; the
  // running timer is added on top each second, so the heavy pass stays put.
  let weekStart = $derived(startOfWeek(app.today, app.data.settings.weekStart));
  let ranges = $derived([
    [app.today, addDays(app.today, 1)],
    [weekStart, addDays(weekStart, 7)],
    [-Infinity, Infinity],
  ] as [number, number][]);
  let direct = $derived(ranges.map(([a, b]) => directTotals(app.data.entries, a, b)));
  let closed = $derived(direct.map((d) => rollup(app.data.contexts, d)));
  let live = $derived(ranges.map(([a, b]) => (app.data.running ? overlap(app.data.running.start, app.now, a, b) : 0)));

  const totals = (id: string) => closed.map((m, i) => (m.get(id) ?? 0) + (app.runningAncestry.has(id) ? live[i] : 0));
  let untagged = $derived(direct.map((d, i) => (d.get(NONE) ?? 0) + (app.data.running && !app.data.running.context ? live[i] : 0)));

  let rows = $derived(flatten(app.tree));

  // ----- row menu -------------------------------------------------------------
  let menu = $state<{ id: string; x: number; y: number } | null>(null);
  function openMenu(e: MouseEvent, id: string) {
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    menu = { id, x: Math.min(r.left, window.innerWidth - 200), y: Math.min(r.bottom + 4, window.innerHeight - 190) };
  }

  // ----- drag to rearrange ------------------------------------------------------
  let dragging = $state<string | null>(null);
  let target = $state<{ id: string | null; where: "before" | "inside" } | null>(null);

  function over(e: DragEvent, id: string) {
    if (!dragging || dragging === id) return;
    e.preventDefault();
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    target = { id, where: e.clientY - r.top < r.height * 0.3 ? "before" : "inside" };
  }
  function drop() {
    if (!dragging || !target) return;
    const id = dragging;
    if (target.id === null) run(api.moveContext(id, null));
    else if (target.where === "inside") run(api.moveContext(id, target.id));
    else run(api.moveContext(id, app.byId.get(target.id)?.parent ?? null, target.id));
    dragging = null;
    target = null;
  }
</script>

<section class="table">
  <div class="head">
    <span class="label first">Contexts
      <button class="add" title="New context" onclick={() => (ui.context = { mode: "new", parent: null })}><Icon name="plus" size={13} stroke={2} /></button>
    </span>
    <span class="label n">Today</span>
    <span class="label n">Week</span>
    <span class="label n">All</span>
  </div>

  {#if app.data.contexts.length === 0}
    <div class="empty">
      <p><b>Contexts are where time settles.</b> Make one for anything you spend time on and nest them as deep as you like. Time on a subcontext adds up through every level above it.</p>
      <button class="btn solid" onclick={() => (ui.context = { mode: "new", parent: null })}><Icon name="plus" size={14} /> Create a context</button>
    </div>
  {:else}
    <div class="rows" role="tree" tabindex="-1" ondragover={(e) => dragging && e.preventDefault()} ondrop={drop}>
      {#each rows as n (n.ctx.id)}
        {@const id = n.ctx.id}
        {@const t = totals(id)}
        {@const isRunning = app.data.running?.context === id}
        {@const inPath = app.runningAncestry.has(id)}
        <div
          class="row"
          class:running={isRunning}
          class:parent={n.children.length > 0}
          class:path={inPath && !isRunning}
          class:drop-before={target?.id === id && target.where === "before"}
          class:drop-inside={target?.id === id && target.where === "inside"}
          class:dragged={dragging === id}
          style:--depth={n.depth}
          style:--c={n.ctx.color}
          role="treeitem"
          aria-selected={isRunning}
          tabindex="-1"
          draggable="true"
          ondragstart={(e) => { dragging = id; e.dataTransfer?.setData("text/plain", id); }}
          ondragend={() => { dragging = null; target = null; }}
          ondragover={(e) => over(e, id)}
          ondblclick={() => (ui.context = { mode: "edit", id })}
          animate:flip={{ duration: 180 }}
        >
          <span class="name">
            {#if n.children.length}
              <button class="chev" class:open={!n.ctx.collapsed} onclick={() => run(api.setCollapsed(id, !n.ctx.collapsed))} aria-label={n.ctx.collapsed ? "Expand" : "Collapse"}>
                <Icon name="chevron" size={12} stroke={2.2} />
              </button>
            {:else}
              <span class="chev"></span>
            {/if}
            <span class="dot"></span>
            <span class="text">{n.ctx.name}</span>
            <span class="actions">
              {#if !isRunning}
                <button class="icon-btn" title="Track {n.ctx.name}" onclick={() => run(api.start(id))}><Icon name="play" size={11} /></button>
              {/if}
              <button class="icon-btn" title="More" onclick={(e) => openMenu(e, id)}><Icon name="more" size={18} stroke={2.4} /></button>
            </span>
          </span>
          <span class="n num" class:zero={!t[0]}>{t[0] ? hm(t[0]) : "–"}</span>
          <span class="n num" class:zero={!t[1]}>{t[1] ? hm(t[1]) : "–"}</span>
          <span class="n num">{hm(t[2])}</span>
        </div>
      {/each}

      {#if untagged[2] > 0}
        <div class="row untagged" style:--depth={0}>
          <span class="name"><span class="chev"></span><span class="dot"></span><span class="text">No context</span></span>
          <span class="n num" class:zero={!untagged[0]}>{untagged[0] ? hm(untagged[0]) : "–"}</span>
          <span class="n num" class:zero={!untagged[1]}>{untagged[1] ? hm(untagged[1]) : "–"}</span>
          <span class="n num">{hm(untagged[2])}</span>
        </div>
      {/if}

      {#if dragging}
        <div class="root-drop" class:hot={target?.id === null} role="presentation"
          ondragover={(e) => { e.preventDefault(); target = { id: null, where: "inside" }; }}>
          Drop here to move it to the top level
        </div>
      {/if}
    </div>
  {/if}
</section>

{#if menu}
  {@const id = menu.id}
  <div class="scrim" role="presentation" onpointerdown={() => (menu = null)}></div>
  <div class="popover menu" style:left="{menu.x}px" style:top="{menu.y}px">
    <button onclick={() => { menu = null; run(api.start(id)); }}><Icon name="play" size={12} /> Start tracking</button>
    <button onclick={() => { menu = null; ui.context = { mode: "new", parent: id }; }}><Icon name="plus" size={14} /> Add subcontext</button>
    <button onclick={() => { menu = null; ui.context = { mode: "edit", id }; }}><Icon name="edit" size={14} /> Edit</button>
    <hr />
    <button class="danger" onclick={() => { menu = null; ui.deleting = id; }}><Icon name="trash" size={14} /> Delete…</button>
  </div>
{/if}

<style>
  .table { display: flex; flex-direction: column; min-height: 0; }
  .head, .row { display: grid; grid-template-columns: minmax(0, 1fr) 84px 84px 84px; align-items: center; }
  .head { height: 32px; align-items: end; padding-bottom: 8px; }
  .first { display: flex; align-items: center; gap: 8px; }
  .add { width: 20px; height: 20px; display: grid; place-items: center; border-radius: 10px; color: var(--faint); }
  .add:hover { color: var(--text); background: var(--hover); }
  .n { text-align: right; }

  .rows { overflow-y: auto; min-height: 0; margin-right: -12px; padding-right: 12px; padding-bottom: 8px; }
  .row { position: relative; height: 34px; border-top: 1px solid var(--line); font-size: 13.5px; }
  .row:hover { background: rgb(255 255 255 / 0.02); }
  .row.dragged { opacity: 0.35; }
  .row.drop-inside { background: var(--accent-soft); }
  .row.drop-before::before { content: ""; position: absolute; top: -1px; left: calc(var(--depth) * 22px); right: 0; height: 2px; background: var(--accent); }
  .row.running { background: linear-gradient(90deg, color-mix(in srgb, var(--c) 12%, transparent), transparent 70%); }

  .name { display: flex; align-items: center; gap: 9px; min-width: 0; padding-left: calc(var(--depth) * 22px); }
  .chev { width: 16px; height: 16px; margin-left: -4px; display: grid; place-items: center; color: var(--ghost); border-radius: 4px; flex: none; }
  button.chev:hover { color: var(--text); }
  .chev :global(svg) { transition: transform 160ms; }
  .chev.open :global(svg) { transform: rotate(90deg); }
  .text { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--soft); }
  .row.parent .text { color: var(--text); font-weight: 600; }
  .row.path .text { color: var(--text); }
  .row.running .text { color: color-mix(in srgb, var(--c) 45%, white); font-weight: 600; }
  .row .n { color: var(--muted); }
  .row .n:nth-child(2) { color: var(--text); font-weight: 500; }
  .row.running .n:nth-child(2) { color: color-mix(in srgb, var(--c) 45%, white); }
  .n.zero, .row .n.zero:nth-child(2) { color: var(--ghost); font-weight: 400; }
  .untagged .text { color: var(--faint); font-style: italic; }
  .untagged .dot { --c: var(--ghost); }

  .actions { display: flex; gap: 0; margin-left: 4px; opacity: 0; transition: opacity 100ms; }
  .actions .icon-btn { width: 26px; height: 26px; }
  .row:hover .actions { opacity: 1; }

  .root-drop { margin-top: 10px; padding: 10px; border-radius: 10px; text-align: center; border: 1px dashed var(--line-strong); color: var(--faint); font-size: 12.5px; }
  .root-drop.hot { border-color: var(--accent); color: var(--accent-text); }

  .empty { display: flex; align-items: center; gap: 28px; padding: 22px 0; border-top: 1px solid var(--line); }
  .empty p { margin: 0; max-width: 520px; color: var(--dim); }
  .empty b { color: var(--text); font-weight: 600; }

  .menu { width: 190px; padding: 6px; }
  .menu button { display: flex; align-items: center; gap: 10px; width: 100%; height: 32px; padding: 0 10px; border-radius: 8px; color: var(--muted); }
  .menu button:hover { background: var(--hover); color: var(--text); }
  .menu .danger:hover { color: #f3a89f; }
  .menu hr { border: 0; border-top: 1px solid var(--line); margin: 5px 6px; }
</style>
