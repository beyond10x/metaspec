/**
 * Live state per part (D440 to D446): a store that a host feeds with events `{part_id, kind,
 * value, at}`, and the layout of the strip of live marks a box draws from it. Nothing here knows
 * a framework: `LiveMarks` draws the strip in React, and a wrapper of another form reads the same
 * store. The scene is read and never written; live state is no input of the layout.
 */
import {directStroke, EDGE_STROKE, MARKED_STROKE} from './direct.js';
import {width} from './text.js';
import type {Rect, Scene, SceneBox, SceneEdge} from './types.js';

/** The closed set of tones a status maps to (D442); the host's legend maps its values to them. */
export type LiveTone = 'ok' | 'info' | 'warn' | 'bad' | 'idle';

/** One event of the host's stream: a status (a word of the legend) or a counter (an absolute number). */
export interface LiveEvent {
  part_id: string;
  kind: string;
  value: string | number;
  /**
   * Orders the events of one part and kind (D441, D446): a finite number, read as milliseconds
   * since 1970 when it meets a date-time, or an RFC 3339 date-time string, ordered to the
   * nanosecond with its time zone applied.
   */
  at: number | string;
}

/** The host's legend of live state: its status kind with its values, and its counter kinds. */
export interface LiveLegend {
  status?: {kind: string; values: {value: string; tone: LiveTone; word: string}[]};
  /** `cap`: the largest value drawn as it is; a larger one is drawn `<cap>+`. Default 99. */
  counters?: {kind: string; word: string; cap?: number}[];
}

/** The live state of one part: a new object at each change. */
export interface LivePart {
  /** `at`: the event's own, as the host gave it. */
  status?: {value: string; tone: LiveTone; word: string; at: number | string};
  /** In the legend's order, only the counters that had an event. */
  counters: {kind: string; word: string; value: number; shown: string; at: number | string}[];
}

/** The store a host feeds; framework-neutral. */
export interface LiveStore {
  readonly legend: LiveLegend;
  /** The scenes whose boxes take live state, as given: never copied, never written. */
  readonly scenes: readonly Scene[];
  /** Applies one event. False when it was dropped or stale, or changed nothing. */
  apply(event: LiveEvent): boolean;
  /** Calls `fn` after each change of the part's state; returns the function that ends it. */
  subscribe(partId: string, fn: () => void): () => void;
  get(partId: string): LivePart | undefined;
  /** Events no box can show: an unknown part or kind, a value the legend has not, an `at` that is no number or RFC 3339 date-time, a ghost, a part inside a collapsed box. */
  readonly dropped: number;
  /** Events older, by `at`, than the state of their part and kind. */
  readonly stale: number;
  /**
   * The boxes drawn now whose live state has no free place for a strip (D445): their state shows
   * only on the class `sa-scene__live--unplaced` and the tone class of their live group and its
   * `<title>`.
   */
  readonly unplaced: number;
  /** Called by a layer that draws the store: `mark`, one drawn box, has (true) or has not a strip it cannot place. */
  setUnplaced(mark: object, unplaced: boolean): void;
}

/** A box that takes live state: one drawn for a part, not a ghost, a collapsed region or a group. */
export function livePart(b: SceneBox): boolean {
  return !b.ghost && !b.collapsed && !b.members;
}

/** An instant to order by: whole milliseconds since 1970, then nanoseconds within the millisecond. */
type Instant = [ms: number, ns: number];

/** RFC 3339 `date-time` (section 5.6): `T` and `Z` in either case, seconds and a zone required. */
const DATE_TIME = /^(\d{4})-(\d{2})-(\d{2})[Tt](\d{2}):(\d{2}):(\d{2})(?:\.(\d+))?(?:([Zz])|([+-])(\d{2}):(\d{2}))$/;

function days(year: number, month: number): number {
  if (month === 2) return year % 4 === 0 && (year % 100 !== 0 || year % 400 === 0) ? 29 : 28;
  return [4, 6, 9, 11].includes(month) ? 30 : 31;
}

