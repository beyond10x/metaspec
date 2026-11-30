import {memo, useCallback, useEffect, useMemo, useState, useSyncExternalStore, type ReactNode} from 'react';
import {liveAvoid, livePart, liveStrip, liveTitle, type LiveStore} from './live.js';
import type {Rect, Scene, SceneBox} from './types.js';

function px(n: number): number {
  return Math.round(n * 10) / 10;
}

/**
 * The live marks of a scene's boxes (D443, D445): one group per box that takes live state, each
 * subscribed to its part alone, so an event re-renders the marks of its part and nothing else. A
 * box whose strip has no free place draws none: its group carries `sa-scene__live--unplaced`, its
 * tone class and its `<title>`, and the store counts it in `unplaced` while it is drawn so.
 * Drawn by `GraphView` over the drawing when it is given a store; any other host can draw it
 * inside an `<svg>` of the same scene.
 */
export function LiveMarks({scene, store}: {scene: Scene; store: LiveStore}): ReactNode {
  const avoid = useMemo(() => liveAvoid(scene), [scene]);
  return (
    <g className="sa-scene__live-layer">
      {scene.boxes.map((b, i) => (livePart(b) ? <LiveBox key={`${b.id}-${i}`} box={b} store={store} avoid={avoid} /> : null))}
    </g>
  );
}

const LiveBox = memo(function LiveBox({box, store, avoid}: {box: SceneBox; store: LiveStore; avoid: readonly Rect[]}): ReactNode {
  const subscribe = useCallback((fn: () => void) => store.subscribe(box.id, fn), [store, box.id]);
  const read = useCallback(() => store.get(box.id), [store, box.id]);
  const part = useSyncExternalStore(subscribe, read, read);
  const items = liveStrip(box, part, avoid);
  const unplaced = part !== undefined && items.length === 0;
  const [mark] = useState(() => ({}));
  useEffect(() => {
    store.setUnplaced(mark, unplaced);
  }, [store, mark, unplaced]);
  useEffect(() => () => store.setUnplaced(mark, false), [store, mark]);
  if (!part) return <g className="sa-scene__live" data-part={box.id} />;
  const classes = ['sa-scene__live'];
  if (part.status) classes.push(`sa-live--${part.status.tone}`);
  if (unplaced) classes.push('sa-scene__live--unplaced');
  return (
    <g className={classes.join(' ')} data-part={box.id}>
      <title>{liveTitle(part)}</title>
      {items.map((item) =>
        item.type === 'status' ? (
          <g key="status" className="sa-scene__live-status">
            <title>{item.word}</title>
            <rect className="sa-scene__live-pill" x={px(item.at.x)} y={px(item.at.y)} width={item.at.w} height={item.at.h} rx={7} />
            <circle className="sa-scene__live-dot" cx={px(item.at.x + 7)} cy={px(item.at.y + item.at.h / 2)} r={3.5} />
            {item.text && (
              <text className="sa-scene__live-text" x={px(item.at.x + 13)} y={px(item.at.y + 10.5)}>
                {item.text}
              </text>
            )}
          </g>
        ) : (
          <g key={item.kind} className="sa-scene__live-counter" data-kind={item.kind}>
            <title>{item.title}</title>
            <rect className="sa-scene__live-pill" x={px(item.at.x)} y={px(item.at.y)} width={item.at.w} height={item.at.h} rx={7} />
            <text className="sa-scene__live-text" x={px(item.at.x + 5)} y={px(item.at.y + 10.5)}>
              {item.text}
            </text>
          </g>
        ),
      )}
    </g>
  );
});
