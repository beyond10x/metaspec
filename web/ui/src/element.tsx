/**
 * `<metaspec-graph>`: the web component that draws a view of a document in any page, with no
 * framework of the page's own (plain HTML, Vue, React). It takes the data the docs site's
 * `GraphView` and `GraphSwitch` take, as properties or as attributes of JSON text: `scene` (a
 * `metaspec-scene/1`, or a `GraphSwitchData` of a view with hubs and its `/edges` view),
 * `presentation` (optional), `selected` and `inactive` (part ids drawn dimmed with their links,
 * nested drawings included). It draws in an open shadow root with its own styles
 * and palette, so the page's styles neither reach the drawing nor are reached by it. A part or
 * link the reader picks is the event `metaspec-select` (bubbling, composed) with the selection as
 * its `detail`; input it cannot draw is the event `metaspec-error` with `{reason}`, and nothing is
 * drawn. `await el.updateComplete` settles once what was set is drawn; the same input draws the
 * same bytes, whatever was mounted before (D510 to D512). `follow` (a boolean attribute) dims all
 * but the neighbourhood of the selected parts, and `min-label-px` sets the floor of the zoom
 * (story:graph-viewport). The attribute `theme` (`light`, the default, or `dark`) picks the
 * palette's set; the page and live variables set on the element override it.
 *
 *   import '@beyond10x/metaspec-ui/element';
 *   const el = document.createElement('metaspec-graph');
 *   el.scene = page.data['scene-1'];
 *   el.addEventListener('metaspec-select', (e) => console.log(e.detail));
 *
 * It also exports `pairSelection` (D486), so two elements on a page with no bundler pair their
 * selections from this one file.
 */
import {Component, useLayoutEffect, type DetailedHTMLProps, type HTMLAttributes, type ReactNode} from 'react';
import {createRoot, type Root} from 'react-dom/client';
import {GraphSwitch} from './GraphSwitch.js';
import {GraphView} from './GraphView.js';
import {ICONS} from './icons.js';
import palette from './palette.css?raw';
import styles from './styles.css?raw';
import type {GraphSwitchData, Presentation, Scene, Selection, SelectionRef, SelectProps} from './types.js';

export type {Selection, SelectionRef} from './types.js';
/** Paired views (D486): a page that loads only `dist/element.js` pairs two elements with this. */
export {pairSelection, type Pairs, type Side} from './pair.js';

/** What `selected` takes: one ref, several (a unit that stands for several parts), or none. */
export type Selected = SelectionRef | readonly SelectionRef[] | null | undefined;

/** The `detail` of `metaspec-error`: why the element draws nothing (or, for `selected`, no selection). */
export interface ElementError {
  reason: string;
}

/** The tag of the element. */
export const TAG = 'metaspec-graph';

/**
 * The first rule of the shadow root (D477): the text properties an ancestor of the element passes
 * on by inheritance, reset on `:host`, so a right-to-left or styled page does not move or restyle
 * the labels that metaspec laid out.
 */
export const HOST_RESET = `:host {
  direction: ltr;
  writing-mode: horizontal-tb;
  letter-spacing: normal;
  word-spacing: normal;
  text-transform: none;
  font-style: normal;
  font-variant: normal;
  font-weight: normal;
  font-stretch: normal;
  font-kerning: auto;
  font-feature-settings: normal;
  font-variation-settings: normal;
  font-size-adjust: none;
  line-height: normal;
  text-align: start;
  text-indent: 0;
  text-shadow: none;
  white-space: normal;
  word-break: normal;
  -webkit-text-stroke-width: 0;
}`;

/**
 * The style sheet of the shadow root: the components' styles and the palette, `:root` as `:host`
 * and the docs site's dark theme `html[data-theme='dark']` as `:host([theme='dark'])` (D500, D501).
 */
export function shadowCss(components: string, colours: string): string {
  return `${components}\n${colours}`.replace(/:root\b/g, ':host').replace(/html\[data-theme='dark'\]/g, ":host([theme='dark'])");
}

/**
 * The rules of a set theme (D504, D505, D556): a backdrop of the theme's page colour, and the
 * theme's scrollbars: `color-scheme: light` for any set value, then `dark` for `dark`, so a light
 * element on a dark page does not inherit the page's scheme.
 * The host is inline unless the page says otherwise, and an inline box paints no background behind
 * the block it holds, so the backdrop is painted on the mount box too.
 */
export const THEME_HOST =
  ":host([theme]),:host([theme]) > div{background:var(--sa-bg)}\n:host([theme]){color-scheme:light}\n:host([theme='dark']){color-scheme:dark}";