/**
 * The instant of `at` (D446), or undefined for anything else: a number that is not finite, or a
 * string that is no RFC 3339 date-time, checked by the pattern and the ranges of each field, not
 * by `Date.parse`. A fraction orders by its first nine digits; second 60 (a leap second) is read
 * as the first second of the next minute.
 */
export function liveInstant(at: unknown): Instant | undefined {
  if (typeof at === 'number') {
    if (!Number.isFinite(at)) return undefined;
    const ms = Math.floor(at);
    return [ms, Math.round((at - ms) * 1e6)];
  }
  if (typeof at !== 'string') return undefined;
  const m = DATE_TIME.exec(at);
  if (!m) return undefined;
  const [y, mo, d, h, mi, s] = m.slice(1, 7).map(Number);
  const [oh, om] = m[8] ? [0, 0] : [Number(m[10]), Number(m[11])];
  if (mo < 1 || mo > 12 || d < 1 || d > days(y, mo) || h > 23 || mi > 59 || s > 60 || oh > 23 || om > 59) return undefined;
  const t = new Date(0);
  t.setUTCFullYear(y, mo - 1, d);
  t.setUTCHours(h, mi, 0, 0);
  const sign = m[9] === '-' ? -1 : 1;
  const digits = (m[7] ?? '').slice(0, 9).padEnd(9, '0');
  return [t.getTime() - sign * (oh * 60 + om) * 60000 + s * 1000 + Number(digits.slice(0, 3)), Number(digits.slice(3))];
}

function before(a: Instant, b: Instant): boolean {
  return a[0] < b[0] || (a[0] === b[0] && a[1] < b[1]);
}

export function createLiveStore({legend, scenes}: {legend: LiveLegend; scenes: Scene | readonly Scene[]}): LiveStore {
  const list: readonly Scene[] = Array.isArray(scenes) ? scenes : [scenes as Scene];
  const parts = new Set<string>();
  for (const s of list) for (const b of s.boxes) if (livePart(b)) parts.add(b.id);
  const statuses = new Map((legend.status?.values ?? []).map((v) => [v.value, v]));
  const counters = legend.counters ?? [];
  const state = new Map<string, LivePart>();
  const latest = new Map<string, Instant>();
  const unplaced = new Set<object>();
  const listeners = new Map<string, Set<() => void>>();
  let dropped = 0;
  let stale = 0;

  function apply(e: LiveEvent): boolean {
    const at = liveInstant(e.at);
    const isStatus = legend.status !== undefined && e.kind === legend.status.kind;
    const counter = isStatus ? undefined : counters.find((c) => c.kind === e.kind);
    const word = isStatus && typeof e.value === 'string' ? statuses.get(e.value) : undefined;
    const number = counter && typeof e.value === 'number' && Number.isFinite(e.value) ? e.value : undefined;
    if (!parts.has(e.part_id) || at === undefined || (isStatus ? !word : number === undefined)) {
      dropped += 1;
      return false;
    }
    // The newest `at` of each part and kind, kept apart from the state: an event that repeats the
    // value moves it on without a change to draw (D441).
    const key = `${e.part_id}\u0000${e.kind}`;
    const newest = latest.get(key);
    if (newest !== undefined && before(at, newest)) {
      stale += 1;
      return false;
    }
    latest.set(key, at);
    const old = state.get(e.part_id) ?? {counters: []};
    let next: LivePart;
    if (word) {
      if (old.status?.value === word.value) return false;
      next = {...old, status: {value: word.value, tone: word.tone, word: word.word, at: e.at}};
    } else {
      const c = counter!;
      if (old.counters.find((k) => k.kind === c.kind)?.value === number) return false;
      const cap = c.cap ?? 99;
      const item = {kind: c.kind, word: c.word, value: number!, shown: number! > cap ? `${cap}+` : String(number), at: e.at};
      next = {...old, counters: counters.flatMap((k) => (k.kind === c.kind ? [item] : old.counters.filter((o) => o.kind === k.kind)))};
    }
    state.set(e.part_id, next);
    for (const fn of [...(listeners.get(e.part_id) ?? [])]) fn();
    return true;
  }

  return {
    legend,
    scenes: list,
    apply,
    subscribe(partId, fn) {
      let set = listeners.get(partId);
      if (!set) listeners.set(partId, (set = new Set()));
      set.add(fn);
      return () => {
        set.delete(fn);
        if (set.size === 0) listeners.delete(partId);
      };
    },
    get: (partId) => state.get(partId),
    get dropped() {
      return dropped;
    },
    get stale() {
      return stale;
    },
    get unplaced() {
      return unplaced.size;
    },
    setUnplaced(mark, on) {
      if (on) unplaced.add(mark);
      else unplaced.delete(mark);
    },
  };
}

