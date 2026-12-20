export const MIN = 60_000;
export const HOUR = 3_600_000;
export const DAY = 86_400_000;

export function startOfDay(t: number): number {
  const d = new Date(t);
  d.setHours(0, 0, 0, 0);
  return d.getTime();
}

/** Adds calendar days, so DST changes don't shift midnight. */
export function addDays(t: number, n: number): number {
  const d = new Date(t);
  d.setDate(d.getDate() + n);
  return d.getTime();
}

export function startOfWeek(t: number, weekStart: number): number {
  const d = new Date(startOfDay(t));
  const diff = (d.getDay() - weekStart + 7) % 7;
  return addDays(d.getTime(), -diff);
}

export function startOfMonth(t: number): number {
  const d = new Date(t);
  return new Date(d.getFullYear(), d.getMonth(), 1).getTime();
}

export function addMonths(t: number, n: number): number {
  const d = new Date(t);
  return new Date(d.getFullYear(), d.getMonth() + n, 1).getTime();
}

export function startOfYear(t: number): number {
  return new Date(new Date(t).getFullYear(), 0, 1).getTime();
}

/** 5:40 — hours and minutes, for totals. */
export function hm(ms: number): string {
  const m = Math.floor(Math.max(0, ms) / MIN);
  return `${Math.floor(m / 60)}:${String(m % 60).padStart(2, "0")}`;
}

/** 5h 40m — friendlier form for prose. */
export function words(ms: number): string {
  const m = Math.round(Math.max(0, ms) / MIN);
  if (m < 60) return `${m}m`;
  const h = Math.floor(m / 60);
  return m % 60 ? `${h}h ${m % 60}m` : `${h}h`;
}

/** Live timer: [h:mm, ss]. */
export function clock(ms: number): [string, string] {
  const s = Math.floor(Math.max(0, ms) / 1000);
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  return [`${h}:${String(m).padStart(2, "0")}`, String(s % 60).padStart(2, "0")];
}

export function countdown(ms: number): string {
  const s = Math.ceil(Math.max(0, ms) / 1000);
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
}

const timeFmt = new Intl.DateTimeFormat(undefined, { hour: "numeric", minute: "2-digit" });
export const timeOf = (t: number) => timeFmt.format(t);

const dayFmt = new Intl.DateTimeFormat(undefined, { weekday: "long", day: "numeric", month: "long" });
export const longDay = (t: number) => dayFmt.format(t);

const wdFmt = new Intl.DateTimeFormat(undefined, { weekday: "short" });
export const weekday = (t: number) => wdFmt.format(t);

const monFmt = new Intl.DateTimeFormat(undefined, { month: "short" });
export const monthShort = (t: number) => monFmt.format(t);

const monYearFmt = new Intl.DateTimeFormat(undefined, { month: "long", year: "numeric" });
export const monthYear = (t: number) => monYearFmt.format(t);

const shortDateFmt = new Intl.DateTimeFormat(undefined, { day: "numeric", month: "short" });
export const shortDate = (t: number) => shortDateFmt.format(t);

/** Values for <input type="date"> and <input type="time">. */
export function toDateInput(t: number): string {
  const d = new Date(t);
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}
export function toTimeInput(t: number): string {
  const d = new Date(t);
  return `${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`;
}
export function fromInputs(date: string, time: string): number {
  const [y, mo, da] = date.split("-").map(Number);
  const [h, mi] = time.split(":").map(Number);
  return new Date(y, mo - 1, da, h || 0, mi || 0).getTime();
}

export const overlap = (s: number, e: number, from: number, to: number) =>
  Math.max(0, Math.min(e, to) - Math.max(s, from));
