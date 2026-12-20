<script lang="ts">
  import type { Snippet } from "svelte";
  import { fade, scale } from "svelte/transition";
  import { cubicOut } from "svelte/easing";

  let {
    title,
    onclose,
    width = 440,
    children,
    footer,
  }: { title?: string; onclose: () => void; width?: number; children: Snippet; footer?: Snippet } = $props();

  function key(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.stopPropagation();
      onclose();
    }
  }
</script>

<svelte:window onkeydown={key} />

<div class="backdrop" transition:fade={{ duration: 140 }} onpointerdown={(e) => e.target === e.currentTarget && onclose()} role="presentation">
  <div class="card" style:width="{width}px" role="dialog" aria-modal="true" aria-label={title} transition:scale={{ duration: 180, start: 0.96, easing: cubicOut }}>
    {#if title}<h2>{title}</h2>{/if}
    <div class="body">{@render children()}</div>
    {#if footer}<footer>{@render footer()}</footer>{/if}
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: grid;
    place-items: center;
    background: rgb(6 6 9 / 0.55);
    backdrop-filter: blur(6px);
  }
  .card {
    max-width: calc(100vw - 48px);
    max-height: calc(100vh - 80px);
    overflow: auto;
    background: var(--raised);
    border: 1px solid var(--line-strong);
    border-radius: var(--r-lg);
    box-shadow: var(--shadow-lg);
    padding: 22px 24px 20px;
  }
  h2 {
    margin: 0 0 18px;
    font-size: 15px;
    font-weight: 600;
    letter-spacing: 0.01em;
  }
  footer {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 22px;
  }
</style>
