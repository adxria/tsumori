<script lang="ts">
  let { name, size = 16, stroke = 1.75 }: { name: string; size?: number; stroke?: number } = $props();

  const paths: Record<string, string> = {
    play: "M8 5.5v13a1 1 0 0 0 1.5.86l10.4-6.5a1 1 0 0 0 0-1.72L9.5 4.64A1 1 0 0 0 8 5.5Z",
    stop: "M7 6h10a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1H7a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1Z",
    plus: "M12 5v14M5 12h14",
    chevron: "m9 6 6 6-6 6",
    down: "m6 9 6 6 6-6",
    left: "m15 6-6 6 6 6",
    right: "m9 6 6 6-6 6",
    more: "M5 12h.01M12 12h.01M19 12h.01",
    search: "m20 20-4.2-4.2M17 10.5a6.5 6.5 0 1 1-13 0 6.5 6.5 0 0 1 13 0Z",
    gear: "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6Z M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1.08-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1.08 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.85 1 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z",
    minimize: "M5 12h14",
    maximize: "M6 6h12v12H6z",
    close: "M6 6l12 12M18 6 6 18",
    cup: "M5 8h11v5a5 5 0 0 1-5 5h-1a5 5 0 0 1-5-5V8Z M16 9h1.5a2.5 2.5 0 0 1 0 5H16 M8 3.5v1.5 M11 3.5v1.5 M14 3.5v1.5",
    trash: "M4 7h16 M10 11v6 M14 11v6 M6 7l1 12a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2l1-12 M9 7V5a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2",
    edit: "M4 20h4L19 9l-4-4L4 16v4Z M13.5 6.5l4 4",
    check: "m5 12.5 4.5 4.5L19 7.5",
    clock: "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18Z M12 7v5l3 2",
    layers: "m12 4 8 4-8 4-8-4 8-4Z M4 12l8 4 8-4 M4 16l8 4 8-4",
    timeline: "M4 6h7 M4 12h12 M4 18h9",
    chart: "M5 19V11 M10 19V5 M15 19v-6 M20 19V9",
    focus: "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18Z M12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8Z",
    folder: "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7Z",
    download: "M12 4v11 M7 10l5 5 5-5 M5 20h14",
    upload: "M12 20V9 M7 14l5-5 5 5 M5 4h14",
    return: "M9 10 4 15l5 5 M4 15h11a5 5 0 0 0 0-10h-1",
  };
  const filled = new Set(["play", "stop"]);
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill={filled.has(name) ? "currentColor" : "none"}
  stroke={filled.has(name) ? "none" : "currentColor"}
  stroke-width={stroke}
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  <path d={paths[name] ?? ""} />
</svg>
