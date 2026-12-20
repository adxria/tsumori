<script lang="ts">
  let { size = 18 }: { size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true" data-tauri-drag-region>
  <rect x="8" y="4.5" width="8" height="3.6" rx="1.8" fill="#f4efe9" />
  <rect x="5" y="10.2" width="14" height="3.6" rx="1.8" fill="#ffc7a8" />
  <rect x="2" y="15.9" width="20" height="4" rx="2" fill="var(--accent)" />
</svg>
