<script lang="ts">
  import { app } from "../lib/state.svelte";
  import {
    HOUR, addDays, addMonths, hm, monthShort, monthYear, overlap, shortDate,
    startOfMonth, startOfWeek, startOfYear, weekday, words,
  } from "../lib/time";
  import { NONE, directTotals, flatten, rollup, rootOf } from "../lib/tree";
  import Icon from "../components/Icon.svelte";

  type Span = "week" | "month" | "year";
  let span = $state<Span>("week");
  let anchor = $state(app.today);

  let from = $derived(
    span === "week" ? startOfWeek(anchor, app.data.settings.weekStart) : span === "month" ? startOfMonth(anchor) : startOfYear(anchor),
  );
  let to = $derived(span === "week" ? addDays(from, 7) : span === "month" ? addMonths(from, 1) : addMonths(from, 12));

  let title = $derived(
    span === "week"
      ? `${shortDate(from)} – ${shortDate(addDays(to, -1))}`
      : span === "month" ? monthYear(from) : String(new Date(from).getFullYear()),
  );

  function shift(n: number) {
    anchor = span === "week" ? addDays(from, 7 * n) : span === "month" ? addMonths(from, n) : addMonths(from, 12 * n);
  }
  let isCurrent = $derived(app.today >= from && app.today < to);

  // Buckets: days for week/month, months for year.
  let buckets = $derived.by(() => {
    const list: { from: number; to: number; label: string }[] = [];
    if (span === "year") {
      for (let i = 0; i < 12; i++) list.push({ from: addMonths(from, i), to: addMonths(from, i + 1), label: monthShort(addMonths(from, i)) });
    } else {
      for (let t = from; t < to; t = addDays(t, 1)) {
        list.push({ from: t, to: addDays(t, 1), label: span === "week" ? weekday(t) : String(new Date(t).getDate()) });
      }
    }
    return list;
  });

  let roots = $derived(app.tree.map((n) => n.ctx));

  let rootIds = $derived(new Map(app.data.contexts.map((c) => [c.id, rootOf(app.data.contexts, c.id)])));
  let inRange = $derived(app.live.filter((e) => e.end > from && e.start < to));

  let columns = $derived.by(() => {
    return buckets.map((b) => {
      const parts = new Map<string, number>();
      let sum = 0;
      for (const e of inRange) {
        const d = overlap(e.start, e.end, b.from, b.to);
        if (!d) continue;
        const r = (e.context && rootIds.get(e.context)) || NONE;
        parts.set(r, (parts.get(r) ?? 0) + d);
        sum += d;
      }
      return { ...b, parts, sum, today: span !== "year" && b.from === app.today };
    });
  });
  let max = $derived(Math.max(span === "year" ? 40 * HOUR : 4 * HOUR, ...columns.map((c) => c.sum)));
  let gridStep = $derived.by(() => {
    const steps = [1, 2, 4, 8, 12, 20, 40, 80, 120, 200].map((h) => h * HOUR);
    return steps.find((s) => max / s <= 4) ?? steps[steps.length - 1];
  });
  let ceiling = $derived(Math.ceil(max / gridStep) * gridStep);

  let direct = $derived(directTotals(inRange, from, to));
  let totals = $derived(rollup(app.data.contexts, direct));
  let total = $derived([...direct.values()].reduce((a, b) => a + b, 0));
  let elapsedDays = $derived(Math.max(1, Math.round((Math.min(to, addDays(app.today, 1)) - from) / 86_400_000)));
  let activeDays = $derived(span === "year" ? null : columns.filter((c) => c.sum > 0).length);
  let best = $derived(columns.reduce<(typeof columns)[number] | null>((b, c) => (c.sum > (b?.sum ?? 0) ? c : b), null));

  let breakdown = $derived(flatten(app.tree).filter((n) => (totals.get(n.ctx.id) ?? 0) > 0));
  let untagged = $derived(direct.get(NONE) ?? 0);

  let hover = $state<number | null>(null);
</script>