/** The themes the attribute `theme` names; anything else, or none, is light (D501). */
export type Theme = 'light' | 'dark';

/** Sends a selection from the element: `metaspec-select`, bubbling out of the shadow root. */
export function dispatchSelect(host: EventTarget, detail: Selection): void {
  host.dispatchEvent(new CustomEvent<Selection>('metaspec-select', {detail, bubbles: true, composed: true}));
}

/** Sends `metaspec-error` from the element, bubbling out of the shadow root. */
export function dispatchError(host: EventTarget, reason: string): void {
  host.dispatchEvent(new CustomEvent<ElementError>('metaspec-error', {detail: {reason}, bubbles: true, composed: true}));
}

/** The selection props the element mounts the views with: select mode, so a box or edge is no link. */
export type ElementSelectProps = Required<SelectProps> & {interaction: 'select'};

/** The selection props for the element `host`; `selected` always an array. */
export function selectProps(host: EventTarget, selected: Selected): ElementSelectProps {
  const refs: readonly SelectionRef[] = selected == null ? [] : Array.isArray(selected) ? selected : [selected as SelectionRef];
  return {interaction: 'select', onSelect: (s) => dispatchSelect(host, s), selected: refs};
}

/** What a reader of input gives: the value it takes, or why it takes none. */
export type Read<T> = {ok: true; value: T} | {ok: false; reason: string};

type Check = (v: unknown) => string | undefined;

const isObject = (v: unknown): v is Record<string, unknown> => typeof v === 'object' && v !== null && !Array.isArray(v);
const isNumber = (v: unknown) => typeof v === 'number' && Number.isFinite(v);

/** Each named field of `v` passes its check; the first that does not is the reason. */
function fields(v: Record<string, unknown>, checks: Record<string, Check>): string | undefined {
  for (const [k, check] of Object.entries(checks)) {
    const why = check(v[k]);
    if (why) return `${k} ${why}`;
  }
  return undefined;
}

const string: Check = (v) => (typeof v === 'string' ? undefined : 'is not a string');
const number: Check = (v) => (isNumber(v) ? undefined : 'is not a finite number');
const object: Check = (v) => (isObject(v) ? undefined : 'is not an object');
const objects: Check = (v) => (Array.isArray(v) && v.every(isObject) ? undefined : 'is not a list of objects');
const optional =
  (check: Check): Check =>
  (v) =>
    v === undefined ? undefined : check(v);
const strings: Check = (v) => (isObject(v) && Object.values(v).every((s) => typeof s === 'string') ? undefined : 'is not a table of strings');

/** Why `v` is not a `metaspec-scene/1` the views can draw, or undefined. */
function sceneWhy(v: unknown): string | undefined {
  if (!isObject(v)) return 'is not an object';
  if (v.format !== 'metaspec-scene/1') return `has format ${JSON.stringify(v.format)}, not "metaspec-scene/1"`;
  if (!isObject(v.view)) return 'view is not an object';
  const view = fields(v.view, {id: string, title: string, layout: string});
  if (view) return `view.${view}`;
  const why = fields(v, {document: string, width: number, height: number, rows: objects, boxes: objects, edges: objects, badges: optional(objects), marks: objects, legend: objects, matrix: optional(object)});
  if (why) return why;
  if (isObject(v.matrix)) {
    const m = fields(v.matrix, {targets: objects, callers: objects, cells: objects});
    if (m) return `matrix.${m}`;
  }
  return undefined;
}

/** The text of a JSON value, parsed; a string that is not JSON is the reason. */
function parsed(name: string, input: unknown): Read<unknown> {
  if (typeof input !== 'string') return {ok: true, value: input};
  try {
    return {ok: true, value: JSON.parse(input)};
  } catch (e) {
    return {ok: false, reason: `${name} is not JSON: ${(e as Error).message}`};
  }
}

/**
 * Reads what `scene` was given (D478): a `metaspec-scene/1`, a `GraphSwitchData` of two of them,
 * the JSON text of either, or none (`undefined`, `null`). Anything else is the reason it is not.
 */
export function readScene(input: unknown): Read<Scene | GraphSwitchData | undefined> {
  if (input == null) return {ok: true, value: undefined};
  const text = parsed('scene', input);
  if (!text.ok) return text;
  const v = text.value;
  if (isObject(v) && 'views' in v) {
    if (!Array.isArray(v.views) || v.views.length !== 2) return {ok: false, reason: 'scene views is not a list of two scenes'};
    for (const [i, s] of v.views.entries()) {
      const why = sceneWhy(s);
      if (why) return {ok: false, reason: `scene views[${i}] ${why}`};
    }
    return {ok: true, value: v as unknown as GraphSwitchData};
  }
  const why = sceneWhy(v);
  return why ? {ok: false, reason: `scene ${why}`} : {ok: true, value: v as unknown as Scene};
}

