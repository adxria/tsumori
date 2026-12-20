<script lang="ts">
  import { fade, fly } from "svelte/transition";
  import { app, run } from "../lib/state.svelte";
  import { ui } from "../lib/ui.svelte";
  import { api } from "../lib/api";
  import { hm } from "../lib/time";
  import Icon from "./Icon.svelte";

  type Item = { key: string; label: string; hint?: string; color?: string; icon?: string; act: () => void };

  let query = $state("");
  let cursor = $state(0);

  const close = () => (ui.palette = false);

  let items = $derived.by((): Item[] => {
    const q = query.trim().toLowerCase();
    const list: Item[] = [];
    if (app.data.running) list.push({ key: "stop", label: "Stop tracking", icon: "stop", hint: hm(app.now - app.data.running.start), act: () => run(api.stop()) });
    for (const n of app.ordered) {
      const p = app.path(n.ctx.id);
      list.push({
        key: n.ctx.id,
        label: n.ctx.name,
        hint: p.slice(0, -1).join(" / "),
        color: n.ctx.color,
        act: () => run(api.start(n.ctx.id)),
      });
    }
    list.push({ key: "none", label: "Track without a context", icon: "play", act: () => run(api.start(null)) });
    list.push({ key: "new", label: "New context…", icon: "plus", act: () => (ui.context = { mode: "new", parent: null }) });
    list.push({ key: "timeline", label: "Open timeline", icon: "timeline", act: () => (app.view = "timeline") });
    list.push({ key: "insights", label: "Open insights", icon: "chart", act: () => (app.view = "insights") });
    list.push({ key: "settings", label: "Settings", icon: "gear", act: () => (ui.settings = true) });
    if (!q) return list;
    return list.filter((i) => `${i.hint ?? ""} ${i.label}`.toLowerCase().includes(q));
  });

  function choose(i: Item | undefined) {
    if (!i) return;
    close();
    i.act();
  }

  function key(e: KeyboardEvent) {
    if (e.key === "ArrowDown") { e.preventDefault(); cursor = Math.min(items.length - 1, cursor + 1); }
    else if (e.key === "ArrowUp") { e.preventDefault(); cursor = Math.max(0, cursor - 1); }
    else if (e.key === "Enter") { e.preventDefault(); choose(items[cursor]); }
    else if (e.key === "Escape") { e.preventDefault(); close(); }
    else return;
    queueMicrotask(() => document.querySelector(".palette .on")?.scrollIntoView({ block: "nearest" }));
  }

  function focus(node: HTMLInputElement) {
    requestAnimationFrame(() => node.focus());
  }
</script>

<div class="backdrop" role="presentation" transition:fade={{ duration: 120 }} onpointerdown={(e) => e.target === e.currentTarget && close()}>
  <div class="palette" transition:fly={{ y: -8, duration: 160 }}>
    <div class="search">
      <Icon name="search" size={16} />
      <input use:focus bind:value={query} oninput={() => (cursor = 0)} onkeydown={key} placeholder="Switch to a context, or run a command…" spellcheck="false" />
      <span class="kbd">Esc</span>
    </div>
    <div class="list">
      {#each items as item, i (item.key)}
        <button class="item" class:on={i === cursor} onpointermove={() => (cursor = i)} onclick={() => choose(item)}>
          {#if item.color}
            <span class="dot" style:--c={item.color}></span>
          {:else}
            <span class="ic"><Icon name={item.icon ?? "play"} size={13} /></span>
          {/if}
          <span class="text">
            {#if item.hint && item.color}<span class="hint">{item.hint} / </span>{/if}{item.label}
          </span>
          {#if app.data.running?.context === item.key}<span class="badge">tracking</span>{/if}
          {#if item.hint && !item.color}<span class="right num">{item.hint}</span>{/if}
          {#if i === cursor}<Icon name="return" size={14} />{/if}
        </button>
      {:else}
        <p class="nothing">Nothing matches “{query}”.</p>
      {/each}
    </div>
  </div>
</div>

<style>
  .backdrop { position: fixed; inset: 0; z-index: 70; background: rgb(6 6 9 / 0.45); display: flex; justify-content: center; align-items: flex-start; padding-top: 96px; }
  .palette { width: 560px; max-width: calc(100vw - 48px); background: var(--raised); border: 1px solid var(--line-strong); border-radius: 16px; box-shadow: var(--shadow-lg); overflow: hidden; }
  .search { display: flex; align-items: center; gap: 10px; padding: 0 16px; color: var(--faint); border-bottom: 1px solid var(--line); }
  .search input { flex: 1; height: 52px; background: none; border: 0; outline: none; font-size: 15px; user-select: text; }
  .search input::placeholder { color: var(--faint); }
  .list { max-height: 380px; overflow-y: auto; padding: 6px; }
  .item { display: flex; align-items: center; gap: 12px; width: 100%; height: 38px; padding: 0 12px; border-radius: 9px; text-align: left; color: var(--muted); }
  .item.on { background: var(--hover); color: var(--text); }
  .item :global(svg:last-child) { color: var(--faint); }
  .ic { width: 8px; display: grid; place-items: center; color: var(--faint); }
  .text { flex: 1; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .hint { color: var(--faint); }
  .right { color: var(--faint); font-size: 12px; }
  .badge { font-size: 11px; color: var(--accent-text); background: var(--accent-soft); padding: 1px 7px; border-radius: 6px; }
  .nothing { margin: 0; padding: 18px; text-align: center; color: var(--faint); }
</style>
