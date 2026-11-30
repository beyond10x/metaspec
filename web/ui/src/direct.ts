/**
 * The stroke of a direct edge (`route: direct`, D363, D367): what `GraphView` draws, a nested drawing
 * draws and the live strips keep clear of (D445).
 */

/** The stroke width of a direct edge of `weight` links: 1.4 px for one, 0.8 px more per doubling, at most 6. */
export function strokeWidth(weight: number): number {
  return Math.round(Math.min(1.4 + 0.8 * Math.log2(Math.max(weight, 1)), 6) * 100) / 100;
}

/** The stroke of an edge with a finding, by the CSS (`.sa-scene__edge--marked > path`). */
export const MARKED_STROKE = 2.4;

/** The stroke of an edge without a finding, by the CSS (`.sa-scene__edge > path`). */
export const EDGE_STROKE = 1.4;

/** The inline stroke width of a direct edge, when it is wider than its CSS: a marked edge is at least 2.4 px. */
export function directStroke(weight: number, marked: boolean): number | undefined {
  const w = strokeWidth(weight);
  if (marked) return w > MARKED_STROKE ? w : undefined;
  return weight > 1 ? w : undefined;
}
