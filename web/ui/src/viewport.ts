import {useLayoutEffect, useRef, useState, type RefObject} from 'react';

/**
 * The viewport of a drawing (story:graph-viewport, D520 to D529): one transform of the world group
 * of the svg, `translate(x y) scale(s)`, that the reader changes with the wheel, a drag, a pinch,
 * the keys and the buttons, and that is written to the DOM without a render of React.
 */

/** The size of the smallest text of a scene that must stay readable: lines, edge labels, band titles. */
export const LABEL_PX = 11;
/** The default of `minLabelPx`: 11 px text draws at 12 px or more (D520). */
export const MIN_LABEL_PX = 12;
/** The largest scale (D527). */
export const MAX_SCALE = 4;
/** The factor of one step of a button or key, and of one wheel tick of 100 (D527). */
export const ZOOM_STEP = 1.25;
/** How much of the scene, in px on screen, always stays in the frame (D522). */
export const KEEP_PX = 64;
/** The room kept around a stop panned into view. */
const REVEAL_PX = 16;
/** How far a pointer moves before a press is a drag and no click. */
const DRAG_PX = 4;
/** How far an arrow key pans the frame itself, when it is focused. */
const PAN_PX = 40;

/** A view: a scene point (u, v) is drawn at (x + u * s, y + v * s) of the frame. */
export interface View {
  s: number;
  x: number;
  y: number;
}

export interface Size {
  w: number;
  h: number;
}

/** The scales the reader may choose, and the one the drawing opens at. */
export interface Limits {
  min: number;
  max: number;
  open: number;
}

/** The scale at which 11 px text draws at `minLabelPx`; 0 when the floor is off. */
export function floorScale(minLabelPx: number): number {
  return minLabelPx > 0 ? minLabelPx / LABEL_PX : 0;
}

/** The scale a drawing opens at: fitted to the frame's width, never above 1 and never below the floor (D520). */
export function openScale(frameW: number, sceneW: number, minLabelPx: number): number {
  const fit = sceneW > 0 ? frameW / sceneW : 1;
  return Math.max(floorScale(minLabelPx), Math.min(fit, 1));
}

/** The limits of the scale: from the floor (or, with the floor off, the open scale) to 4. */
export function limits(frame: Size, scene: Size, minLabelPx: number): Limits {
  const open = openScale(frame.w, scene.w, minLabelPx);
  const min = minLabelPx > 0 ? floorScale(minLabelPx) : open;
  return {min, max: Math.max(MAX_SCALE, min), open};
}

const clamp = (v: number, lo: number, hi: number) => Math.min(Math.max(v, lo), hi);

/**
 * `v` moved the least so that at least 64 px of the scene (or all of it, when smaller; or the whole
 * frame, when the frame is smaller) stays in the frame. The bounds never cross, so every part of
 * the scene can be shown in a frame of any size (D553).
 */
export function clampPan(v: View, frame: Size, scene: Size): View {
  const axis = (at: number, drawn: number, room: number) => {
    const keep = Math.min(KEEP_PX, drawn, Math.max(room, 0));
    return clamp(at, keep - drawn, room - keep);
  };
  return {s: v.s, x: axis(v.x, scene.w * v.s, frame.w), y: axis(v.y, scene.h * v.s, frame.h)};
}

/** `v` scaled by `factor` within `lim` about the frame point (cx, cy), which keeps its scene point. */
export function zoomAt(v: View, factor: number, cx: number, cy: number, frame: Size, scene: Size, lim: Limits): View {
  const s = clamp(v.s * factor, lim.min, lim.max);
  const k = s / v.s;
  return clampPan({s, x: cx - (cx - v.x) * k, y: cy - (cy - v.y) * k}, frame, scene);
}

/** `v` moved by (dx, dy) px. */
export function panBy(v: View, dx: number, dy: number, frame: Size, scene: Size): View {
  return clampPan({s: v.s, x: v.x + dx, y: v.y + dy}, frame, scene);
}

/** `v` moved the least so that the scene rectangle `r` lies in the frame with 16 px around it. */
export function reveal(v: View, r: {x: number; y: number; w: number; h: number}, frame: Size, scene: Size): View {
  const axis = (at: number, lo: number, size: number, room: number) => {
    const a = lo * v.s + at;
    const b = (lo + size) * v.s + at;
    if (b - a > room - 2 * REVEAL_PX || a < REVEAL_PX) return at + (REVEAL_PX - a);
    if (b > room - REVEAL_PX) return at - (b - (room - REVEAL_PX));
    return at;
  };
  return clampPan({s: v.s, x: axis(v.x, r.x, r.w, frame.w), y: axis(v.y, r.y, r.h, frame.h)}, frame, scene);
}