/** The geometry of the strip: on a border of the box, within its insets (D443, D445). */
const PAD = 10;
const STRIP_H = 14;
const GAP = 3;
const FONT = 10;
const DOT = 14;

/** The geometry `GraphView` draws with: a box's text, its icon, a band's title, the arrow marker. */
const LABEL_H = 18;
const LINE_H = 15;
const ICON = 16;
/** Above and below a baseline, in parts of the font size: the ascenders and the descenders. */
const ASCENT = 0.8;
const DESCENT = 0.25;
/**
 * The marker is 7 stroke widths wide for a viewBox of 10 (10 px in user units on a direct scene); its
 * tip lies 1 unit past the end, its base 9 before, 5 to each side.
 */
const MARKER = 0.7;

export type LiveItem =
  | {type: 'status'; at: Rect; word: string; text?: string}
  | {type: 'counter'; at: Rect; kind: string; title: string; text: string};

function text(s: string, x: number, baseline: number, size: number, bold: boolean): Rect {
  return {x, y: baseline - size * ASCENT, w: width(s, size, bold), h: size * (ASCENT + DESCENT)};
}

function bounds(points: [number, number][]): Rect {
  const xs = points.map((p) => p[0]);
  const ys = points.map((p) => p[1]);
  const x = Math.min(...xs);
  const y = Math.min(...ys);
  return {x, y, w: Math.max(...xs) - x, h: Math.max(...ys) - y};
}

/** The unit direction in which an edge's path leaves `from` towards `to`; a `rows` edge between two x runs vertical at both ends. */
function direction(from: [number, number], to: [number, number], curved: boolean): [number, number] {
  let dx = to[0] - from[0];
  let dy = to[1] - from[1];
  if (curved && Math.abs(dx) >= 0.05) [dx, dy] = [0, Math.sign(dy)];
  const n = Math.hypot(dx, dy) || 1;
  return [dx / n, dy / n];
}

/**
 * The stroke an edge is drawn with: a direct edge (it has a `weight`, D365) by its weight, at least
 * 2.4 px with a finding (D367); any other by the CSS.
 */
function edgeStroke(e: SceneEdge): number {
  const marked = e.findings.length > 0;
  const css = marked ? MARKED_STROKE : EDGE_STROKE;
  return e.weight !== undefined ? (directStroke(e.weight, marked) ?? css) : css;
}

/** The height of both control points of a direct arc (D361, D368): its `bend`, for an edge of two points; else none. */
function arc(e: SceneEdge): number | undefined {
  return e.weight !== undefined && e.points.length === 2 ? e.bend : undefined;
}

/** Whether an edge's steps between two x are drawn as curves: every edge of a `rows` scene, every direct edge. */
function curvedEdge(scene: Scene, e: SceneEdge): boolean {
  return e.weight !== undefined || scene.view.layout === 'rows';
}

/**
 * The rectangle around the arrowhead at the end of an edge, and around the first stretch of its line
 * at the start. The arrowhead of a direct scene is 10 px in user units, of any other 7 stroke widths
 * (`GraphView`'s marker); an arc leaves and meets its boxes vertically, towards its `bend`.
 */
