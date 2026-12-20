<script lang="ts">
  import { app, run } from "../lib/state.svelte";
  import { ui } from "../lib/ui.svelte";
  import { api } from "../lib/api";
  import { words } from "../lib/time";
  import { directTotals, rollup } from "../lib/tree";
  import Modal from "./Modal.svelte";

  let { id }: { id: string } = $props();

  const ctx = app.byId.get(id);
  const parentName = ctx?.parent ? app.name(ctx.parent) : null;
  const total = rollup(app.data.contexts, directTotals(app.live, -Infinity, Infinity)).get(id) ?? 0;
  const subs = app.data.contexts.filter((c) => c.parent === id).length;

  let keep = $state(true);
  const close = () => (ui.deleting = null);

  async function confirm() {
    await run(api.deleteContext(id, keep));
    close();
  }
</script>

{#if ctx}
  <Modal title="Delete “{ctx.name}”?" onclose={close} width={460}>
    <div class="opts">
      <button class="opt" class:on={keep} onclick={() => (keep = true)}>
        <span class="radio"></span>
        <span>
          <b>Keep the time</b>
          <small>
            Its {words(total)} {subs ? "and its subcontexts move" : "moves"} to {parentName ? `“${parentName}”` : "no context"}. Totals above stay the same.
          </small>
        </span>
      </button>
      <button class="opt" class:on={!keep} onclick={() => (keep = false)}>
        <span class="radio"></span>
        <span>
          <b>Delete everything</b>
          <small>Removes it{subs ? ", every subcontext" : ""} and all {words(total)} tracked on {subs ? "them" : "it"}. This can't be undone.</small>
        </span>
      </button>
    </div>
    {#snippet footer()}
      <div style="flex:1"></div>
      <button class="btn ghost" onclick={close}>Cancel</button>
      <button class="btn danger" onclick={confirm}>Delete</button>
    {/snippet}
  </Modal>
{/if}

<style>
  .opts { display: grid; gap: 8px; }
  .opt {
    display: flex; gap: 12px; align-items: flex-start; text-align: left;
    padding: 12px 14px; border-radius: 12px; border: 1px solid var(--line-strong);
    transition: border-color 120ms, background 120ms;
  }
  .opt:hover { background: rgb(255 255 255 / 0.02); }
  .opt.on { border-color: color-mix(in srgb, var(--accent) 50%, transparent); background: var(--accent-soft); }
  .opt b { display: block; font-weight: 600; margin-bottom: 2px; }
  .opt small { color: var(--muted); font-size: 12.5px; line-height: 1.45; }
  .radio { width: 16px; height: 16px; margin-top: 2px; border-radius: 50%; border: 2px solid var(--faint); flex: none; transition: border 120ms; }
  .opt.on .radio { border: 5px solid var(--accent); }
</style>