const num = (n: number, digits: number) => String(Number(n.toFixed(digits)));

/** The `transform` of the world group for `v`. */
export function transformOf(v: View): string {
  return `translate(${num(v.x, 2)} ${num(v.y, 2)}) scale(${num(v.s, 4)})`;
}

/**
 * The state of one drawing's viewport and the DOM it writes: the world group's transform, the
 * frame's open height (`--sa-graph-open-height`) and the `aria-disabled` of the zoom buttons. Its
 * handlers change only those, so a zoom or a pan renders nothing (D522).
 */
export class Viewport {
  #frame: HTMLElement | null = null;
  #world: SVGGElement | null = null;
  readonly #buttons: {in: HTMLButtonElement | null; out: HTMLButtonElement | null} = {in: null, out: null};
  #scene: Size = {w: 0, h: 0};
  #minLabelPx = MIN_LABEL_PX;
  #size: Size = {w: 0, h: 0};
  #lim: Limits = {min: 1, max: MAX_SCALE, open: 1};
  #view: View = {s: 1, x: 0, y: 0};
  /** Whether the reader moved the view; a resize then keeps it, else it opens again. */
  #moved = false;
  #written = '';
  readonly #pointers = new Map<number, {x: number; y: number}>();
  #drag: {id: number; x: number; y: number; view: View; moving: boolean} | null = null;
  #pinch: {d: number; mx: number; my: number; view: View} | null = null;
  /** A click that ends a drag is swallowed; one with `detail` 0 (a key, assistive technology) never is (D548). */
  #swallow = false;
  /** A pointer press, kept until its click or the next press: a focus it causes does not pan (D549). */
  #press = false;
  /** Forgets the swallow and the press of a drag or a pinch after its pointerup when no click follows (D548). */
  #forget: ReturnType<typeof setTimeout> | undefined;

  get view(): View {
    return this.#view;
  }

  get limits(): Limits {
    return this.#lim;
  }

  /**
   * Whether a pointer pressed the frame and its click has not come yet: a focus it causes does not
   * pan, also one that follows the pointerup, as the compatibility mousedown of a touch tap does (D549).
   */
  get pressed(): boolean {
    return this.#press || this.#pointers.size > 0;
  }

