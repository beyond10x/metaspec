/**
 * Paired views (story:graph-paired-layers, D480 to D488): two views of one system side by side,
 * their parts paired by id. What one view selected becomes what the other view marks.
 *
 * The host builds the pairs from its own data (metaspec reads no translation file of a pack), keeps
 * one state for both views, and on a selection in view `a` sets `selected` of `a` to the selection
 * and `selected` of `b` to `pairSelection(pairs, 'a', selection)`; from `b` the other way round.
 * Setting `selected` emits no event, so the two views cannot call each other in a loop.
 */
import type {Selection, SelectionRef} from './types.js';

/** A `Selection` as `pairSelection` reads it: its `links` and `members` may be read only (frozen). */
type Picked = Omit<Selection, 'links' | 'members'> & {links?: readonly string[]; members?: readonly string[]};

/** The two views of a pairing. */
export type Side = 'a' | 'b';

/** The pairs of part ids: `[id in view a, id in view b]`. Many to many: an id may be in many pairs. */
export type Pairs = readonly (readonly [string, string])[];

/**
 * The refs to hand to the other view's `selected` for what view `side` selected.
 *
 * - A part id that is in a pair on `side` pairs with each id across, in the order of `pairs`; a part
 *   id in no pair on `side` pairs with itself.
 * - A link pairs with the same link id only; the part pairs never make a link.
 * - A group box pairs its own id and each of its `members`; a rolled-up edge its own id and each of
 *   its `links`.
 * - The result holds each ref once, in the order the selections and the pairs give. A ref that names
 *   no box of the other view marks nothing there.
 * - No selection (`null`, as the element's `selected` holds after a deselect) pairs with no refs
 *   (D488).
 * - A side other than `'a'` or `'b'` throws a `TypeError` that names it (D487): a plain-JS host
 *   could pass the name of its element, and reading that as `'b'` would pair the wrong way.
 *
 * Reads its inputs only and returns new objects.
 */
export function pairSelection(pairs: Pairs, side: Side, selection: Selection | Picked | readonly (Selection | Picked)[] | null): SelectionRef[] {
  if (side !== 'a' && side !== 'b') throw new TypeError(`pairSelection: side is '${String(side)}', not 'a' or 'b'`);
  if (selection == null) return [];
  const from = side === 'a' ? 0 : 1;
  const across = new Map<string, string[]>();
  for (const pair of pairs) {
    const got = across.get(pair[from]);
    if (got) got.push(pair[1 - from]);
    else across.set(pair[from], [pair[1 - from]]);
  }
  const out: SelectionRef[] = [];
  const seen = new Set<string>();
  const add = (kind: SelectionRef['kind'], id: string) => {
    const key = `${kind}\n${id}`;
    if (seen.has(key)) return;
    seen.add(key);
    out.push({kind, id});
  };
  const list: readonly Picked[] = isList(selection) ? selection : [selection];
  for (const s of list) {
    if (s.kind === 'link') {
      for (const id of [s.id, ...(s.links ?? [])]) add('link', id);
    } else {
      for (const id of [s.id, ...(s.members ?? [])]) for (const to of across.get(id) ?? [id]) add('part', to);
    }
  }
  return out;
}

function isList(selection: Picked | readonly Picked[]): selection is readonly Picked[] {
  return Array.isArray(selection);
}
