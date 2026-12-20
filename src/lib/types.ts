export interface Context {
  id: string;
  name: string;
  color: string;
  parent: string | null;
  order: number;
  collapsed: boolean;
  created: number;
}

export interface Entry {
  id: string;
  context: string | null;
  start: number;
  end: number;
  note: string;
}

export interface Running {
  context: string | null;
  start: number;
  note: string;
}

export interface Rest {
  start: number;
  end: number;
  resumeContext: string | null;
  hadTimer: boolean;
}

export interface LastBreak {
  end: number;
  resumeContext: string | null;
  hadTimer: boolean;
}

export interface Settings {
  breakPercent: number;
  focusEnabled: boolean;
  closeToTray: boolean;
  weekStart: number;
  sound: boolean;
}

export interface Data {
  version: number;
  contexts: Context[];
  entries: Entry[];
  running: Running | null;
  rest: Rest | null;
  lastBreak: LastBreak | null;
  settings: Settings;
}

export const emptyData = (): Data => ({
  version: 1,
  contexts: [],
  entries: [],
  running: null,
  rest: null,
  lastBreak: null,
  settings: { breakPercent: 20, focusEnabled: true, closeToTray: true, weekStart: 1, sound: true },
});
