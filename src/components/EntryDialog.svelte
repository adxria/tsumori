<script lang="ts">
  import { app, run } from "../lib/state.svelte";
  import { ui, type EntryDraft } from "../lib/ui.svelte";
  import { api } from "../lib/api";
  import { DAY, fromInputs, hm, toDateInput, toTimeInput } from "../lib/time";
  import Modal from "./Modal.svelte";
  import ContextPicker from "./ContextPicker.svelte";
  import Icon from "./Icon.svelte";

  let { draft }: { draft: EntryDraft } = $props();

  const r = app.data.running;
  const initial =
    draft.mode === "edit" ? draft.entry
    : draft.mode === "new" ? draft
    : { context: r?.context ?? null, start: r?.start ?? Date.now(), end: Date.now(), note: r?.note ?? "" };

  let context = $state<string | null>(initial.context);
  let date = $state(toDateInput(initial.start));
  let startT = $state(toTimeInput(initial.start));
  let endT = $state(toTimeInput(initial.end));
  let note = $state(initial.note);

  let start = $derived(fromInputs(date, startT));
  let end = $derived.by(() => {
    const e = fromInputs(date, endT);
    return e <= start ? e + DAY : e; // an end before the start means the next day
  });
  let duration = $derived(draft.mode === "running" ? app.now - start : end - start);
  let error = $derived(
    draft.mode === "running"
      ? start > app.now ? "The start can't be in the future." : ""
      : end - start > DAY ? "That's longer than a day." : "",
  );

  const title = draft.mode === "new" ? "Add entry" : draft.mode === "edit" ? "Edit entry" : "Edit running timer";
  const close = () => (ui.entry = null);

  async function save() {
    if (error) return;
    let ok: unknown;
    if (draft.mode === "new") ok = await run(api.addEntry(context, start, end, note.trim()));
    else if (draft.mode === "edit") ok = await run(api.updateEntry(draft.entry.id, context, start, end, note.trim())).then(() => true);
    else ok = await run(api.updateRunning(context, start, note.trim())).then(() => true);
    if (ok !== undefined) close();
  }

  async function remove() {
    if (draft.mode === "edit") await run(api.deleteEntry(draft.entry.id));
    else if (draft.mode === "running") await run(api.discardRunning());
    close();
  }
</script>

<Modal {title} onclose={close} width={460}>
  <form class="form" onsubmit={(e) => { e.preventDefault(); save(); }}>
    <div class="field">
      <span>Context</span>
      <div class="picker-wrap"><ContextPicker value={context} onpick={(id) => (context = id)} /></div>
    </div>

    <div class="times">
      <label class="field"><span>Date</span><input class="input" type="date" bind:value={date} required /></label>
      <label class="field"><span>Start</span><input class="input" type="time" bind:value={startT} required /></label>
      {#if draft.mode !== "running"}
        <label class="field"><span>End</span><input class="input" type="time" bind:value={endT} required /></label>
      {/if}
    </div>

    <label class="field"><span>Note</span><input class="input" bind:value={note} placeholder="Optional" spellcheck="false" /></label>

    <p class="summary">
      {#if error}<span class="err">{error}</span>
      {:else}<Icon name="clock" size={14} /> <span class="num">{hm(duration)}</span>{#if draft.mode === "running"}&nbsp;so far{/if}
        {#if draft.mode !== "running" && end - start > 0 && new Date(end).getDate() !== new Date(start).getDate()}<span class="faint">· ends the next day</span>{/if}
      {/if}
    </p>

    <footer>
      {#if draft.mode !== "new"}
        <button type="button" class="btn ghost danger-text" onclick={remove}>
          <Icon name="trash" size={15} /> {draft.mode === "running" ? "Discard" : "Delete"}
        </button>
      {/if}
      <div class="grow"></div>
      <button type="button" class="btn ghost" onclick={close}>Cancel</button>
      <button type="submit" class="btn solid" disabled={!!error}>Save</button>
    </footer>
  </form>
</Modal>

<style>
  .form { display: grid; gap: 16px; }
  .picker-wrap { border: 1px solid var(--line-strong); border-radius: 10px; background: rgb(0 0 0 / 0.2); padding: 2px; }
  .picker-wrap :global(.trigger) { width: 100%; justify-content: flex-start; }
  .picker-wrap :global(.trigger svg:last-child) { margin-left: auto; }
  .times { display: grid; grid-template-columns: 1.4fr 1fr 1fr; gap: 10px; }
  .summary { display: flex; align-items: center; gap: 6px; margin: 0; color: var(--muted); min-height: 20px; }
  .faint { color: var(--faint); }
  .err { color: #ff9a9a; }
  footer { display: flex; gap: 8px; margin-top: 4px; }
  .grow { flex: 1; }
  .danger-text:hover { color: #ff9a9a; }
</style>
