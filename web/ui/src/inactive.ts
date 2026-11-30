import type {Scene, SceneBox} from './types.js';

/** What `inactiveParts` reads of a drawing: a scene, or the nested document of a part (`SceneNested`, D600). */
export type Drawn = Pick<Scene, 'boxes' | 'edges' | 'badges'>;

/** The boxes, edges and badges of a drawing dimmed, by their index in its lists. */
export interface Inactive {
  boxes: Set<number>;
  edges: Set<number>;
  badges: Set<number>;
}

/**
 * Whether a box is drawn dimmed for the inactive part ids `off` (D531, D532): a ghost never; a
 * group box when every part it stands for is inactive; any other box, a collapsed region too, by its
 * own id.
 */
function dim(b: SceneBox, off: ReadonlySet<string>): boolean {
  if (b.ghost) return false;
  const members = b.members ?? b.collapsed?.members;
  if (members && members.length > 0) return members.every((id) => off.has(id));
  return off.has(b.id);
}

/**
 * What a drawing draws dimmed when the host names the parts `inactive` (D530 to D534): the boxes of
 * those parts, and each edge and hub badge with such a box at its `from` or `to`. The ids a
 * rolled-up edge or badge stands for (`links`) are not read. An id no box draws is ignored. Reads
 * the scene and the ids only; writes neither. A nested drawing is read on its own, with the same
 * flat list of ids (D600): its edges follow its own boxes (D603).
 */
export function inactiveParts(scene: Drawn, inactive: readonly string[] | undefined): Inactive {
  const out: Inactive = {boxes: new Set(), edges: new Set(), badges: new Set()};
  if (!inactive || inactive.length === 0) return out;
  const off = new Set(inactive);
  const ends = new Set<string>();
  scene.boxes.forEach((b, i) => {
    if (!dim(b, off)) return;
    out.boxes.add(i);
    ends.add(b.id);
  });
  if (ends.size === 0) return out;
  scene.edges.forEach((e, i) => {
    if (ends.has(e.from) || ends.has(e.to)) out.edges.add(i);
  });
  (scene.badges ?? []).forEach((h, i) => {
    if (ends.has(h.from) || ends.has(h.to)) out.badges.add(i);
  });
  return out;
}
