<script lang="ts">
  import { fade } from "svelte/transition";
  import { app, run } from "../lib/state.svelte";
  import { ui } from "../lib/ui.svelte";
  import { api } from "../lib/api";
  import { clock, countdown, timeOf, words, MIN } from "../lib/time";
  import ContextPicker from "./ContextPicker.svelte";
  import Icon from "./Icon.svelte";

  let running = $derived(app.data.running);
  let rest = $derived(app.data.rest);

  // What the next start will use while idle.
  let pending = $state<string | null>(app.lastContext());
  let pendingNote = $state("");
  let note = $state(app.data.running?.note ?? "");
  let dismissedBreak = $state(0);

  $effect(() => {
    note = app.data.running?.note ?? "";
  });

  let current = $derived(running ? running.context : pending);
  let chain = $derived(app.path(current));
  let elapsed = $derived(running ? clock(app.now - running.start) : ["0:00", "00"]);

  let recentBreak = $derived.by(() => {
    const lb = app.data.lastBreak;
    if (!lb || running || rest || lb.end === dismissedBreak) return null;
    return app.now - lb.end < 30 * MIN ? lb : null;
  });

  function pick(id: string | null) {
    if (running) run(api.updateRunning(id, running.start, running.note));
    else pending = id;
  }

  function toggle() {
    if (running) {
      pending = running.context;
      run(api.stop());
    } else {
      run(api.start(pending, pendingNote.trim()));
      pendingNote = "";
    }
  }

  function saveNote() {
    if (running && note.trim() !== running.note) run(api.updateRunning(running.context, running.start, note.trim()));
  }

  let breakLeft = $derived(rest ? rest.end - app.now : 0);
  let breakDone = $derived(rest ? Math.min(1, (app.now - rest.start) / (rest.end - rest.start)) : 0);
  let earned = $derived(app.earnedBreak);
</script>

<section class="hero">
  {#if rest}
    <div in:fade={{ duration: 220 }}>
      <div class="crumbs">Focus</div>
      <div class="name"><Icon name="cup" size={26} stroke={1.6} /> On a break</div>
      <div class="timer num">{countdown(breakLeft)}</div>
      <div class="drain"><span style:width="{(1 - breakDone) * 100}%"></span></div>
      <div class="controls">
        <button class="btn lg solid" onclick={() => run(api.endBreak())}>End break</button>
        <span class="aside">
          Ends at {timeOf(rest.end)}{#if rest.resumeContext}. Then back to {app.name(rest.resumeContext)}{/if}
        </span>
      </div>
    </div>
  {:else}
    {#if recentBreak}
      <div class="banner" transition:fade={{ duration: 160 }}>
        <span>Break's over.</span>
        {#if recentBreak.resumeContext}
          <button class="link" onclick={() => run(api.start(recentBreak!.resumeContext))}>Back to {app.name(recentBreak.resumeContext)} →</button>
        {/if}
        <button class="icon-btn" onclick={() => (dismissedBreak = recentBreak!.end)} aria-label="Dismiss"><Icon name="close" size={13} /></button>
      </div>
    {/if}

    <ContextPicker value={current} onpick={pick}>
      <span class="crumbs">
        {#if chain.length > 1}
          {#each chain.slice(0, -1) as part, i}
            {#if i > 0}<span class="sep">/</span>{/if}<span>{part}</span>
          {/each}
        {:else}
          <span>{running ? "Tracking" : "Ready"}</span>
        {/if}
      </span>
      <span class="name" class:none={!current}>
        <span class="glow" class:live={!!running} style:--c={app.color(current)}></span>
        {chain.length ? chain[chain.length - 1] : "No context"}
        <span class="caret"><Icon name="down" size={18} stroke={2} /></span>
      </span>
    </ContextPicker>

    <div class="timer num" class:idle={!running}>{elapsed[0]}<span class="sec">:{elapsed[1]}</span></div>

    <div class="controls">
      <button class="btn lg solid go" onclick={toggle}>
        <Icon name={running ? "stop" : "play"} size={13} />
        {running ? "Stop" : "Start"}
      </button>
      {#if app.data.settings.focusEnabled}
        <button
          class="btn lg"
          disabled={earned < MIN}
          onclick={() => run(api.startBreak(earned))}
          title="{words(app.focused)} focused since your last break, at {app.data.settings.breakPercent}%"
        >
          Break · {earned < MIN ? "none earned yet" : `${words(earned)} earned`}
        </button>
      {/if}
      {#if running}
        <input class="note" bind:value={note} onblur={saveNote} onkeydown={(e) => e.key === "Enter" && (e.currentTarget as HTMLInputElement).blur()} placeholder="Add a note" spellcheck="false" />
        <button class="aside since" onclick={() => (ui.entry = { mode: "running" })} title="Edit start time">since {timeOf(running.start)}</button>
      {:else}
        <input class="note" bind:value={pendingNote} onkeydown={(e) => e.key === "Enter" && toggle()} placeholder="Add a note" spellcheck="false" />
      {/if}
    </div>
  {/if}
</section>

<style>
  .hero { min-width: 0; }
  .crumbs { display: flex; gap: 8px; font-size: 14px; color: var(--dim); height: 20px; }
  .sep { color: var(--ghost); }
  .name {
    display: flex; align-items: center; gap: 14px; margin-top: 4px;
    font-size: 34px; font-weight: 600; letter-spacing: -0.015em; line-height: 1.2;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .name.none { color: var(--dim); }
  .glow { width: 10px; height: 10px; border-radius: 50%; flex: none; background: var(--c); transition: box-shadow 300ms; }
  .glow.live { box-shadow: 0 0 0 6px color-mix(in srgb, var(--c) 16%, transparent); animation: breathe 2.6s ease-in-out infinite; }
  @keyframes breathe { 50% { box-shadow: 0 0 0 9px color-mix(in srgb, var(--c) 4%, transparent); } }
  .caret { color: var(--ghost); display: grid; transition: color 120ms, transform 120ms; }
  :global(.trigger.custom:hover) .caret { color: var(--dim); transform: translateY(2px); }

  .timer {
    font-size: 112px; font-weight: 300; letter-spacing: -0.045em; line-height: 1;
    margin: 16px 0 0 -5px;
  }
  .timer.idle { color: var(--ghost); }
  .sec { color: var(--ghost); font-size: 0.5em; letter-spacing: -0.02em; }
  .timer:not(.idle) .sec { color: #5e5a53; }

  .controls { display: flex; align-items: center; gap: 12px; margin-top: 28px; min-width: 0; }
  .go { min-width: 108px; }
  .note {
    flex: 1; min-width: 80px; height: 36px; margin-left: 8px; padding: 0; border: 0; outline: none; background: none;
    color: var(--muted); user-select: text;
  }
  .note::placeholder { color: var(--faint); }
  .note:focus { color: var(--text); }
  .aside { color: var(--faint); font-size: 13px; white-space: nowrap; }
  .since { padding: 6px 10px; border-radius: 14px; }
  .since:hover { color: var(--text); background: var(--hover); }

  .drain { height: 3px; margin-top: 22px; max-width: 460px; border-radius: 3px; background: var(--line); overflow: hidden; }
  .drain span { display: block; height: 100%; background: var(--accent); transition: width 1s linear; }

  .banner { display: flex; align-items: center; gap: 12px; margin: -6px 0 14px; color: var(--accent-text); font-size: 13.5px; }
  .link { color: var(--text); font-weight: 600; }
  .link:hover { text-decoration: underline; text-underline-offset: 3px; }
</style>