function edgeEnds(scene: Scene): Rect[] {
  const direct = scene.edges.some((e) => e.weight !== undefined);
  return scene.edges.flatMap((e) => {
    const n = e.points.length;
    if (n < 2) return [];
    const curved = curvedEdge(scene, e);
    const stroke = edgeStroke(e);
    const s = direct ? 1 : MARKER * stroke;
    const bend = arc(e);
    const p = e.points[n - 1];
    const q = e.points[0];
    const [ux, uy] = bend !== undefined && Math.sign(p[1] - bend) !== 0 ? [0, Math.sign(p[1] - bend)] : direction(e.points[n - 2], p, curved);
    const head = bounds([
      [p[0] + ux * s, p[1] + uy * s],
      [p[0] - ux * 9 * s - uy * 5 * s, p[1] - uy * 9 * s + ux * 5 * s],
      [p[0] - ux * 9 * s + uy * 5 * s, p[1] - uy * 9 * s - ux * 5 * s],
    ]);
    const [vx, vy] = bend !== undefined && Math.sign(bend - q[1]) !== 0 ? [0, Math.sign(bend - q[1])] : direction(q, e.points[1], curved);
    const half = stroke / 2 + 0.5;
    const tail = bounds([
      [q[0] - vy * half, q[1] + vx * half],
      [q[0] + vy * half, q[1] - vx * half],
      [q[0] + vx * STRIP_H - vy * half, q[1] + vy * STRIP_H + vx * half],
      [q[0] + vx * STRIP_H + vy * half, q[1] + vy * STRIP_H - vx * half],
    ]);
    return [head, tail];
  });
}

/**
 * The line of every edge as `GraphView` draws it (a step between two x of a `rows` or direct edge as
 * its curve, a direct arc through its `bend`), in rectangles of at most 4 px along it, as wide as its
 * stroke (a direct edge's by its weight).
 */
function edgeLines(scene: Scene): Rect[] {
  const out: Rect[] = [];
  for (const e of scene.edges) {
    const curved = curvedEdge(scene, e);
    const half = edgeStroke(e) / 2;
    const bend = arc(e);
    for (let k = 0; k + 1 < e.points.length; k++) {
      const [a, p] = [e.points[k], e.points[k + 1]];
      const bent = bend !== undefined || (curved && Math.abs(a[0] - p[0]) >= 0.05);
      // The height of both control points: the arc's bend, else halfway between the ends.
      const my = bend ?? (a[1] + p[1]) / 2;
      const at = (t: number): [number, number] => {
        if (!bent) return [a[0] + (p[0] - a[0]) * t, a[1] + (p[1] - a[1]) * t];
        const u = 1 - t;
        return [a[0] + (p[0] - a[0]) * (3 * u * t * t + t * t * t), u * u * u * a[1] + 3 * u * t * my + t * t * t * p[1]];
      };
      const n = Math.max(1, Math.ceil((Math.abs(p[0] - a[0]) + Math.abs(my - a[1]) + Math.abs(p[1] - my)) / 4));
      let from = at(0);
      for (let i = 1; i <= n; i++) {
        const to = at(i / n);
        const r = bounds([from, to]);
        out.push({x: r.x - half, y: r.y - half, w: r.w + 2 * half, h: r.h + 2 * half});
        from = to;
      }
    }
  }
  return out;
}

/** The text and icon of a box, where `GraphView` draws them. */
function boxText(b: SceneBox): Rect[] {
  if (b.parent !== undefined && b.lines.length === 0) return [text(b.label, b.x + 8, b.y + 16, 11, false)];
  const out: Rect[] = [];
  let lx = b.x + PAD;
  if (b.icon) {
    out.push({x: b.x + PAD, y: b.y + PAD, w: ICON, h: ICON});
    lx += ICON + 6;
  }
  out.push(text(b.label, lx, b.y + PAD + 13, 13, true));
  b.lines.forEach((line, k) => out.push(text(line, b.x + PAD, b.y + PAD + LABEL_H + 11 + k * LINE_H, 11, false)));
  return out;
}

/**
 * The rectangles of the scene a strip keeps clear of (D445): every finding mark, badge and edge
 * label pill; the arrowhead at the end of every edge, the start of its line and the rest of its
 * line, so a strip keeps clear of an edge that passes over its border too, a direct edge's curve
 * and arc at the width its weight draws included; the text of
 * every box, so the title of a section, a container or a region; and the title of every band.
 */
