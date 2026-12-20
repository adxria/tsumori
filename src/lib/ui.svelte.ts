import type { Entry } from "./types";

export type EntryDraft =
  | { mode: "new"; context: string | null; start: number; end: number; note: string }
  | { mode: "edit"; entry: Entry }
  | { mode: "running" };

export type ContextDraft =
  | { mode: "new"; parent: string | null }
  | { mode: "edit"; id: string };

class Ui {
  entry = $state<EntryDraft | null>(null);
  context = $state<ContextDraft | null>(null);
  deleting = $state<string | null>(null);
  palette = $state(false);
  settings = $state(false);

  get anyOpen() {
    return !!(this.entry || this.context || this.deleting || this.palette || this.settings);
  }
}

export const ui = new Ui();
