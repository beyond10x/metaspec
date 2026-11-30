import {useCallback, type MouseEvent, type ReactNode} from 'react';
import {ZOOM_STEP, type Viewport} from './viewport.js';

/** A press on a button the viewport marked `aria-disabled="true"` does nothing (D550). */
const unlessOff = (act: () => void) => (e: MouseEvent<HTMLButtonElement>) => {
  if (e.currentTarget.getAttribute('aria-disabled') === 'true') return;
  act();
};

/**
 * The toolbar of a drawing's viewport (D524): zoom in, zoom out and fit, three native buttons that
 * do what `+`, `-` and `0` do; on the docs site a fourth, Follow, a toggle (D525). The viewport
 * sets `aria-disabled="true"` on zoom in and zoom out at the ends of the scale, without a render,
 * and a press there does nothing; the button keeps the keyboard focus (D550).
 */
export function ViewportTools({viewport, title, follow}: {viewport: Viewport; title: string; follow?: {on: boolean; toggle: () => void}}): ReactNode {
  const zin = useCallback((b: HTMLButtonElement | null) => viewport.bind('in', b), [viewport]);
  const zout = useCallback((b: HTMLButtonElement | null) => viewport.bind('out', b), [viewport]);
  return (
    <div className="sa-graph__tools" role="group" aria-label={`View of ${title}`}>
      <button type="button" className="sa-graph__tool" ref={zin} aria-label="Zoom in" title="Zoom in (+)" onClick={unlessOff(() => viewport.zoom(ZOOM_STEP))}>
        +
      </button>
      <button type="button" className="sa-graph__tool" ref={zout} aria-label="Zoom out" title="Zoom out (-)" onClick={unlessOff(() => viewport.zoom(1 / ZOOM_STEP))}>
        −
      </button>
      <button type="button" className="sa-graph__tool" aria-label="Fit" title="Fit to the width (0)" onClick={() => viewport.reset()}>
        Fit
      </button>
      {follow && (
        <button type="button" className="sa-graph__tool sa-graph__tool--follow" aria-label="Follow" aria-pressed={follow.on} title="Follow one part: pick it to dim the rest" onClick={follow.toggle}>
          Follow
        </button>
      )}
    </div>
  );
}