/** Reads what `presentation` was given: a presentation table, its JSON text, or none. */
export function readPresentation(input: unknown): Read<Presentation | undefined> {
  if (input == null) return {ok: true, value: undefined};
  const text = parsed('presentation', input);
  if (!text.ok) return text;
  const v = text.value;
  if (!isObject(v)) return {ok: false, reason: 'presentation is not an object'};
  const why = fields(v, {blocks: object, groups: objects, icons: strings, vocabulary: strings});
  return why ? {ok: false, reason: `presentation ${why}`} : {ok: true, value: v as unknown as Presentation};
}

/** Reads what `selected` was given: one ref `{kind, id}`, a list of them, their JSON text, or none. */
export function readSelected(input: unknown): Read<Selected> {
  if (input == null) return {ok: true, value: input as null | undefined};
  const text = parsed('selected', input);
  if (!text.ok) return text;
  const v = text.value;
  const ref = (r: unknown) => isObject(r) && (r.kind === 'part' || r.kind === 'link') && typeof r.id === 'string';
  if (Array.isArray(v) ? v.every(ref) : ref(v)) return {ok: true, value: v as Selected};
  return {ok: false, reason: "selected is not a ref {kind: 'part' | 'link', id} or a list of them"};
}

/**
 * Reads what `inactive` was given (D604): a list of part ids, its JSON text, or none (`undefined`,
 * `null`). Anything else is the reason it is not.
 */
export function readInactive(input: unknown): Read<readonly string[] | undefined> {
  if (input == null) return {ok: true, value: undefined};
  const text = parsed('inactive', input);
  if (!text.ok) return text;
  const v = text.value;
  if (Array.isArray(v) && v.every((id) => typeof id === 'string')) return {ok: true, value: v as readonly string[]};
  return {ok: false, reason: 'inactive is not a list of part ids'};
}

/** The presentation the element draws with: the given one, with metaspec's icons where it names none. */
function withIcons(p: Presentation | undefined): Presentation {
  if (!p) return {blocks: {}, groups: [], icons: {...ICONS}, vocabulary: {}};
  return {...p, icons: {...ICONS, ...p.icons}};
}

function isSwitch(data: Scene | GraphSwitchData): data is GraphSwitchData {
  return Array.isArray((data as GraphSwitchData).views);
}

interface GuardProps {
  /** The inputs drawn; a new one (by identity) is drawn again after a failure. */
  inputs: readonly unknown[];
  onError: (error: unknown) => void;
  children: ReactNode;
}

/**
 * Draws its children, or nothing once they threw while drawing the same inputs: a scene of the
 * right shape that still fails to draw is `metaspec-error`, not an error of the page (D478).
 */
class Guard extends Component<GuardProps, {failed: boolean; inputs: readonly unknown[]}> {
  state = {failed: false, inputs: this.props.inputs};

  static getDerivedStateFromProps(props: GuardProps, state: {failed: boolean; inputs: readonly unknown[]}) {
    const same = props.inputs.length === state.inputs.length && props.inputs.every((v, i) => v === state.inputs[i]);
    return same ? null : {failed: false, inputs: props.inputs};
  }

  static getDerivedStateFromError() {
    return {failed: true};
  }

  componentDidCatch(error: unknown): void {
    this.props.onError(error);
  }

  render(): ReactNode {
    return this.state.failed ? null : this.props.children;
  }
}

/** Draws nothing; calls `onCommit` once the render it is part of is in the DOM. */
function Settled({onCommit}: {onCommit: () => void}): null {
  useLayoutEffect(onCommit);
  return null;
}

// A page without DOM (a server render) may import the module; it defines nothing there.
const Base: typeof HTMLElement = typeof HTMLElement === 'undefined' ? (class {} as unknown as typeof HTMLElement) : HTMLElement;

const INPUTS = ['scene', 'presentation', 'selected', 'inactive'] as const;
type Input = (typeof INPUTS)[number];

/** The viewport's attributes and the properties they set (story:graph-viewport, D525, D520). */
const VIEWPORT = {follow: 'follow', 'min-label-px': 'minLabelPx'} as const;

/**
 * Reads `min-label-px`: a number of 0 or more, or none (no attribute: the default, 12). Text is
 * trimmed first; an empty or blank one is no number, not 0 (D552).
 */
