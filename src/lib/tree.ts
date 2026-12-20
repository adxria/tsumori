import type { Context, Entry } from "./types";
import { overlap } from "./time";

export interface Node {
  ctx: Context;
  depth: number;
  children: Node[];
}

export const NONE = "__none__";

export function buildTree(contexts: Context[]): Node[] {
  const byParent = new Map<string | null, Context[]>();
  const ids = new Set(contexts.map((c) => c.id));
  for (const c of contexts) {
    const p = c.parent && ids.has(c.parent) ? c.parent : null;
    if (!byParent.has(p)) byParent.set(p, []);
    byParent.get(p)!.push(c);
  }
  const make = (parent: string | null, depth: number): Node[] =>
    (byParent.get(parent) ?? [])
      .slice()
      .sort((a, b) => a.order - b.order || a.name.localeCompare(b.name))
      .map((ctx) => ({ ctx, depth, children: make(ctx.id, depth + 1) }));
  return make(null, 0);
}

/** Depth-first list of visible rows, honouring collapsed branches. */
export function flatten(nodes: Node[], all = false, out: Node[] = []): Node[] {
  for (const n of nodes) {
    out.push(n);
    if (all || !n.ctx.collapsed) flatten(n.children, all, out);
  }
  return out;
}

/** Time tracked directly on each context (key NONE for untagged time). */
export function directTotals(entries: Entry[], from: number, to: number): Map<string, number> {
  const out = new Map<string, number>();
  for (const e of entries) {
    const d = overlap(e.start, e.end, from, to);
    if (d <= 0) continue;
    const k = e.context ?? NONE;
    out.set(k, (out.get(k) ?? 0) + d);
  }
  return out;
}

/** Each context's own time plus everything tracked anywhere below it. */
export function rollup(contexts: Context[], direct: Map<string, number>): Map<string, number> {
  const parent = new Map(contexts.map((c) => [c.id, c.parent]));
  const total = new Map<string, number>();
  for (const [id, ms] of direct) {
    if (id === NONE) continue;
    let cur: string | null | undefined = id;
    let guard = 0;
    while (cur && guard++ < 512) {
      total.set(cur, (total.get(cur) ?? 0) + ms);
      cur = parent.get(cur);
    }
  }
  return total;
}

export function ancestry(contexts: Context[], id: string | null): string[] {
  const parent = new Map(contexts.map((c) => [c.id, c.parent]));
  const out: string[] = [];
  let cur = id;
  while (cur && out.length < 512) {
    out.push(cur);
    cur = parent.get(cur) ?? null;
  }
  return out;
}

export function rootOf(contexts: Context[], id: string | null): string | null {
  const chain = ancestry(contexts, id);
  return chain.length ? chain[chain.length - 1] : null;
}
