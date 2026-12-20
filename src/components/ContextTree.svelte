<script lang="ts">
  import { flip } from "svelte/animate";
  import { app, run } from "../lib/state.svelte";
  import { ui } from "../lib/ui.svelte";
  import { api } from "../lib/api";
  import { addDays, hm, overlap, startOfWeek } from "../lib/time";
  import { NONE, directTotals, flatten, rollup } from "../lib/tree";
  import Icon from "./Icon.svelte";

  type Range = "today" | "week" | "all";
  let range = $state<Range>("today");

  let bounds = $derived.by((): [number, number] => {
    if (range === "today") return [app.today, addDays(app.today, 1)];
    if (range === "week") {
      const w = startOfWeek(app.today, app.data.settings.weekStart);
      return [w, addDays(w, 7)];
    }
    return [-Infinity, Infinity];
  });

  // Closed entries only change on edits; the running timer is added on top
  // every second, so the heavy pass doesn't rerun on each tick.
  let direct = $derived(directTotals(app.data.entries, bounds[0], bounds[1]));
  let closed = $derived(rollup(app.data.contexts, direct));
  let live = $derived(app.data.running ? overlap(app.data.running.start, app.now, bounds[0], bounds[1]) : 0);

  function total(id: string) {
    return (closed.get(id) ?? 0) + (app.runningAncestry.has(id) ? live : 0);
  }
  let untagged = $derived((direct.get(NONE) ?? 0) + (app.data.running && !app.data.running.context ? live : 0));
  let grand = $derived.by(() => {
    let sum = live;
    for (const ms of direct.values()) sum += ms;
    return sum;
  });

  let rows = $derived(flatten(app.tree));

  // ----- menu ---------------------------------------------------------------
  let menu = $state<{ id: string; x: number; y: number } | null>(null);
  function openMenu(e: MouseEvent, id: string) {
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    menu = { id, x: Math.min(r.right - 180, window.innerWidth - 200), y: Math.min(r.bottom + 4, window.innerHeight - 190) };
  }

  // ----- drag to rearrange ----------------------------------------------------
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

