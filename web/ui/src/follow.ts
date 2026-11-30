import type {Scene} from './types.js';

/** The indexes of the boxes, edges and badges of a scene that following some parts keeps. */
export interface Kept {
  boxes: Set<number>;
  edges: Set<number>;
  badges: Set<number>;
}

/**
 * The neighbourhood of the parts `ids` in `scene` (D525): the boxes that stand for them (their own,
 * or a group box whose `members` hold one), every edge and badge with one of those boxes at an
 * end, the boxes at the other ends, and the container of every kept box, up to the top. An edge
 * is kept by its end boxes only, not by the links it rolls up.
 */
export function neighbourhood(scene: Scene, ids: readonly string[]): Kept {
  // Only a drawn box stands for a part: an id no box stands for keeps nothing, so a selection of
  // such ids keeps no box, and the drawing dims nothing (D551).
  const want = new Set(ids);
  const followed = new Set<string>();
  for (const b of scene.boxes) {
    const members = [...(b.members ?? []), ...(b.collapsed?.members ?? [])];
    if (want.has(b.id) || members.some((m) => want.has(m))) followed.add(b.id);
  }
  const near = new Set(followed);
  const edges = new Set<number>();
  const badges = new Set<number>();
  scene.edges.forEach((e, i) => {
    if (!followed.has(e.from) && !followed.has(e.to)) return;
    edges.add(i);
    near.add(e.from).add(e.to);
  });
  (scene.badges ?? []).forEach((h, i) => {
    if (!followed.has(h.from) && !followed.has(h.to)) return;
    badges.add(i);
    near.add(h.from).add(h.to);
  });
  for (let grew = true; grew; ) {
    grew = false;
    for (const b of scene.boxes) {
      if (near.has(b.id) && b.parent !== undefined && !near.has(b.parent)) {
        near.add(b.parent);
        grew = true;
      }
    }
  }
  const boxes = new Set<number>();
  scene.boxes.forEach((b, i) => {
    if (near.has(b.id)) boxes.add(i);
  });
  return {boxes, edges, badges};
}
