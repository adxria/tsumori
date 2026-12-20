<script lang="ts">
  import { tick } from "svelte";
  import { fly } from "svelte/transition";
  import { app } from "../lib/state.svelte";
  import Icon from "./Icon.svelte";

  let {
    value,
    onpick,
    size = "md",
    placeholder = "No context",
    noneLabel = "No context",
    exclude = new Set<string>(),
  }: {
    value: string | null;
    onpick: (id: string | null) => void;
    size?: "md" | "lg";
    placeholder?: string;
    noneLabel?: string;
    exclude?: Set<string>;
  } = $props();

  let open = $state(false);
  let query = $state("");
  let cursor = $state(0);
  let trigger: HTMLButtonElement;
  let input = $state<HTMLInputElement>();
  let pos = $state({ x: 0, y: 0, w: 280, up: false });

  type Item = { id: string | null; label: string; depth: number; hint?: string };

  let items = $derived.by((): Item[] => {
    const q = query.trim().toLowerCase();
    const none: Item = { id: null, label: noneLabel, depth: 0 };
    const pool = app.ordered.filter((n) => !exclude.has(n.ctx.id));
    if (!q) return [none, ...pool.map((n) => ({ id: n.ctx.id, label: n.ctx.name, depth: n.depth }))];
    const hits = pool
      .map((n) => ({ id: n.ctx.id, label: n.ctx.name, depth: 0, hint: app.path(n.ctx.id).slice(0, -1).join(" / ") }))
      .filter((i) => `${i.hint} ${i.label}`.toLowerCase().includes(q));
    return noneLabel.toLowerCase().includes(q) ? [none, ...hits] : hits;
  });

  async function show() {
    const r = trigger.getBoundingClientRect();
    const up = r.bottom + 340 > window.innerHeight;
    pos = { x: Math.min(r.left, window.innerWidth - 300), y: up ? r.top - 6 : r.bottom + 6, w: Math.max(280, r.width), up };
    query = "";
    cursor = Math.max(0, items.findIndex((i) => i.id === value));
    open = true;
    await tick();
    input?.focus();
    document.querySelector(".picker .on")?.scrollIntoView({ block: "nearest" });
  }

  function choose(i: Item | undefined) {
    if (!i) return;
    open = false;
    onpick(i.id);
  }

  function key(e: KeyboardEvent) {
    if (e.key === "ArrowDown") { e.preventDefault(); cursor = Math.min(items.length - 1, cursor + 1); }
    else if (e.key === "ArrowUp") { e.preventDefault(); cursor = Math.max(0, cursor - 1); }
    else if (e.key === "Enter") { e.preventDefault(); choose(items[cursor]); }
    else if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); open = false; }
    else return;
    queueMicrotask(() => document.querySelector(".picker .on")?.scrollIntoView({ block: "nearest" }));
  }
</script>

<button bind:this={trigger} class="trigger {size}" class:empty={!value} onclick={show} type="button">
  <span class="dot" style:--c={app.color(value)}></span>
  <span class="path">
    {#if value}
      {#each app.path(value) as part, i}
        {#if i > 0}<span class="sep">/</span>{/if}<span class:leaf={i === app.path(value).length - 1}>{part}</span>
      {/each}
    {:else}
      <span>{placeholder}</span>
    {/if}
  </span>
  <Icon name="down" size={14} />
</button>

{#if open}
  <div class="scrim" role="presentation" onpointerdown={() => (open = false)}></div>
  <div
    class="picker"
    style:left="{pos.x}px"
    style:top={pos.up ? "auto" : `${pos.y}px`}
    style:bottom={pos.up ? `${window.innerHeight - pos.y}px` : "auto"}
    style:width="{pos.w}px"
    transition:fly={{ y: pos.up ? 6 : -6, duration: 140 }}
  >
    <div class="search">
      <Icon name="search" size={14} />
      <input bind:this={input} bind:value={query} oninput={() => (cursor = 0)} onkeydown={key} placeholder="Find a context…" spellcheck="false" />
    </div>
    <div class="list">
      {#each items as item, i (item.id ?? "none")}
        <button
          class="item"
          class:on={i === cursor}
          class:current={item.id === value}
          style:padding-left="{12 + item.depth * 16}px"
          onpointerenter={() => (cursor = i)}
          onclick={() => choose(item)}
        >
          <span class="dot" style:--c={app.color(item.id)}></span>
          <span class="item-label">
            {#if item.hint}<span class="hint">{item.hint} / </span>{/if}{item.label}
          </span>
          {#if item.id === value}<Icon name="check" size={14} />{/if}
        </button>
      {:else}
        <p class="nothing">No context matches “{query}”.</p>
      {/each}
    </div>
  </div>
{/if}

<style>
  .trigger {
    display: inline-flex; align-items: center; gap: 9px; max-width: 100%;
    height: 32px; padding: 0 10px 0 12px; border-radius: 10px;
    color: var(--muted); transition: background 120ms, color 120ms;
  }
  .trigger.lg { height: 34px; font-size: 14px; }
  .trigger:hover { background: var(--hover); color: var(--text); }
  .trigger.empty { color: var(--faint); }
  .path { display: flex; gap: 6px; min-width: 0; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .sep { color: var(--faint); }
  .leaf { color: var(--text); font-weight: 500; }

  .scrim { position: fixed; inset: 0; z-index: 60; }
  .picker {
    position: fixed; z-index: 61;
    background: var(--raised); border: 1px solid var(--line-strong); border-radius: 14px;
    box-shadow: var(--shadow-lg); overflow: hidden;
  }
  .search { display: flex; align-items: center; gap: 8px; padding: 0 12px; color: var(--faint); border-bottom: 1px solid var(--line); }
  .search input { flex: 1; height: 40px; background: none; border: 0; outline: none; user-select: text; }
  .search input::placeholder { color: var(--faint); }
  .list { max-height: 290px; overflow-y: auto; padding: 5px; }
  .item {
    display: flex; align-items: center; gap: 9px; width: 100%;
    height: 32px; padding-right: 10px; border-radius: 8px; text-align: left; color: var(--muted);
  }
  .item.on { background: var(--hover); color: var(--text); }
  .item.current { color: var(--text); }
  .item-label { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .hint { color: var(--faint); }
  .nothing { margin: 0; padding: 14px; color: var(--faint); text-align: center; }
</style>
