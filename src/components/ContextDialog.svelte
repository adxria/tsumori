<script lang="ts">
  import { app, run, PALETTE } from "../lib/state.svelte";
  import { ui, type ContextDraft } from "../lib/ui.svelte";
  import { api } from "../lib/api";
  import Modal from "./Modal.svelte";
  import ContextPicker from "./ContextPicker.svelte";
  import Icon from "./Icon.svelte";

  let { draft }: { draft: ContextDraft } = $props();

  const existing = draft.mode === "edit" ? app.byId.get(draft.id) : undefined;
  const parentColor = draft.mode === "new" && draft.parent ? app.byId.get(draft.parent)?.color : undefined;
  const unused = PALETTE.find((c) => !app.data.contexts.some((x) => x.color === c)) ?? PALETTE[app.data.contexts.length % PALETTE.length];

  let name = $state(existing?.name ?? "");
  let color = $state(existing?.color ?? parentColor ?? unused);
  let parent = $state<string | null>(existing ? existing.parent : draft.mode === "new" ? draft.parent : null);

  // A context can't move inside its own branch.
  const exclude = new Set<string>();
  if (existing) {
    exclude.add(existing.id);
    const stack = [existing.id];
    while (stack.length) {
      const cur = stack.pop()!;
      for (const c of app.data.contexts) if (c.parent === cur && !exclude.has(c.id)) { exclude.add(c.id); stack.push(c.id); }
    }
  }

  const close = () => (ui.context = null);

  async function save() {
    if (!name.trim()) return;
    if (existing) {
      const ok = await run(api.updateContext(existing.id, name.trim(), color).then(() => true));
      if (ok && parent !== existing.parent) await run(api.moveContext(existing.id, parent));
      if (ok) close();
    } else {
      const id = await run(api.createContext(name.trim(), color, parent));
      if (id) close();
    }
  }

  function focus(node: HTMLInputElement) {
    requestAnimationFrame(() => { node.focus(); node.select(); });
  }
</script>

<Modal title={existing ? "Edit context" : "New context"} onclose={close} width={420}>
  <form class="form" onsubmit={(e) => { e.preventDefault(); save(); }}>
    <label class="field">
      <span>Name</span>
      <div class="name-row">
        <span class="swatch" style:--c={color}></span>
        <input class="input" bind:value={name} use:focus placeholder="e.g. Learning" maxlength="80" spellcheck="false" />
      </div>
    </label>

    <div class="field">
      <span>Color</span>
      <div class="palette">
        {#each PALETTE as c}
          <button type="button" class="chip" class:on={c === color} style:--c={c} onclick={() => (color = c)} aria-label="Color {c}">
            {#if c === color}<Icon name="check" size={13} stroke={2.4} />{/if}
          </button>
        {/each}
      </div>
    </div>

    <div class="field">
      <span>Inside</span>
      <div class="picker-wrap">
        <ContextPicker value={parent} onpick={(id) => (parent = id)} placeholder="Top level" noneLabel="Top level" {exclude} />
      </div>
    </div>

    <footer>
      {#if existing}
        <button type="button" class="btn ghost" onclick={() => { close(); ui.deleting = existing.id; }}><Icon name="trash" size={15} /> Delete</button>
      {/if}
      <div class="grow"></div>
      <button type="button" class="btn ghost" onclick={close}>Cancel</button>
      <button type="submit" class="btn solid" disabled={!name.trim()}>{existing ? "Save" : "Create"}</button>
    </footer>
  </form>
</Modal>

<style>
  .form { display: grid; gap: 18px; }
  .name-row { position: relative; }
  .name-row .input { width: 100%; padding-left: 34px; }
  .swatch { position: absolute; left: 13px; top: 50%; width: 12px; height: 12px; margin-top: -6px; border-radius: 50%; background: var(--c); }
  .palette { display: grid; grid-template-columns: repeat(12, 1fr); gap: 6px; }
  .chip {
    aspect-ratio: 1; border-radius: 50%; background: var(--c); color: #141418;
    display: grid; place-items: center;
    transition: transform 120ms, box-shadow 120ms;
  }
  .chip:hover { transform: scale(1.1); }
  .chip.on { box-shadow: 0 0 0 2px var(--raised), 0 0 0 4px var(--c); }
  .picker-wrap { border: 1px solid var(--line-strong); border-radius: 10px; background: rgb(0 0 0 / 0.2); padding: 2px; }
  .picker-wrap :global(.trigger) { width: 100%; }
  .picker-wrap :global(.trigger svg:last-child) { margin-left: auto; }
  footer { display: flex; gap: 8px; margin-top: 4px; }
  .grow { flex: 1; }
</style>
