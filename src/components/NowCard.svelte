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

  // Selection and note used for the next start while idle.
  let pending = $state<string | null>(app.lastContext());
  let pendingNote = $state("");
  let note = $state(app.data.running?.note ?? "");
  let dismissedBreak = $state(0);

  $effect(() => {
    note = app.data.running?.note ?? "";
  });

  let current = $derived(running ? running.context : pending);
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

  function resume() {
    const lb = recentBreak;
    if (lb) run(api.start(lb.resumeContext));
  }

  let breakLeft = $derived(rest ? rest.end - app.now : 0);
  let breakProgress = $derived(rest ? Math.min(1, (app.now - rest.start) / (rest.end - rest.start)) : 0);
</script>

<section class="panel now" class:active={!!running} class:resting={!!rest}>
  {#if rest}
    <div class="row" in:fade={{ duration: 200 }}>
      <div class="main">
        <div class="eyebrow"><Icon name="cup" size={15} /> On a break</div>
        <div class="timer num">{countdown(breakLeft)}</div>
        <p class="sub">
          Ends at {timeOf(rest.end)}{#if rest.resumeContext}&nbsp;· then back to <b>{app.name(rest.resumeContext)}</b>{/if}
        </p>
      </div>
      <button class="btn" onclick={() => run(api.endBreak())}>End break</button>
    </div>
    <div class="drain"><div style:width="{(1 - breakProgress) * 100}%"></div></div>
  {:else}
    {#if recentBreak}
      <div class="banner" transition:fade={{ duration: 160 }}>
        <span>Break's over{#if recentBreak.resumeContext}. Back to <b>{app.name(recentBreak.resumeContext)}</b>?{/if}</span>
        <button class="btn small primary" onclick={resume}><Icon name="play" size={12} /> Resume</button>
        <button class="icon-btn" onclick={() => (dismissedBreak = recentBreak!.end)} aria-label="Dismiss"><Icon name="close" size={14} /></button>
      </div>
    {/if}

    <div class="row">
      <div class="main">
        <ContextPicker value={current} onpick={pick} size="lg" placeholder="No context" />
        <div class="timer num" class:idle={!running}>
          {elapsed[0]}<span class="sec">:{elapsed[1]}</span>
        </div>
        <div class="meta">
          {#if running}
            <input class="note" bind:value={note} onblur={saveNote} onkeydown={(e) => e.key === "Enter" && (e.currentTarget as HTMLInputElement).blur()} placeholder="What are you working on?" spellcheck="false" />
            <button class="since" onclick={() => (ui.entry = { mode: "running" })} title="Edit start time">since {timeOf(running.start)}</button>
          {:else}
            <input class="note" bind:value={pendingNote} onkeydown={(e) => e.key === "Enter" && toggle()} placeholder="What are you working on?" spellcheck="false" />
          {/if}
        </div>
      </div>

      <button class="go" class:stop={!!running} onclick={toggle} aria-label={running ? "Stop" : "Start"} title={running ? "Stop" : "Start"}>
        <Icon name={running ? "stop" : "play"} size={26} />
      </button>
    </div>

    {#if app.data.settings.focusEnabled}
      <div class="focus">
        <div class="stat">
          <span class="k">Focused</span>
          <span class="v num">{words(app.focused)}</span>
        </div>
        <div class="stat">
          <span class="k">Break earned</span>
          <span class="v num">{words(app.earnedBreak)}</span>
          <span class="pct">{app.data.settings.breakPercent}%</span>
        </div>
        <div class="grow"></div>
        <button class="btn small" disabled={app.earnedBreak < MIN} onclick={() => run(api.startBreak(app.earnedBreak))}>
          <Icon name="cup" size={14} /> Take a break
        </button>
      </div>
    {/if}
  {/if}
</section>

<style>
  .now {
    position: relative;
    padding: 22px 26px 20px;
    overflow: hidden;
    transition: border-color 300ms, box-shadow 300ms;
  }
  .now.active {
    border-color: color-mix(in srgb, var(--accent) 22%, transparent);
    box-shadow: 0 0 0 1px color-mix(in srgb, var(--accent) 6%, transparent), 0 20px 60px -30px color-mix(in srgb, var(--accent) 45%, transparent);
  }
  .now::before {
    content: ""; position: absolute; inset: 0; pointer-events: none;
    background: radial-gradient(600px 220px at 0% 0%, color-mix(in srgb, var(--accent) 9%, transparent), transparent 70%);
    opacity: 0; transition: opacity 400ms;
  }
  .now.active::before, .now.resting::before { opacity: 1; }

  .row { position: relative; display: flex; align-items: center; gap: 24px; }
  .main { flex: 1; min-width: 0; display: grid; justify-items: start; }
  .main :global(.trigger) { margin-left: -12px; }

  .timer {
    font-family: var(--font-display);
    font-size: 68px;
    font-weight: 300;
    line-height: 1.05;
    letter-spacing: -0.02em;
    margin: 2px 0 6px;
  }
  .timer.idle { color: var(--faint); }
  .sec { color: var(--faint); font-size: 0.5em; letter-spacing: 0; margin-left: 2px; }

  .meta { display: flex; align-items: center; gap: 10px; width: 100%; }
  .note {
    flex: 1; min-width: 0; height: 30px; padding: 0; border: 0; outline: none; background: none;
    color: var(--muted); user-select: text;
  }
  .note::placeholder { color: var(--faint); }
  .note:focus { color: var(--text); }
  .since { color: var(--faint); font-size: 12.5px; padding: 4px 8px; border-radius: 6px; }
  .since:hover { color: var(--text); background: var(--hover); }

  .go {
    width: 68px; height: 68px; border-radius: 50%; flex: none;
    display: grid; place-items: center;
    background: var(--accent); color: #17110f;
    box-shadow: 0 10px 30px -8px color-mix(in srgb, var(--accent) 60%, transparent);
    transition: transform 120ms, background 200ms, box-shadow 200ms;
  }
  .go:hover { transform: scale(1.04); }
  .go:active { transform: scale(0.97); }
  .go :global(svg) { margin-left: 3px; }
  .go.stop :global(svg) { margin-left: 0; }

  .focus {
    position: relative;
    display: flex; align-items: center; gap: 26px;
    margin-top: 18px; padding-top: 16px; border-top: 1px solid var(--line);
  }
  .stat { display: flex; align-items: baseline; gap: 8px; }
  .k { color: var(--faint); font-size: 12.5px; }
  .v { font-weight: 600; }
  .pct { color: var(--faint); font-size: 11.5px; padding: 1px 6px; border: 1px solid var(--line-strong); border-radius: 6px; }
  .grow { flex: 1; }

  .eyebrow { display: flex; align-items: center; gap: 8px; color: var(--accent-text); font-weight: 500; }
  .sub { margin: 0; color: var(--muted); }
  .drain { position: relative; height: 4px; margin-top: 18px; border-radius: 4px; background: var(--line); overflow: hidden; }
  .drain div { height: 100%; background: var(--accent); border-radius: 4px; transition: width 1s linear; }

  .banner {
    position: relative;
    display: flex; align-items: center; gap: 12px;
    margin: -6px -10px 14px; padding: 8px 8px 8px 14px; border-radius: 12px;
    background: var(--accent-soft); color: var(--accent-text);
  }
  .banner span { flex: 1; }
  .banner b, .sub b { color: var(--text); font-weight: 600; }
</style>
