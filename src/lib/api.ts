import type { Data, Settings } from "./types";

type Args = Record<string, unknown>;
type Invoke = <T>(cmd: string, args?: Args) => Promise<T>;
type Listen = (event: string, cb: (payload: unknown) => void) => Promise<() => void>;

export const inTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

let invokeImpl: Invoke;
let listenImpl: Listen;

if (inTauri) {
  const core = await import("@tauri-apps/api/core");
  const event = await import("@tauri-apps/api/event");
  invokeImpl = core.invoke;
  listenImpl = (name, cb) => event.listen(name, (e) => cb(e.payload));
} else {
  // Browser preview with sample data, used for interface work.
  const preview = await import("./preview");
  invokeImpl = preview.invoke;
  listenImpl = preview.listen;
}

export const listen = (event: string, cb: (payload: unknown) => void) => listenImpl(event, cb);

export const api = {
  getState: () => invokeImpl<Data>("get_state"),
  ready: () => invokeImpl<void>("app_ready"),

  start: (context: string | null, note = "") => invokeImpl<void>("start_timer", { context, note }),
  stop: () => invokeImpl<void>("stop_timer"),
  updateRunning: (context: string | null, start: number, note: string) =>
    invokeImpl<void>("update_running", { context, start, note }),
  discardRunning: () => invokeImpl<void>("discard_running"),

  startBreak: (durationMs: number) => invokeImpl<void>("start_break", { durationMs }),
  endBreak: () => invokeImpl<void>("end_break"),

  createContext: (name: string, color: string, parent: string | null) =>
    invokeImpl<string>("create_context", { name, color, parent }),
  updateContext: (id: string, name: string, color: string) =>
    invokeImpl<void>("update_context", { id, name, color }),
  setCollapsed: (id: string, collapsed: boolean) => invokeImpl<void>("set_collapsed", { id, collapsed }),
  moveContext: (id: string, parent: string | null, before: string | null = null) =>
    invokeImpl<void>("move_context", { id, parent, before }),
  deleteContext: (id: string, keepTime: boolean) => invokeImpl<void>("delete_context", { id, keepTime }),

  addEntry: (context: string | null, start: number, end: number, note: string) =>
    invokeImpl<string>("add_entry", { context, start, end, note }),
  updateEntry: (id: string, context: string | null, start: number, end: number, note: string) =>
    invokeImpl<void>("update_entry", { id, context, start, end, note }),
  deleteEntry: (id: string) => invokeImpl<void>("delete_entry", { id }),

  updateSettings: (settings: Settings) => invokeImpl<void>("update_settings", { settings }),
  getAutostart: () => invokeImpl<boolean>("get_autostart"),
  setAutostart: (enabled: boolean) => invokeImpl<void>("set_autostart", { enabled }),
  dataFolder: () => invokeImpl<string>("data_folder"),

  exportJson: () => invokeImpl<boolean>("export_json"),
  exportCsv: () => invokeImpl<boolean>("export_csv"),
  importJson: () => invokeImpl<boolean>("import_json"),
};

export async function windowControl(action: "minimize" | "maximize" | "close" | "drag") {
  if (!inTauri) return;
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  const w = getCurrentWindow();
  if (action === "minimize") await w.minimize();
  else if (action === "maximize") await w.toggleMaximize();
  else if (action === "close") await w.close();
  else await w.startDragging();
}
