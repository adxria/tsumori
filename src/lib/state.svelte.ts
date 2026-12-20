import { api, listen } from "./api";
import { emptyData, type Data, type Entry } from "./types";
import { ancestry, buildTree, flatten } from "./tree";
import { MIN, overlap, startOfDay } from "./time";

export const PALETTE = [
  "#ff8f70", "#f7b955", "#e3d26f", "#9ad27e", "#5fd4a8", "#56c8e0",
  "#6aa8ff", "#9b8cff", "#d68cff", "#ff86c8", "#ff6b81", "#b9ada1",
];
export const IDLE_ACCENT = "#ff8f70";

export type View = "track" | "timeline" | "insights";

class AppStore {
  data = $state<Data>(emptyData());
  now = $state(Date.now());
  loaded = $state(false);
  view = $state<View>("track");
  /** Day shown on the timeline. */
  day = $state(startOfDay(Date.now()));

  byId = $derived(new Map(this.data.contexts.map((c) => [c.id, c])));
  tree = $derived(buildTree(this.data.contexts));
  /** Every context in tree order, ignoring collapse. */
  ordered = $derived(flatten(this.tree, true));
  today = $derived(startOfDay(this.now));

  /** Entries plus the running timer as a virtual entry ending now. */
  live = $derived.by((): Entry[] => {
    const r = this.data.running;
    if (!r) return this.data.entries;
    return [...this.data.entries, { id: "running", context: r.context, start: r.start, end: Math.max(this.now, r.start), note: r.note }];
  });

  runningAncestry = $derived(new Set(ancestry(this.data.contexts, this.data.running?.context ?? null)));

  accent = $derived.by(() => {
    const id = this.data.running?.context;
    return (id && this.byId.get(id)?.color) || IDLE_ACCENT;
  });

  /** Focus stretch: tracked time since the last break, counted from today. */
  focusStart = $derived(Math.max(this.data.lastBreak?.end ?? 0, this.today));
  focused = $derived.by(() => {
    let ms = 0;
    for (const e of this.live) ms += overlap(e.start, e.end, this.focusStart, this.now);
    return ms;
  });
  earnedBreak = $derived(Math.floor((this.focused * this.data.settings.breakPercent) / 100 / 1000) * 1000);

  name(id: string | null | undefined): string {
    if (!id) return "No context";
    return this.byId.get(id)?.name ?? "No context";
  }

  path(id: string | null | undefined): string[] {
    if (!id) return [];
    return ancestry(this.data.contexts, id).reverse().map((i) => this.byId.get(i)?.name ?? "");
  }

  color(id: string | null | undefined): string {
    return (id && this.byId.get(id)?.color) || "#6b6b78";
  }

  /** The context someone most likely wants next. */
  lastContext(): string | null {
    if (this.data.running) return this.data.running.context;
    let best: Entry | null = null;
    for (const e of this.data.entries) if (!best || e.end > best.end) best = e;
    return best?.context ?? null;
  }

  async init() {
    this.data = await api.getState();
    await listen("state", (p) => (this.data = p as Data));
    this.loaded = true;
    setInterval(() => (this.now = Date.now()), 1000);
  }
}

export const app = new AppStore();

// ----- toasts ---------------------------------------------------------------

export interface Toast { id: number; text: string; kind: "info" | "error" }
export const toasts = $state<Toast[]>([]);
let toastId = 0;
export function toast(text: string, kind: Toast["kind"] = "info") {
  const id = ++toastId;
  toasts.push({ id, text, kind });
  setTimeout(() => {
    const i = toasts.findIndex((t) => t.id === id);
    if (i >= 0) toasts.splice(i, 1);
  }, kind === "error" ? 5000 : 3000);
}

/** Runs a command and surfaces its error as a toast instead of throwing. */
export async function run<T>(p: Promise<T>): Promise<T | undefined> {
  try {
    return await p;
  } catch (e) {
    toast(String(e), "error");
    return undefined;
  }
}

export const minutes = (n: number) => n * MIN;
