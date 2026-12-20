// In-memory stand-in for the Rust core, so the interface can be developed
// and previewed in a plain browser with `npm run dev`.
import { emptyData, type Context, type Data } from "./types";

const listeners = new Map<string, Set<(p: unknown) => void>>();
const uid = () => Math.random().toString(36).slice(2, 12);
const H = 3_600_000;
const M = 60_000;

function sample(): Data {
  const d = emptyData();
  const add = (name: string, color: string, parent: string | null) => {
    const c: Context = { id: uid(), name, color, parent, order: d.contexts.length, collapsed: false, created: 0 };
    d.contexts.push(c);
    return c.id;
  };
  const motion = add("Motion", "#e08a5c", null);
  const ae = add("After Effects", "#e9a26a", motion);
  const learning = add("Learning", "#f0b47c", ae);
  const client = add("Client work", "#d48aa8", ae);
  const blender = add("Blender", "#d6b25e", motion);
  const japanese = add("Japanese", "#6fae96", null);
  const reading = add("Reading", "#a9bf6f", japanese);
  const anki = add("Anki", "#7fc0b7", japanese);
  const code = add("Code", "#6f9bd1", null);
  const rust = add("Rust", "#8f93dc", code);
  const pool = [learning, learning, client, blender, ae, reading, anki, rust, rust, motion];

  const today = new Date();
  today.setHours(0, 0, 0, 0);
  for (let day = 20; day >= 0; day--) {
    const base = today.getTime() - day * 24 * H;
    let t = base + 9 * H + ((day * 7) % 5) * 10 * M;
    const blocks = day === 0 ? 6 : 2 + ((day * 13) % 4);
    for (let i = 0; i < blocks; i++) {
      const len = (25 + ((day * 31 + i * 17) % 80)) * M;
      const end = t + len;
      if (day === 0 && end > Date.now() - 40 * M) break;
      const ctx = pool[(day * 3 + i * 5) % pool.length];
      d.entries.push({ id: uid(), context: ctx, start: t, end, note: i === 1 ? "Keyframe practice" : "" });
      t = end + (10 + ((i * 23) % 50)) * M;
    }
  }
  d.running = { context: learning, start: Date.now() - 48 * M - 37_000, note: "Expressions deep dive" };
  return d;
}

let data = sample();

function emit() {
  const snap = structuredClone(data);
  listeners.get("state")?.forEach((cb) => cb(snap));
}

function stop(now: number) {
  const r = data.running;
  if (!r) return;
  data.running = null;
  if (now - r.start >= 1000) data.entries.push({ id: uid(), context: r.context, start: r.start, end: now, note: r.note });
}

function finishRest(now: number) {
  const r = data.rest;
  if (!r) return;
  data.rest = null;
  data.lastBreak = { end: Math.min(now, r.end), resumeContext: r.resumeContext, hadTimer: r.hadTimer };
}

function descendants(id: string): Set<string> {
  const out = new Set<string>();
  const stack = [id];
  while (stack.length) {
    const cur = stack.pop()!;
    for (const c of data.contexts) if (c.parent === cur && !out.has(c.id)) { out.add(c.id); stack.push(c.id); }
  }
  return out;
}

setInterval(() => {
  if (data.rest && data.rest.end <= Date.now()) {
    finishRest(Date.now());
    emit();
    listeners.get("break-ended")?.forEach((cb) => cb(null));
  }
}, 1000);

const handlers: Record<string, (a: any) => unknown> = {
  get_state: () => structuredClone(data),
  app_ready: () => {},
  start_timer: ({ context, note }) => { stop(Date.now()); finishRest(Date.now()); data.running = { context, start: Date.now(), note: note ?? "" }; },
  stop_timer: () => stop(Date.now()),
  update_running: ({ context, start, note }) => { if (data.running) data.running = { context, start, note }; },
  discard_running: () => { data.running = null; },
  start_break: ({ durationMs }) => {
    const r = data.running;
    stop(Date.now());
    data.rest = { start: Date.now(), end: Date.now() + durationMs, resumeContext: r?.context ?? null, hadTimer: !!r };
  },
  end_break: () => finishRest(Date.now()),
  create_context: ({ name, color, parent }) => {
    const id = uid();
    data.contexts.push({ id, name, color, parent, order: data.contexts.length + 1, collapsed: false, created: Date.now() });
    return id;
  },
  update_context: ({ id, name, color }) => { const c = data.contexts.find((c) => c.id === id); if (c) { c.name = name; c.color = color; } },
  set_collapsed: ({ id, collapsed }) => { const c = data.contexts.find((c) => c.id === id); if (c) c.collapsed = collapsed; },
  move_context: ({ id, parent, before }) => {
    if (parent && (parent === id || descendants(id).has(parent))) throw "A context can't be moved inside itself.";
    const c = data.contexts.find((c) => c.id === id)!;
    const b = data.contexts.find((x) => x.id === before);
    c.parent = parent;
    c.order = b && b.parent === parent ? b.order - 0.5 : Math.max(0, ...data.contexts.filter((x) => x.parent === parent).map((x) => x.order)) + 1;
  },
  delete_context: ({ id, keepTime }) => {
    const c = data.contexts.find((c) => c.id === id)!;
    if (keepTime) {
      data.contexts.forEach((x) => { if (x.parent === id) x.parent = c.parent; });
      data.entries.forEach((e) => { if (e.context === id) e.context = c.parent; });
      if (data.running && data.running.context === id) data.running.context = c.parent;
      data.contexts = data.contexts.filter((x) => x.id !== id);
    } else {
      const doomed = descendants(id); doomed.add(id);
      data.entries = data.entries.filter((e) => !e.context || !doomed.has(e.context));
      if (data.running?.context && doomed.has(data.running.context)) data.running = null;
      data.contexts = data.contexts.filter((x) => !doomed.has(x.id));
    }
  },
  add_entry: ({ context, start, end, note }) => { const id = uid(); data.entries.push({ id, context, start, end, note }); return id; },
  update_entry: ({ id, context, start, end, note }) => {
    const e = data.entries.find((e) => e.id === id);
    if (e) Object.assign(e, { context, start, end, note });
  },
  delete_entry: ({ id }) => { data.entries = data.entries.filter((e) => e.id !== id); },
  update_settings: ({ settings }) => { data.settings = settings; },
  get_autostart: () => false,
  set_autostart: () => {},
  data_folder: () => "%APPDATA%\\io.github.adxria.tsumori",
  export_json: () => false,
  export_csv: () => false,
  import_json: () => false,
};

const MUTATIONS = new Set(Object.keys(handlers).filter((k) => !["get_state", "app_ready", "get_autostart", "data_folder"].includes(k)));

export async function invoke<T>(cmd: string, args: Record<string, unknown> = {}): Promise<T> {
  const h = handlers[cmd];
  if (!h) throw `Unknown command ${cmd}`;
  const out = h(args);
  if (MUTATIONS.has(cmd)) queueMicrotask(emit);
  return out as T;
}

export async function listen(event: string, cb: (p: unknown) => void) {
  if (!listeners.has(event)) listeners.set(event, new Set());
  listeners.get(event)!.add(cb);
  return () => listeners.get(event)!.delete(cb);
}