export function liveAvoid(scene: Scene): Rect[] {
  return [
    ...scene.marks.map((m) => ({x: m.x - m.w / 2, y: m.y - 8, w: m.w, h: 16})),
    ...(scene.badges ?? []).map((b) => b.at),
    ...scene.edges.map((e) => e.label_at),
    ...edgeEnds(scene),
    ...edgeLines(scene),
    ...scene.boxes.flatMap(boxText),
    ...scene.rows.map((r) => text(r.title, 12, r.y + 16, 11, true)),
  ];
}

/** To a tenth of a pixel, upwards: the grid `LiveMarks` draws on, so the rectangle drawn is the one checked. */
function grid(n: number): number {
  return Math.ceil(Math.round(n * 1000) / 100) / 10;
}

function clear(r: Rect, avoid: readonly Rect[]): boolean {
  return !avoid.some((a) => r.x < a.x + a.w + GAP && a.x < r.x + r.w + GAP && r.y < a.y + a.h && a.y < r.y + r.h);
}

/**
 * The items of a box's strip (D443, D445): the status (a dot and its word, else a dot alone), then
 * the counters in the legend's order. The strip with the most of them that has a free place is
 * drawn at the first free place: the top border from the box's left inset, then further right
 * along it, then the bottom border the same way. A place is free when the strip lies within the
 * box's insets and keeps clear of `avoid`. With no free place for any strip none is drawn: the
 * state stays on the box's live group, its tone class and its `<title>`.
 */
export function liveStrip(box: SceneBox, part: LivePart | undefined, avoid: readonly Rect[]): LiveItem[] {
  if (!part) return [];
  const inset = Math.min(PAD, box.w / 4);
  const left = grid(box.x + inset);
  const right = box.x + box.w - inset;
  const lines = [grid(box.y - STRIP_H / 2), grid(box.y + box.h - STRIP_H / 2)].map((y) => ({
    y,
    near: avoid.filter((a) => y < a.y + a.h && a.y < y + STRIP_H && a.x < right + GAP && left < a.x + a.w + GAP),
  }));
  const place = (w: number): {x: number; y: number} | undefined => {
    for (const {y, near} of lines) {
      const xs = [left, ...near.map((a) => grid(a.x + a.w + GAP))].filter((x) => x >= left).sort((a, b) => a - b);
      for (const x of xs) if (x + w <= right && clear({x, y, w, h: STRIP_H}, near)) return {x, y};
    }
    return undefined;
  };
  type Piece = {w: number; item: (at: Rect) => LiveItem};
  const statuses: (Piece | undefined)[] = [];
  if (part.status) {
    const word = part.status.word;
    statuses.push({w: DOT + Math.ceil(width(word, FONT, false)) + 4, item: (at) => ({type: 'status', at, word, text: word})});
    statuses.push({w: DOT, item: (at) => ({type: 'status', at, word})});
  } else statuses.push(undefined);
  const counters: Piece[] = part.counters.map((c) => {
    const label = `${c.word} ${c.shown}`;
    return {w: Math.ceil(width(label, FONT, false)) + 10, item: (at) => ({type: 'counter', at, kind: c.kind, title: `${c.word}: ${c.value}`, text: label})};
  });
  for (const status of statuses) {
    for (let k = counters.length; k >= 0; k--) {
      const pieces = [...(status ? [status] : []), ...counters.slice(0, k)];
      if (pieces.length === 0) continue;
      const at = place(pieces.reduce((sum, p) => sum + p.w, 0) + GAP * (pieces.length - 1));
      if (!at) continue;
      let x = at.x;
      return pieces.map((p) => {
        const item = p.item({x, y: at.y, w: p.w, h: STRIP_H});
        x += p.w + GAP;
        return item;
      });
    }
  }
  return [];
}

/** The text of a box's live group's `<title>`: the whole state, also what its strip has no room for. */
export function liveTitle(part: LivePart): string {
  return [part.status?.word, ...part.counters.map((c) => `${c.word} ${c.shown}`)].filter((s) => s !== undefined).join('; ');
}