export function readMinLabelPx(input: unknown): Read<number | undefined> {
  if (input == null) return {ok: true, value: undefined};
  const text = typeof input === 'string' ? input.trim() : undefined;
  const n = typeof input === 'number' ? input : text ? Number(text) : NaN;
  return Number.isFinite(n) && n >= 0 ? {ok: true, value: n} : {ok: false, reason: `min-label-px is not a number of 0 or more: ${JSON.stringify(input)}`};
}

export class MetaspecGraph extends Base {
  static readonly observedAttributes: readonly string[] = [...INPUTS, ...Object.keys(VIEWPORT)];

  #scene: Scene | GraphSwitchData | undefined;
  #presentation: Presentation | undefined;
  #selected: Selected;
  #inactive: readonly string[] | undefined;
  #follow = false;
  #minLabelPx: number | undefined;
  /** The inputs whose last value was not taken; while `scene` or `presentation` is one, nothing is drawn. */
  readonly #refused = new Set<Input>();
  #root: Root | null = null;
  /** The render not yet in the DOM, by its number; `updateComplete` waits on its promise. */
  #pending: {render: number; promise: Promise<void>; resolve: () => void} | null = null;
  #renders = 0;
  readonly #mount: HTMLDivElement;

  constructor() {
    super();
    const shadow = this.attachShadow({mode: 'open'});
    const style = document.createElement('style');
    style.textContent = `${HOST_RESET}\n${shadowCss(styles, palette)}\n${THEME_HOST}`;
    this.#mount = document.createElement('div');
    shadow.append(style, this.#mount);
  }

  /**
   * Settles once the element's last render is in the DOM, and one microtask after it (D512): after
   * `await el.updateComplete` the shadow root holds what the inputs set so far draw, the frame's
   * scroll region included, which is measured in a layout effect of that render (D518). With no
   * render pending (nothing set, or not attached) it settles at once.
   */
  get updateComplete(): Promise<void> {
    return (this.#pending?.promise ?? Promise.resolve()).then(() => undefined);
  }

  get scene(): Scene | GraphSwitchData | undefined {
    return this.#scene;
  }

  set scene(value: Scene | GraphSwitchData | string | null | undefined) {
    this.#scene = this.#take('scene', readScene(value));
    this.#render();
  }

  get presentation(): Presentation | undefined {
    return this.#presentation;
  }

  set presentation(value: Presentation | string | null | undefined) {
    this.#presentation = this.#take('presentation', readPresentation(value));
    this.#render();
  }

  get selected(): Selected {
    return this.#selected;
  }

  set selected(value: Selected | string) {
    this.#selected = this.#take('selected', readSelected(value));
    this.#render();
  }

  /**
   * The parts drawn dimmed with their links, nested drawings included (D530, D600); the attribute
   * `inactive` is its JSON text. A value that is no list of ids is `metaspec-error` and dims nothing;
   * it blocks no other input (D604).
   */
  get inactive(): readonly string[] | undefined {
    return this.#inactive;
  }

  set inactive(value: readonly string[] | string | null | undefined) {
    const read = readInactive(value);
    if (!read.ok) dispatchError(this, read.reason);
    this.#inactive = read.ok ? read.value : undefined;
    this.#render();
  }

  /** Dims every part, edge and badge outside the neighbourhood of the selected parts; the attribute `follow` (D525). */
  get follow(): boolean {
    return this.#follow;
  }

  set follow(value: boolean | string | null | undefined) {
    this.#follow = value === true || (typeof value === 'string' && value !== 'false');
    this.#render();
  }

  /** The least size on screen of 11 px text, the floor of the zoom (default 12, 0 for none); the attribute `min-label-px` (D520). */
  get minLabelPx(): number | undefined {
    return this.#minLabelPx;
  }

  set minLabelPx(value: number | string | null | undefined) {
    const read = readMinLabelPx(value);
    if (!read.ok) dispatchError(this, read.reason);
    this.#minLabelPx = read.ok ? read.value : undefined;
    this.#render();
  }

  /** `dark` while the attribute `theme` is `dark`, else `light`. Set, it writes the attribute; it draws nothing again (D502). */
  get theme(): Theme {
    return this.getAttribute('theme') === 'dark' ? 'dark' : 'light';
  }

  set theme(value: Theme | string | null | undefined) {
    if (value == null) this.removeAttribute('theme');
    else this.setAttribute('theme', String(value));
  }

  /**
   * An attribute is read only when its text changes (D607). While a property the page set before
   * the upgrade still hides the setter, the attribute is not read: `connectedCallback` takes the
   * property, which wins over the markup (D608).
   */
  attributeChangedCallback(name: string, old: string | null, value: string | null): void {
    if (old === value) return;
    if (Object.prototype.hasOwnProperty.call(this, VIEWPORT[name as keyof typeof VIEWPORT] ?? name)) return;
    if (name === 'follow') {
      this.follow = value !== null;
      return;
    }
    if (name === 'min-label-px') {
      this.minLabelPx = value;
      return;
    }
    if (!(INPUTS as readonly string[]).includes(name)) return;
    (this as Record<Input, unknown>)[name as Input] = value;
  }

  connectedCallback(): void {
    // A property a page set before the element was defined is an own property that hides the setter.
    // The upgrade's attribute callbacks skipped its input, so it wins over the markup (D608).
    for (const key of [...INPUTS, ...Object.values(VIEWPORT), 'theme']) {
      if (Object.prototype.hasOwnProperty.call(this, key)) {
        const value = (this as Record<string, unknown>)[key];
        delete (this as Record<string, unknown>)[key];
        (this as Record<string, unknown>)[key] = value;
      }
    }
    this.#render();
  }

  disconnectedCallback(): void {
    // A move (removed and attached in one task) keeps its root; a removal unmounts it after the task.
    queueMicrotask(() => {
      if (this.isConnected || !this.#root) return;
      this.#root.unmount();
      this.#root = null;
      // A render the unmount dropped is never committed; nothing is drawn, so it is settled.
      this.#settle(this.#renders);
    });
  }

  /** The number of a new render; `updateComplete` waits for it from now on. */
  #begin(): number {
    this.#renders += 1;
    if (this.#pending) {
      this.#pending.render = this.#renders;
    } else {
      let resolve!: () => void;
      const promise = new Promise<void>((r) => {
        resolve = r;
      });
      this.#pending = {render: this.#renders, promise, resolve};
    }
    return this.#renders;
  }

  /** Render `n` is in the DOM: settles `updateComplete` when it is the last one begun. */
  #settle(n: number): void {
    const pending = this.#pending;
    if (!pending || pending.render !== n) return;
    this.#pending = null;
    pending.resolve();
  }

  /** The value `read` took, noting `name` as refused (and sending `metaspec-error`) when it took none. */
  #take<T>(name: Input, read: Read<T>): T | undefined {
    if (read.ok) {
      this.#refused.delete(name);
      return read.value;
    }
    this.#refused.add(name);
    dispatchError(this, read.reason);
    return undefined;
  }

