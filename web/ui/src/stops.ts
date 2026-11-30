import type {Rect, Scene} from './types.js';

/**
 * The stops of a drawing (story:graph-viewport, D523): each element the keyboard reaches, by a
 * key of its kind and index (`b` box, `e` edge, `h` badge, `m` finding mark, `n` expand button)
 * and the rectangle it covers in the scene, in reading order: top to bottom, then left to right.
 */
export interface Stop extends Rect {
  key: string;
}

/** Above this many stops a drawing is one stop of the Tab key and the arrows move inside it (D523). */
export const ROVING_ABOVE = 12;

/**
 * The stops of `scene`. In select mode every part box (not a ghost, not a section container
 * `side:`), every edge (at its pill) and every badge; in navigate mode every box that is a link
 * (a focus page, a collapsed region or a group) and every finding mark. In both modes the expand
 * button of each part that nests a document.
 */
export function stopsOf(scene: Scene, select: boolean): Stop[] {
  const out: Stop[] = [];
  scene.boxes.forEach((b, i) => {
    const stop = select ? !b.ghost && !b.id.startsWith('side:') : Boolean(b.collapsed || b.focus);
    if (stop) out.push({key: `b${i}`, x: b.x, y: b.y, w: b.w, h: b.h});
  });
  if (select) {
    scene.edges.forEach((e, i) => out.push({key: `e${i}`, ...e.label_at}));
    (scene.badges ?? []).forEach((h, i) => out.push({key: `h${i}`, ...h.at}));
  } else {
    scene.marks.forEach((m, k) => out.push({key: `m${k}`, x: m.x - m.w / 2, y: m.y - 8, w: m.w, h: 16}));
  }
  scene.boxes
    .filter((b) => b.nested !== undefined)
    .forEach((b, i) => out.push({key: `n${i}`, x: b.nested!.x + 1, y: b.nested!.y + 1, w: 14, h: 14}));
  return out.sort((a, b) => a.y - b.y || a.x - b.x);
}

export type Direction = 'left' | 'right' | 'up' | 'down' | 'first' | 'last';

/** The direction of a key, or undefined for a key the stops do not take. */
export function direction(key: string): Direction | undefined {
  return ({ArrowLeft: 'left', ArrowRight: 'right', ArrowUp: 'up', ArrowDown: 'down', Home: 'first', End: 'last'} as const)[key as 'Home'];
}

/**
 * The stop an arrow key moves to from `from`: the nearest whose centre lies in that direction,
 * scored by the distance along it plus twice the distance across; none past the last (no wrap).
 * Home and End go to the first and the last stop in reading order.
 */
export function step(stops: readonly Stop[], from: string, dir: Direction): string | undefined {
  if (stops.length === 0) return undefined;
  if (dir === 'first') return stops[0].key;
  if (dir === 'last') return stops[stops.length - 1].key;
  const a = stops.find((s) => s.key === from);
  if (!a) return undefined;
  const cx = a.x + a.w / 2;
  const cy = a.y + a.h / 2;
  let best: string | undefined;
  let score = Infinity;
  for (const s of stops) {
    if (s.key === from) continue;
    const dx = s.x + s.w / 2 - cx;
    const dy = s.y + s.h / 2 - cy;
    const [along, across] = dir === 'right' ? [dx, dy] : dir === 'left' ? [-dx, dy] : dir === 'down' ? [dy, dx] : [-dy, dx];
    if (along <= 0.5) continue;
    const d = along + 2 * Math.abs(across);
    if (d < score) {
      score = d;
      best = s.key;
    }
  }
  return best;
}