  /** Takes the frame and the world group of a drawing of `scene`; a new scene or floor opens again. */
  attach(frame: HTMLElement, world: SVGGElement, scene: Size, minLabelPx: number): void {
    if (scene.w !== this.#scene.w || scene.h !== this.#scene.h || minLabelPx !== this.#minLabelPx) this.#moved = false;
    this.#frame = frame;
    this.#world = world;
    this.#scene = scene;
    this.#minLabelPx = minLabelPx;
    this.#written = '';
  }

  /** Takes or drops the zoom-in or zoom-out button. */
  bind(which: 'in' | 'out', button: HTMLButtonElement | null): void {
    this.#buttons[which] = button;
    this.#paintButtons();
  }

  /** Reads the frame's size and opens (or, after the reader moved it, keeps and clamps) the view. */
  measure(): void {
    const frame = this.#frame;
    if (!frame || frame.clientWidth <= 0) return;
    const w = frame.clientWidth;
    const open = openScale(w, this.#scene.w, this.#minLabelPx);
    const height = `${Math.ceil(this.#scene.h * open)}px`;
    if (frame.style.getPropertyValue('--sa-graph-open-height') !== height) frame.style.setProperty('--sa-graph-open-height', height);
    this.#size = {w, h: frame.clientHeight > 0 ? frame.clientHeight : Math.ceil(this.#scene.h * open)};
    this.#lim = limits(this.#size, this.#scene, this.#minLabelPx);
    this.#view = this.#moved ? clampPan({...this.#view, s: clamp(this.#view.s, this.#lim.min, this.#lim.max)}, this.#size, this.#scene) : {s: this.#lim.open, x: 0, y: 0};
    this.#paint();
  }

  /** Zooms by `factor` about the frame point (cx, cy), the centre by default. */
  zoom(factor: number, cx = this.#size.w / 2, cy = this.#size.h / 2): void {
    this.#set(zoomAt(this.#view, factor, cx, cy, this.#size, this.#scene, this.#lim));
  }

  /** Returns to the open scale, not panned. */
  reset(): void {
    this.#moved = false;
    this.#view = {s: this.#lim.open, x: 0, y: 0};
    this.#paint();
  }

  pan(dx: number, dy: number): void {
    this.#set(panBy(this.#view, dx, dy, this.#size, this.#scene));
  }

  /** Pans the scene rectangle `r` into view. */
  show(r: {x: number; y: number; w: number; h: number}): void {
    this.#set(reveal(this.#view, r, this.#size, this.#scene));
  }

  /** The handlers on the frame that React does not give: a wheel that may prevent its default, and the pointers. */
  listen(): () => void {
    const frame = this.#frame;
    if (!frame) return () => undefined;
    const point = (e: {clientX: number; clientY: number}) => {
      const r = frame.getBoundingClientRect();
      return {x: e.clientX - r.left, y: e.clientY - r.top};
    };
    const wheel = (e: WheelEvent) => {
      const unit = e.deltaMode === 1 ? 33 : e.deltaMode === 2 ? 400 : 1;
      if (e.ctrlKey || e.metaKey) {
        // ctrl or meta and the wheel, and a trackpad's pinch, zoom about the pointer (D521).
        e.preventDefault();
        const p = point(e);
        this.zoom(ZOOM_STEP ** ((-e.deltaY * unit) / 100), p.x, p.y);
      } else if (e.shiftKey) {
        e.preventDefault();
        this.pan(-(e.deltaX || e.deltaY) * unit, 0);
      }
      // A plain wheel is the page's: it scrolls the page.
    };
    const forget = () => {
      clearTimeout(this.#forget);
      this.#forget = undefined;
    };
    const down = (e: PointerEvent) => {
      if (e.pointerType === 'mouse' && e.button !== 0) return;
      forget();
      this.#swallow = false;
      this.#press = true;
      this.#pointers.set(e.pointerId, point(e));
      if (this.#pointers.size === 1) {
        const p = point(e);
        this.#drag = {id: e.pointerId, x: p.x, y: p.y, view: this.#view, moving: false};
      } else if (this.#pointers.size === 2) {
        const [a, b] = [...this.#pointers.values()];
        this.#drag = null;
        this.#pinch = {d: Math.hypot(a.x - b.x, a.y - b.y) || 1, mx: (a.x + b.x) / 2, my: (a.y + b.y) / 2, view: this.#view};
        this.#swallow = true;
        for (const id of this.#pointers.keys()) capture(id);
      }
    };
    const capture = (id: number) => {
      try {
        frame.setPointerCapture(id);
      } catch {
        // A pointer that is no longer active cannot be captured.
      }
    };
    const move = (e: PointerEvent) => {
      if (!this.#pointers.has(e.pointerId)) return;
      const p = point(e);
      this.#pointers.set(e.pointerId, p);
      const pinch = this.#pinch;
      if (pinch && this.#pointers.size >= 2) {
        const [a, b] = [...this.#pointers.values()];
        const d = Math.hypot(a.x - b.x, a.y - b.y);
        const at = zoomAt(pinch.view, d / pinch.d, pinch.mx, pinch.my, this.#size, this.#scene, this.#lim);
        this.#set(panBy(at, (a.x + b.x) / 2 - pinch.mx, (a.y + b.y) / 2 - pinch.my, this.#size, this.#scene));
        return;
      }
      const drag = this.#drag;
      if (!drag || drag.id !== e.pointerId) return;
      const dx = p.x - drag.x;
      const dy = p.y - drag.y;
      if (!drag.moving) {
        if (Math.hypot(dx, dy) < DRAG_PX) return;
        drag.moving = true;
        this.#swallow = true;
        capture(e.pointerId);
      }
      this.#set(panBy(drag.view, dx, dy, this.#size, this.#scene));
    };
    const up = (e: PointerEvent) => {
      if (!this.#pointers.delete(e.pointerId)) return;
      if (this.#pointers.size < 2) this.#pinch = null;
      if (this.#drag?.id === e.pointerId || this.#pointers.size === 0) this.#drag = null;
      if (this.#pointers.size > 0) return;
      // A drag or a pinch focuses nothing, and no click may follow it (a touch pan sends none): its
      // swallow and its press end with the task of its pointerup, unless its click came first (D548).
      // A cancelled pointer sends no click either.
      if (this.#swallow || e.type === 'pointercancel') {
        forget();
        this.#forget = setTimeout(() => {
          this.#forget = undefined;
          this.#swallow = false;
          this.#press = false;
        }, 0);
      }
    };
    const click = (e: MouseEvent) => {
      const swallow = this.#swallow;
      this.#swallow = false;
      this.#press = false;
      forget();
      // A click that ends a drag or a pinch selects and opens nothing; a click of a key or of
      // assistive technology (`detail` 0) is never one (D548).
      if (!swallow || e.detail === 0) return;
      e.preventDefault();
      e.stopPropagation();
    };
    const drag = (e: Event) => e.preventDefault();
    frame.addEventListener('wheel', wheel, {passive: false});
    frame.addEventListener('pointerdown', down);
    frame.addEventListener('pointermove', move);
    frame.addEventListener('pointerup', up);
    frame.addEventListener('pointercancel', up);
    frame.addEventListener('click', click, true);
    frame.addEventListener('dragstart', drag);
    return () => {
      frame.removeEventListener('wheel', wheel);
      frame.removeEventListener('pointerdown', down);
      frame.removeEventListener('pointermove', move);
      frame.removeEventListener('pointerup', up);
      frame.removeEventListener('pointercancel', up);
      frame.removeEventListener('click', click, true);
      frame.removeEventListener('dragstart', drag);
      this.#pointers.clear();
      this.#drag = null;
      this.#pinch = null;
      forget();
      this.#swallow = false;
      this.#press = false;
    };
  }

  /** The keys of the frame: `+` or `=`, `-` or `_`, `0`; and, on the frame itself, the arrows pan. True when taken. */
  key(e: {key: string; ctrlKey: boolean; metaKey: boolean; altKey: boolean; target: EventTarget | null}): boolean {
    if (e.ctrlKey || e.metaKey || e.altKey) return false;
    switch (e.key) {
      case '+':
      case '=':
        this.zoom(ZOOM_STEP);
        return true;
      case '-':
      case '_':
        this.zoom(1 / ZOOM_STEP);
        return true;
      case '0':
        this.reset();
        return true;
    }
    if (e.target !== this.#frame) return false;
    const pan: Record<string, [number, number]> = {ArrowLeft: [PAN_PX, 0], ArrowRight: [-PAN_PX, 0], ArrowUp: [0, PAN_PX], ArrowDown: [0, -PAN_PX]};
    const d = pan[e.key];
    if (!d) return false;
    this.pan(d[0], d[1]);
    return true;
  }

  #set(v: View): void {
    this.#moved = true;
    this.#view = v;
    this.#paint();
  }

  #paint(): void {
    const t = transformOf(this.#view);
    if (this.#world && t !== this.#written) {
      this.#world.setAttribute('transform', t);
      this.#written = t;
    }
    this.#paintButtons();
  }

  /**
   * Zoom in and zoom out at the end of the scale are `aria-disabled="true"`, not `disabled`: a
   * native disabled button drops the keyboard focus that pressed it (D550).
   */
  #paintButtons(): void {
    const at = (b: HTMLButtonElement | null, off: boolean) => {
      if (!b || (b.getAttribute('aria-disabled') === 'true') === off) return;
      if (off) b.setAttribute('aria-disabled', 'true');
      else b.removeAttribute('aria-disabled');
    };
    at(this.#buttons.in, this.#view.s >= this.#lim.max - 1e-9);
    at(this.#buttons.out, this.#view.s <= this.#lim.min + 1e-9);
  }
}

/**
 * The viewport of a drawing: `mounted` once its first effect ran (never in a server render),
 * `active` once its frame has a width. Until then the drawing is drawn as before: at its own size,
 * with no world transform and no toolbar (D528).
 */
export function useViewport(
  frame: RefObject<HTMLElement | null>,
  world: RefObject<SVGGElement | null>,
  scene: Size,
  minLabelPx: number,
): {mounted: boolean; active: boolean; viewport: Viewport} {
  const [mounted, setMounted] = useState(false);
  const [active, setActive] = useState(false);
  const ref = useRef<Viewport | null>(null);
  ref.current ??= new Viewport();
  const viewport = ref.current;
  useLayoutEffect(() => {
    setMounted(true);
    const el = frame.current;
    if (!el) return undefined;
    if (el.clientWidth > 0) {
      setActive(true);
      return undefined;
    }
    // A frame with no width yet (a hidden tab) becomes a viewport once it has one.
    if (typeof ResizeObserver === 'undefined') return undefined;
    const observer = new ResizeObserver(() => {
      if (el.clientWidth <= 0) return;
      setActive(true);
      observer.disconnect();
    });
    observer.observe(el);
    return () => observer.disconnect();
  }, [frame]);
  useLayoutEffect(() => {
    const el = frame.current;
    const g = world.current;
    if (!active || !el || !g) return undefined;
    viewport.attach(el, g, scene, minLabelPx);
    viewport.measure();
    const off = viewport.listen();
    if (typeof ResizeObserver === 'undefined') return off;
    const observer = new ResizeObserver(() => viewport.measure());
    observer.observe(el);
    return () => {
      observer.disconnect();
      off();
    };
    // The scene's size and the floor, not the object that carries them.
  }, [active, frame, world, viewport, scene.w, scene.h, minLabelPx]);
  return {mounted, active, viewport};
}