<div class="insights">
  <header>
    <div class="tabs">
      <button class:on={span === "week"} onclick={() => (span = "week")}>Week</button>
      <button class:on={span === "month"} onclick={() => (span = "month")}>Month</button>
      <button class:on={span === "year"} onclick={() => (span = "year")}>Year</button>
    </div>
    <div class="nav">
      <button class="icon-btn" onclick={() => shift(-1)} aria-label="Previous"><Icon name="left" size={16} /></button>
      <button class="icon-btn" onclick={() => shift(1)} aria-label="Next"><Icon name="right" size={16} /></button>
    </div>
    <h2>{title}</h2>
    {#if !isCurrent}<button class="btn sm ghost" onclick={() => (anchor = app.today)}>Now</button>{/if}
  </header>

  <div class="scroll">
    <div class="stats">
      <div class="stat">
        <span class="label">Total</span>
        <span class="v num">{hm(total)}</span>
      </div>
      <div class="stat">
        <span class="label">Daily average</span>
        <span class="v num">{hm(total / elapsedDays)}</span>
        {#if activeDays !== null}<span class="s">{activeDays} active {activeDays === 1 ? "day" : "days"}</span>{/if}
      </div>
      <div class="stat">
        <span class="label">{span === "year" ? "Best month" : "Best day"}</span>
        <span class="v num">{best ? hm(best.sum) : "–"}</span>
        {#if best}<span class="s">{span === "year" ? best.label : `${weekday(best.from)} ${new Date(best.from).getDate()}`}</span>{/if}
      </div>
    </div>

    <section class="chart">
      <div class="plot" style:--n={columns.length}>
        {#each Array(Math.round(ceiling / gridStep) + 1) as _, i}
          <div class="gl" style:bottom="{(i * gridStep / ceiling) * 100}%"><span class="num">{i * gridStep / HOUR}h</span></div>
        {/each}
        <div class="cols">
          {#each columns as c, i (c.from)}
            <div class="c" role="presentation" onpointerenter={() => (hover = i)} onpointerleave={() => (hover = null)}>
              <div class="stack" style:height="{(c.sum / ceiling) * 100}%">
                {#each [...roots.map((r) => r.id), NONE] as r}
                  {#if c.parts.get(r)}
                    <span style:flex-grow={c.parts.get(r)} style:--c={r === NONE ? "#55555f" : app.color(r)}></span>
                  {/if}
                {/each}
              </div>
              {#if hover === i && c.sum > 0}
                <div class="tip" class:right={i > columns.length / 2}>
                  <b>{span === "year" ? c.label : `${weekday(c.from)} ${shortDate(c.from)}`} · {hm(c.sum)}</b>
                  {#each [...c.parts].sort((a, b) => b[1] - a[1]) as [r, ms]}
                    <span><i class="dot" style:--c={r === NONE ? "#55555f" : app.color(r)}></i>{r === NONE ? "No context" : app.name(r)}<em class="num">{hm(ms)}</em></span>
                  {/each}
                </div>
              {/if}
            </div>
          {/each}
        </div>
      </div>
      <div class="labels" style:--n={columns.length}>
        {#each columns as c, i (c.from)}
          <span class:today={c.today}>{span === "month" && columns.length > 20 && i % 2 === 1 ? "" : c.label}</span>
        {/each}
      </div>
    </section>

    <section class="table">
      <div class="th"><span class="label">Context</span><span class="label">Time</span><span class="label">Share</span></div>
      {#each breakdown as n (n.ctx.id)}
        {@const ms = totals.get(n.ctx.id) ?? 0}
        <div class="tr" class:parent={n.children.length > 0} style:--depth={n.depth} style:--c={n.ctx.color}>
          <span class="tn"><span class="dot"></span>{n.ctx.name}</span>
          <span class="bar"><span style:width="{total ? (ms / total) * 100 : 0}%"></span></span>
          <span class="num t">{hm(ms)}</span>
          <span class="num p">{total ? Math.round((ms / total) * 100) : 0}%</span>
        </div>
      {:else}
        {#if !untagged}<p class="none">Nothing tracked in this period.</p>{/if}
      {/each}
      {#if untagged}
        <div class="tr" style:--depth={0} style:--c="#55555f">
          <span class="tn muted"><span class="dot"></span>No context</span>
          <span class="bar"><span style:width="{(untagged / total) * 100}%"></span></span>
          <span class="num t">{hm(untagged)}</span>
          <span class="num p">{Math.round((untagged / total) * 100)}%</span>
        </div>
      {/if}
    </section>
  </div>
</div>

<style>
  .insights { height: 100%; display: grid; grid-template-rows: auto minmax(0, 1fr); gap: 22px; padding: 26px 48px 0 56px; }
  header { display: flex; align-items: center; gap: 14px; }
  .nav { display: flex; gap: 2px; margin-left: 10px; }
  h2 { margin: 0; font-size: 28px; font-weight: 600; letter-spacing: -0.015em; }
  .scroll { overflow-y: auto; display: grid; gap: 34px; align-content: start; padding-bottom: 28px; margin-right: -20px; padding-right: 20px; }

  .stats { display: grid; grid-template-columns: repeat(3, 1fr); gap: 40px; }
  .stat { display: grid; gap: 4px; align-content: start; }
  .v { font-size: 44px; font-weight: 300; letter-spacing: -0.03em; line-height: 1.1; }
  .s { color: var(--faint); font-size: 12.5px; }

  .chart { padding-left: 34px; }
  .plot { position: relative; height: 220px; }
  .gl { position: absolute; left: 0; right: 0; height: 1px; background: var(--line); }
  .gl span { position: absolute; right: calc(100% + 10px); top: -8px; font-size: 10.5px; color: var(--faint); }
  .cols { position: absolute; inset: 0; display: grid; grid-template-columns: repeat(var(--n), 1fr); gap: clamp(2px, 1.2vw, 16px); align-items: end; }
  .c { position: relative; height: 100%; display: flex; align-items: flex-end; justify-content: center; }
  .stack { width: min(100%, 46px); display: flex; flex-direction: column-reverse; gap: 2px; transition: height 300ms cubic-bezier(0.2, 0.7, 0.3, 1); }
  .stack span { background: var(--c); min-height: 2px; border-radius: 4px; }
  .c:hover .stack { filter: brightness(1.12); }
  .tip {
    position: absolute; left: 50%; top: 0; z-index: 5; min-width: 190px;
    display: grid; gap: 5px; padding: 12px 14px; border-radius: 12px;
    background: var(--raised); border: 1px solid var(--line-strong); box-shadow: var(--shadow-lg);
    font-size: 12px; pointer-events: none; transform: translate(-50%, -105%);
  }
  .tip.right { left: auto; right: 50%; transform: translate(0, -105%); }
  .tip span { display: flex; align-items: center; gap: 8px; color: var(--muted); }
  .tip em { margin-left: auto; font-style: normal; color: var(--text); }
  .labels { display: grid; grid-template-columns: repeat(var(--n), 1fr); gap: clamp(2px, 1.2vw, 16px); margin-top: 10px; }
  .labels span { text-align: center; font-size: 11px; color: var(--faint); white-space: nowrap; }
  .labels .today { color: var(--accent-text); font-weight: 600; }

  .th, .tr { display: grid; grid-template-columns: minmax(160px, 1.1fr) 1.6fr 72px 56px; align-items: center; gap: 18px; }
  .th { height: 30px; align-items: end; padding-bottom: 8px; }
  .th span:nth-child(2) { grid-column: 3; text-align: right; }
  .th span:nth-child(3) { text-align: right; }
  .tr { height: 34px; border-top: 1px solid var(--line); }
  .tn { display: flex; align-items: center; gap: 9px; padding-left: calc(var(--depth) * 22px); overflow: hidden; white-space: nowrap; text-overflow: ellipsis; color: var(--soft); }
  .tr.parent .tn { color: var(--text); font-weight: 600; }
  .tn.muted { color: var(--faint); font-style: italic; }
  .bar { height: 4px; border-radius: 4px; background: var(--line); overflow: hidden; }
  .bar span { display: block; height: 100%; border-radius: 4px; background: var(--c); }
  .t { text-align: right; font-weight: 500; }
  .p { text-align: right; color: var(--faint); }
  .none { margin: 0; padding: 20px 0; color: var(--faint); border-top: 1px solid var(--line); }
</style>