  #render(): void {
    if (!this.isConnected) return;
    const data = this.#scene;
    if (data === undefined || this.#refused.has('scene') || this.#refused.has('presentation')) {
      if (!this.#root) return;
      const n = this.#begin();
      this.#root.render(<Settled onCommit={() => this.#settle(n)} />);
      return;
    }
    this.#root ??= createRoot(this.#mount);
    const presentation = withIcons(this.#presentation);
    const select = {...selectProps(this, this.#selected), inactive: this.#inactive, follow: this.#follow, minLabelPx: this.#minLabelPx};
    const onError = (error: unknown) => dispatchError(this, `scene could not be drawn: ${error instanceof Error ? error.message : String(error)}`);
    const n = this.#begin();
    this.#root.render(
      <>
        <Guard inputs={[data, this.#presentation]} onError={onError}>
          {isSwitch(data) ? <GraphSwitch data={data} presentation={presentation} {...select} /> : <GraphView data={data} presentation={presentation} {...select} />}
        </Guard>
        <Settled onCommit={() => this.#settle(n)} />
      </>,
    );
  }
}

if (typeof customElements !== 'undefined' && !customElements.get(TAG)) customElements.define(TAG, MetaspecGraph);

/** The props of `<metaspec-graph>` in a React page: its properties and the host's attributes. */
export interface MetaspecGraphProps extends DetailedHTMLProps<HTMLAttributes<MetaspecGraph>, MetaspecGraph> {
  scene?: Scene | GraphSwitchData | string;
  presentation?: Presentation | string;
  selected?: Selected | string;
  inactive?: readonly string[] | string;
  follow?: boolean;
  minLabelPx?: number;
  theme?: Theme;
}

declare global {
  interface HTMLElementTagNameMap {
    'metaspec-graph': MetaspecGraph;
  }
  interface HTMLElementEventMap {
    'metaspec-select': CustomEvent<Selection>;
    'metaspec-error': CustomEvent<ElementError>;
  }
}

// React 19 reads the intrinsic elements of `React.JSX`, so a React page that imports the element
// typechecks `<metaspec-graph scene={scene} />`.
declare module 'react' {
  namespace JSX {
    interface IntrinsicElements {
      'metaspec-graph': MetaspecGraphProps;
    }
  }
}