<section class="panel tree">
  <header>
    <h3>Contexts</h3>
    <span class="grand num">{hm(grand)}</span>
    <div class="grow"></div>
    <div class="seg">
      <button class:on={range === "today"} onclick={() => (range = "today")}>Today</button>
      <button class:on={range === "week"} onclick={() => (range = "week")}>Week</button>
      <button class:on={range === "all"} onclick={() => (range = "all")}>All time</button>
    </div>
    <button class="icon-btn" title="New context" onclick={() => (ui.context = { mode: "new", parent: null })}><Icon name="plus" size={17} /></button>
  </header>

  {#if app.data.contexts.length === 0}
    <div class="empty">
      <svg width="64" height="52" viewBox="0 0 64 52" aria-hidden="true">
        <rect x="22" y="6" width="20" height="9" rx="4.5" fill="#f4efe9" opacity=".9" />
        <rect x="13" y="20" width="38" height="9" rx="4.5" fill="#ffc7a8" opacity=".85" />
        <rect x="4" y="34" width="56" height="11" rx="5.5" fill="var(--accent)" />
      </svg>
      <h4>Time settles into contexts</h4>
      <p>Make one for anything you spend time on, and nest them as deep as you like. Time on a subcontext adds up through every level above it.</p>
      <button class="btn primary" onclick={() => (ui.context = { mode: "new", parent: null })}><Icon name="plus" size={15} /> Create a context</button>
    </div>
  {:else}
    <div
      class="rows"
      role="tree"
      tabindex="-1"
      ondragover={(e) => { if (dragging) { e.preventDefault(); } }}
      ondrop={drop}
    >
      {#each rows as n (n.ctx.id)}
        {@const id = n.ctx.id}
        {@const t = total(id)}
        {@const isRunning = app.data.running?.context === id}
        <div
          class="row"
          class:running={isRunning}
          class:zero={t === 0}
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
          {#if n.children.length}
            <button class="chev" class:open={!n.ctx.collapsed} onclick={() => run(api.setCollapsed(id, !n.ctx.collapsed))} aria-label="Expand">
              <Icon name="chevron" size={13} stroke={2} />
            </button>
          {:else}
            <span class="chev"></span>
          {/if}
          <span class="dot"></span>
          <span class="name">{n.ctx.name}</span>
          {#if isRunning}<span class="live">tracking</span>{/if}
          <span class="actions">
            {#if !isRunning}
              <button class="icon-btn" title="Track {n.ctx.name}" onclick={() => run(api.start(id))}><Icon name="play" size={12} /></button>
            {/if}
            <button class="icon-btn" title="More" onclick={(e) => openMenu(e, id)}><Icon name="more" size={18} stroke={2.4} /></button>
          </span>
          <span class="time num">{hm(t)}</span>
        </div>
      {/each}

      {#if untagged > 0}
        <div class="row untagged" style:--depth={0}>
          <span class="chev"></span>
          <span class="dot"></span>
          <span class="name">No context</span>
          <span class="time num">{hm(untagged)}</span>
        </div>
      {/if}

      {#if dragging}
        <div
          class="root-drop"
          class:hot={target?.id === null}
          role="presentation"
          ondragover={(e) => { e.preventDefault(); target = { id: null, where: "inside" }; }}
        >Drop here to move to the top level</div>
      {/if}
    </div>
  {/if}
</section>

{#if menu}
  {@const id = menu.id}
  <div class="scrim" role="presentation" onpointerdown={() => (menu = null)}></div>
  <div class="menu" style:left="{menu.x}px" style:top="{menu.y}px">
    <button onclick={() => { menu = null; run(api.start(id)); }}><Icon name="play" size={13} /> Start tracking</button>
    <button onclick={() => { menu = null; ui.context = { mode: "new", parent: id }; }}><Icon name="plus" size={15} /> Add subcontext</button>
    <button onclick={() => { menu = null; ui.context = { mode: "edit", id }; }}><Icon name="edit" size={15} /> Edit</button>
    <hr />
    <button class="danger" onclick={() => { menu = null; ui.deleting = id; }}><Icon name="trash" size={15} /> Delete…</button>
  </div>
{/if}

<style>
  .tree { display: flex; flex-direction: column; min-height: 0; }
  header { display: flex; align-items: center; gap: 10px; padding: 14px 14px 10px 20px; }
  h3 { margin: 0; font-size: 14px; font-weight: 600; }
  .grand { color: var(--faint); font-size: 12.5px; }
  .grow { flex: 1; }

  .rows { flex: 1; overflow-y: auto; padding: 0 8px 10px; min-height: 0; }
  .row {
    position: relative;
    display: flex; align-items: center; gap: 8px;
    height: 38px; padding: 0 12px 0 calc(6px + var(--depth) * 22px);
    border-radius: 10px;
    transition: background 100ms;
  }
  .row:hover { background: rgb(255 255 255 / 0.03); }
  .row.dragged { opacity: 0.4; }
  .row.drop-inside { background: var(--accent-soft); }
  .row.drop-before::before {
    content: ""; position: absolute; top: -1px; left: calc(28px + var(--depth) * 22px); right: 12px; height: 2px; border-radius: 2px; background: var(--accent);
  }
  .chev { width: 20px; height: 20px; display: grid; place-items: center; color: var(--faint); border-radius: 5px; flex: none; }
  button.chev:hover { color: var(--text); background: var(--hover); }
  .chev :global(svg) { transition: transform 160ms; }
  .chev.open :global(svg) { transform: rotate(90deg); }
  .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .row.zero .name { color: var(--muted); }
  .row.zero .time { color: var(--faint); }
  .row.running .name { color: var(--text); font-weight: 600; }
  .row.running .dot { box-shadow: 0 0 0 4px color-mix(in srgb, var(--c) 22%, transparent); animation: pulse 2s ease-in-out infinite; }
  @keyframes pulse { 50% { box-shadow: 0 0 0 7px color-mix(in srgb, var(--c) 0%, transparent); } }
  .live { font-size: 11px; color: var(--accent-text); background: var(--accent-soft); padding: 1px 7px; border-radius: 6px; }
  .actions { margin-left: auto; display: flex; gap: 2px; opacity: 0; transition: opacity 100ms; }
  .actions .icon-btn { width: 26px; height: 26px; }
  .row:hover .actions { opacity: 1; }
  .time { min-width: 52px; text-align: right; font-weight: 500; }
  .row:not(:has(.actions)) .time { margin-left: auto; }
  .untagged .name { color: var(--faint); font-style: italic; }
  .untagged .dot { --c: var(--faint); }

  .root-drop {
    margin: 8px 4px 0; padding: 10px; border-radius: 10px; text-align: center;
    border: 1px dashed var(--line-strong); color: var(--faint); font-size: 12.5px;
  }
  .root-drop.hot { border-color: var(--accent); color: var(--accent-text); background: var(--accent-soft); }

  .empty { display: grid; justify-items: center; text-align: center; padding: 40px 40px 48px; gap: 6px; }
  .empty h4 { margin: 14px 0 0; font-size: 15px; font-weight: 600; }
  .empty p { margin: 0 0 14px; max-width: 360px; color: var(--muted); }

  .scrim { position: fixed; inset: 0; z-index: 60; }
  .menu {
    position: fixed; z-index: 61; width: 180px; padding: 5px;
    background: var(--raised); border: 1px solid var(--line-strong); border-radius: 12px; box-shadow: var(--shadow-lg);
  }
  .menu button { display: flex; align-items: center; gap: 10px; width: 100%; height: 32px; padding: 0 10px; border-radius: 8px; color: var(--muted); }
  .menu button:hover { background: var(--hover); color: var(--text); }
  .menu .danger:hover { color: #ff9a9a; }
  .menu hr { border: 0; border-top: 1px solid var(--line); margin: 4px 6px; }
</style>
