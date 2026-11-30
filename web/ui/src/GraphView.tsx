import {useMemo, useRef, useState, type FocusEvent, type KeyboardEvent, type ReactNode, type RefObject} from 'react';
import {viewKey, viewPrefix} from './anchor.js';
import {route} from './config.js';
import {directStroke} from './direct.js';
import {neighbourhood} from './follow.js';
import {Icon} from './Icon.js';
import {MatrixTable} from './MatrixTable.js';
import {LiveMarks} from './LiveMarks.js';
import {fit, markNote, markWidth as markW} from './text.js';
import {useScrollRegion} from './scroll.js';
import {link, part, selectable, selectMode} from './select.js';
import {inactiveParts, type Inactive} from './inactive.js';
import {direction, ROVING_ABOVE, step, stopsOf} from './stops.js';
import {MIN_LABEL_PX, useViewport} from './viewport.js';
import {ViewportTools} from './ViewportTools.js';
import type {LiveStore} from './live.js';
import type {Change, InactiveProps, Presentation, Scene, SceneBox, SceneEdge, SceneNested, Selection, SelectProps, ViewportProps} from './types.js';

/** The geometry of a box's text, the same as metaspec's layout measures it. */
const PAD = 10;
const LABEL_H = 18;
const LINE_H = 15;
const ICON = 16;

function px(n: number): number {
  return Math.round(n * 10) / 10;
}

/** The path of a `rows` edge: vertical runs straight, a step between two x as a curve. */
function curve(points: [number, number][]): string {
  let d = '';
  points.forEach((p, i) => {
    if (i === 0) {
      d += `M${px(p[0])} ${px(p[1])}`;
      return;
    }
    const a = points[i - 1];
    if (Math.abs(a[0] - p[0]) < 0.05) {
      d += `L${px(p[0])} ${px(p[1])}`;
    } else {
      const my = (a[1] + p[1]) / 2;
      d += `C${px(a[0])} ${px(my)} ${px(p[0])} ${px(my)} ${px(p[0])} ${px(p[1])}`;
    }
  });
  return d;
}

/** The path of a direct edge: one curve between its two points; an edge inside one row an arc whose control points lie at its `bend`. */
function directCurve(e: SceneEdge): string {
  const [a, b] = e.points;
  if (e.points.length === 2 && e.bend !== undefined) {
    return `M${px(a[0])} ${px(a[1])}C${px(a[0])} ${px(e.bend)} ${px(b[0])} ${px(e.bend)} ${px(b[0])} ${px(b[1])}`;
  }
  return curve(e.points);
}

/**
 * The class modifier of each change of `metaspec diff` (D498): an added part or link is `--new`, since
 * `sa-scene__edge--added` is a link a refs field added.
 */
const CHANGE_CLASS: Record<Change, string> = {added: 'new', removed: 'removed', changed: 'changed', inside: 'inside'};

/** The line a title ends with for each change, so the change reads without colour. */
const CHANGE_WORDS: Record<Change, string> = {
  added: 'added in this variant',
  removed: 'removed in this variant',
  changed: 'changed in this variant',
  inside: 'changed inside',
};

/**
 * The change an element draws (D545): one of the four words, else none. A scene of another writer or
 * release may carry a word outside them; it draws as no change. Every read of `change` goes through here.
 */
function changeOf(change: unknown): Change | undefined {
  return typeof change === 'string' && Object.prototype.hasOwnProperty.call(CHANGE_CLASS, change) ? (change as Change) : undefined;
}

/** The class of an element's change; none without one. */
function changeClass(element: 'box' | 'edge' | 'badge', change: Change | undefined): string[] {
  return change ? [`sa-scene__${element}--${CHANGE_CLASS[change]}`] : [];
}

/** A title with the words of its change after it; the title as it is without one. */
function changeTitle(title: string, change: Change | undefined): string {
  return change ? `${title}\n${CHANGE_WORDS[change]}` : title;
}

/** The boxes, edges and badges that draw a change, those of nested drawings included, shown or not (D546). */
function changedCount(boxes: SceneBox[], edges: SceneEdge[], badges: {change?: Change}[] = []): number {
  const own = [...boxes, ...edges, ...badges].filter((x) => changeOf(x.change)).length;
  return boxes.reduce((n, b) => n + (b.nested ? changedCount(b.nested.boxes, b.nested.edges, b.nested.badges) : 0), own);
}

/** The outline of a box whose part differs between two variants, outside the border mark of a border part; nothing without a change. */
function ChangeOutline({box: b}: {box: SceneBox}): ReactNode {
  if (!changeOf(b.change)) return null;
  return <rect className="sa-scene__change" x={px(b.x - 6)} y={px(b.y - 6)} width={px(b.w + 12)} height={px(b.h + 12)} rx={10} />;
}

function polyline(points: [number, number][]): string {
  return points.map((p, i) => `${i === 0 ? 'M' : 'L'}${px(p[0])} ${px(p[1])}`).join('');
}

/**
 * A view of a document (metaspec-scene/1): a drawing, or for layout matrix a table
 * ({@link MatrixTable}). With `interaction="select"` it opens nothing and tells the host what was
 * selected through `onSelect` (D450 to D459). Given a live store (`live`), a drawing shows the live
 * state of each part over its boxes ({@link LiveMarks}, D443); a table shows none. A drawing dims
 * the parts named in `inactive` and their links (D530 to D539), in its nested drawings too, and the
 * expand button of a dimmed part (D600 to D603); a table ignores it.
 *
 * The drawing's ids start with `idPrefix`, by default {@link viewPrefix} of the view id (D510): one
 * drawing per view id per document scope. A host that draws one view twice in one document (a
 * stored and a current drawing side by side) gives one of them an `idPrefix` of its own (D517).
 */
export function GraphView({
  data,
  presentation,
  live,
  inactive,
  idPrefix,
  follow,
  minLabelPx,
  ...select
}: {data: Scene; presentation?: Presentation; live?: LiveStore; idPrefix?: string} & SelectProps & InactiveProps & ViewportProps): ReactNode {
  return data.matrix ? (
    <MatrixTable data={data} presentation={presentation} {...select} />
  ) : (
    <Drawing data={data} presentation={presentation} live={live} inactive={inactive} idPrefix={idPrefix} follow={follow} minLabelPx={minLabelPx} {...select} />
  );
}

/** The `<title>` text of a dimmed group: its own, then a last line `inactive` (D536). */
function dimTitle(title: string, off: boolean): string {
  return off ? `${title}\ninactive` : title;
}

/**
 * A laid-out view of a document (metaspec-scene/1) drawn as SVG in the page. Drawn at its own size
 * first; once its frame has a width it opens fitted to it, never so small that 11 px text is under
 * `minLabelPx` on screen, and zooms and pans in the frame (story:graph-viewport). Each box and edge names its
 * identifiers on hover; a finding is a numbered mark (filled: gated; outlined: not gated) that
 * links to its row in the list of findings; the legend says what each colour and icon stands for.
 */
function Drawing({
  data,
  presentation,
  live,
  inactive,
  idPrefix,
  follow,
  minLabelPx = MIN_LABEL_PX,
  ...props
}: {data: Scene; presentation?: Presentation; live?: LiveStore; idPrefix?: string} & SelectProps & InactiveProps & ViewportProps): ReactNode {
  const scene = data;
  // Inactive parts (D530 to D542) and follow-dimming (D525) are apart: a group may carry both classes.
  const off = inactiveParts(scene, inactive);
  const frame = useRef<HTMLDivElement>(null);
  const world = useRef<SVGGElement>(null);
  // The viewport (D520 to D522, D528): once the frame has a width, the drawing fits it in a world
  // group whose transform the viewport writes; before that (a server render, jsdom) it is drawn as before.
  const {mounted, active, viewport} = useViewport(frame, world, {w: scene.width, h: scene.height}, minLabelPx);
  // The docs site's Follow toggle: select mode in place, with a selection of its own (D525).
  const host = selectMode(props);
  const [following, setFollowing] = useState(false);
  const [picked, setPicked] = useState<Selection | null>(null);
  const local = host === undefined && following;
  const select = local
    ? selectMode({
        interaction: 'select',
        onSelect: (s) => {
          if (s.kind === 'part') setPicked(s);
        },
        selected: picked ? [picked] : [],
      })
    : host;
  const followed = local
    ? picked
      ? [picked.id, ...(picked.members ?? [])]
      : []
    : host && follow
      ? (props.selected ?? []).filter((r) => r.kind === 'part').map((r) => r.id)
      : [];
  // A selection that no drawn box stands for dims nothing (D551).
  const near = followed.length > 0 ? neighbourhood(scene, followed) : undefined;
  const kept = near && near.boxes.size > 0 ? near : undefined;
  // The stops of the keyboard (D523): above 12 one of them is the tab stop and the arrows move
  // between them. Only once mounted, so a server render and a page without script keep every stop.
  const selecting = select !== undefined;
  const stops = useMemo(() => stopsOf(scene, selecting), [scene, selecting]);
  const roving = mounted && stops.length > ROVING_ABOVE;
  const tagged = mounted && (roving || active);
  const [current, setCurrent] = useState<string | undefined>(undefined);
  const tabStop = roving ? (stops.some((s) => s.key === current) ? current : stops[0].key) : undefined;
  const tab = (key: string) => (roving ? (key === tabStop ? 0 : -1) : 0);
  const stopOf = (key: string) => (tagged ? {'data-stop': key} : {});
  const anchorStop = (key: string) => ({...stopOf(key), ...(roving ? {tabIndex: tab(key)} : {})});
  const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    if (active && viewport.key(e)) {
      e.preventDefault();
      return;
    }
    const dir = direction(e.key);
    if (!dir || !tagged || e.ctrlKey || e.metaKey || e.altKey) return;
    const from = (e.target as Element).closest?.('[data-stop]')?.getAttribute('data-stop');
    if (!from) return;
    e.preventDefault();
    const next = step(stops, from, dir);
    if (next && next !== from) (frame.current?.querySelector(`[data-stop="${next}"]`) as HTMLElement | null)?.focus({preventScroll: true});
  };
  const onFocus = (e: FocusEvent<HTMLDivElement>) => {
    const key = (e.target as Element).getAttribute?.('data-stop');
    if (!key) return;
    if (roving && key !== tabStop) setCurrent(key);
    // A stop reached by the keyboard is panned into view; one a pointer pressed (touch included,
    // whose focus follows its pointerup) is not moved (D549).
    const at = active && !viewport.pressed ? stops.find((s) => s.key === key) : undefined;
    if (at) viewport.show(at);
  };
  const region = useScrollRegion(frame, `${scene.view.title}, drawing`);
  // The ids come from the view id, or the host's `idPrefix`, alone (D510, D517): no counter or
  // mount order reaches the bytes.
  const p = idPrefix ?? viewPrefix(scene.view.id);
  const curved = scene.view.layout === 'rows';
  const badges = scene.badges ?? [];
  const groups = scene.boxes.filter((b) => (b.collapsed?.members?.length ?? 0) > 0).length;
  const collapsed = scene.boxes.filter((b) => b.collapsed).length - groups;
  const grouped =
    groups === 0
      ? ''
      : groups === 1
        ? '; 1 group of parts outside a region, one box that links the view of its parts'
        : `; ${groups} groups of parts outside a region, each one box that links the view of its parts`;
  // A direct scene (its edges have a weight) draws its edges behind the boxes, a pill only on an edge
  // with a finding, and its arrowhead in px.
  const direct = scene.edges.some((e) => e.weight !== undefined);
  // A cards scene draws no edge: it says how many cards and bands it has.
  const drawn =
    scene.view.layout === 'cards'
      ? `${scene.boxes.length} cards in ${scene.rows.length} bands, no edges`
      : direct
        ? `${scene.boxes.length} boxes and ${scene.edges.length} edges, each one curve whose title names what it carries`
        : `${scene.boxes.length} boxes and ${scene.edges.length} edges, each edge labelled by what it carries`;
  // A scene of `metaspec diff`: its desc says how many boxes, edges and badges are marked, those of nested
  // drawings included, each title how.
  const changes = changedCount(scene.boxes, scene.edges, badges);
  const varied = changes > 0 ? `; ${changes} boxes, edges and badges differ from the other variant, each title says how` : '';
  const markWidth = (subject: string, n: number) =>
    scene.marks.find((m) => m.finding === n && m.subject === subject)?.w ?? 22;
  // The drawn path of an edge; its hit path in select mode follows the same path (D455).
  const pathOf = (e: SceneEdge) => (e.weight !== undefined ? directCurve(e) : curved ? curve(e.points) : polyline(e.points));
  const edges = (
    <g>
      {scene.edges.map((e, i) => {
        const classes = ['sa-scene__edge'];
        if (e.added_by) classes.push('sa-scene__edge--added');
        if (e.findings.length > 0) classes.push('sa-scene__edge--marked');
        classes.push(...changeClass('edge', changeOf(e.change)));
        const pick = link(e.id, e.links);
        if (select?.on(pick)) classes.push('sa-scene__edge--selected');
        const dimmed = off.edges.has(i);
        if (dimmed) classes.push('sa-scene__edge--inactive');
        if (kept && !kept.edges.has(i)) classes.push('sa-scene__edge--dim');
        const marks = e.findings.reduce((sum, n) => sum + markWidth(`link:${e.id}`, n) + 3, 0);
        const r = e.label_at;
        // A direct edge draws its line by its weight, at least 2.4 px with a finding, and no pill here: its
        // title names it, and an edge with a finding has its pill over the boxes, with the marks.
        const weight = e.weight;
        const pill = weight === undefined;
        const d = pathOf(e);
        const stroke = weight !== undefined ? directStroke(weight, e.findings.length > 0) : undefined;
        return (
          <g key={`${e.id}-${i}`} className={classes.join(' ')} id={`${p}-e${i}`} data-id={e.id} data-change={changeOf(e.change)} data-inactive={dimmed ? 'true' : undefined} {...(select ? {...selectable(select, pick, tab(`e${i}`)), ...stopOf(`e${i}`)} : {})}>
            <title>{dimTitle(changeTitle(e.title, changeOf(e.change)), dimmed)}</title>
            <path d={d} markerEnd={`url(#${p}-arrow)`} style={stroke !== undefined ? {strokeWidth: stroke} : undefined} />
            {pill && (
              <>
                <rect className="sa-scene__pill" x={r.x} y={r.y} width={r.w} height={r.h} rx={9} />
                <text className="sa-scene__edge-label" x={px(r.x + marks + (r.w - marks) / 2)} y={px(r.y + 13)} textAnchor="middle">
                  {e.label}
                </text>
              </>
            )}
          </g>
        );
      })}
    </g>
  );
  return (
    <figure className="sa-graph" id={`view-${viewKey(scene.view.id)}`}>
      {active && (
        <ViewportTools
          viewport={viewport}
          title={scene.view.title}
          follow={
            host
              ? undefined
              : {
                  on: following,
                  toggle: () => {
                    setFollowing((on) => !on);
                    setPicked(null);
                  },
                }
          }
        />
      )}
      <div
        className={active ? 'sa-graph__frame sa-graph__frame--view' : 'sa-graph__frame'}
        ref={frame}
        // A viewport is no scroll region; with no stop of its own it is the one stop of its keys.
        {...(active ? (stops.length === 0 ? {tabIndex: 0, role: 'region', 'aria-label': `${scene.view.title}, drawing`} : {}) : region)}
        onKeyDown={onKeyDown}
        onFocus={onFocus}>
        <svg
          className="sa-scene"
          {...(active ? {width: '100%', height: '100%'} : {viewBox: `0 0 ${scene.width} ${scene.height}`, width: scene.width, height: scene.height})}
          // A drawing that holds a link or a control is a group; role img would hide it (D593).
          role={select || scene.marks.length > 0 || scene.boxes.some((b) => b.nested || b.focus || b.collapsed) ? 'group' : 'img'}
          aria-labelledby={`${p}-t ${p}-d`}>
          <title id={`${p}-t`}>{`${scene.view.title} of ${scene.document}`}</title>
          <desc id={`${p}-d`}>
            {`${drawn}${badges.length > 0 ? `; ${badges.length} links to a hub, each a badge on its caller's box` : ''}${collapsed > 0 ? `; ${collapsed} collapsed regions, each one box that links the view of its parts` : ''}${grouped}${varied}; ${scene.marks.length} findings marked with their number. The tables below the drawing list the same parts, links and findings as text.`}
          </desc>
          {/* Everything drawn lies in the world group of the viewport once it is active (D522). */}
          <World active={active} world={world}>
          <defs>
            <marker
              id={`${p}-arrow`}
              viewBox="0 0 10 10"
              refX="9"
              refY="5"
              {...(direct ? {markerUnits: 'userSpaceOnUse', markerWidth: '10', markerHeight: '10'} : {markerWidth: '7', markerHeight: '7'})}
              orient="auto-start-reverse">
              <path d="M0 0L10 5L0 10z" className="sa-scene__arrowhead" />
            </marker>
          </defs>
          {scene.rows.length > 0 && (
            <g>
              {scene.rows.map((band) => (
                <g key={`${band.title}-${band.y}`}>
                  <rect className="sa-scene__band" x={4} y={band.y} width={px(scene.width - 8)} height={band.h} rx={6} />
                  <text className="sa-scene__band-title" x={12} y={px(band.y + 16)}>
                    {band.title}
                  </text>
                </g>
              ))}
            </g>
          )}
          {select && (
            // Select mode: one layer of wide transparent paths, one along each edge, beneath the
            // boxes, so a click on a box or on a pill reaches it and a click beside a line reaches
            // the edge (D455, D457). A direct scene draws its edges beneath the boxes too, above
            // this layer.
            <g className="sa-scene__edge-hits" aria-hidden="true">
              {scene.edges.map((e, i) => (
                <path key={`${e.id}-${i}`} className="sa-scene__edge-hit" d={pathOf(e)} onClick={() => select.emit(link(e.id, e.links))} />
              ))}
            </g>
          )}
          {direct && edges}
          <g>
            {scene.boxes.map((b, i) => {
              const child = b.parent !== undefined && b.lines.length === 0;
              const classes = ['sa-scene__box', `sa-c-${b.colour}`];
              if (b.ghost) classes.push('sa-scene__box--ghost');
              if (b.container) classes.push('sa-scene__box--container');
              if (child) classes.push('sa-scene__box--child');
              if (b.findings.length > 0) classes.push('sa-scene__box--marked');
              if (b.hub) classes.push('sa-scene__box--hub');
              if (b.collapsed) classes.push('sa-scene__box--collapsed');
              if (b.collapsed && b.collapsed.findings.length > 0) classes.push('sa-scene__box--inside-marked');
              classes.push(...changeClass('box', changeOf(b.change)));
              // Select mode: a ghost and a section container of the layout sides are inert (D451).
              const pick = select && !b.ghost && !b.id.startsWith('side:') ? part(b.id, b.members ?? b.collapsed?.members) : undefined;
              if (select && pick && select.on(pick)) classes.push('sa-scene__box--selected');
              const dimmed = off.boxes.has(i);
              if (dimmed) classes.push('sa-scene__box--inactive');
              if (kept && !kept.boxes.has(i)) classes.push('sa-scene__box--dim');
              let lx = b.x + PAD;
              const box = (
                <g key={`${b.id}-${i}`} className={classes.join(' ')} id={`${p}-b${i}`} data-id={b.id} data-change={changeOf(b.change)} data-inactive={dimmed ? 'true' : undefined} {...(select && pick ? {...selectable(select, pick, tab(`b${i}`)), ...stopOf(`b${i}`)} : {})}>
                  <title>{dimTitle(changeTitle(b.title, changeOf(b.change)), dimmed)}</title>
                  {b.on_border && (
                    <rect className="sa-scene__border" x={px(b.x - 3)} y={px(b.y - 3)} width={px(b.w + 6)} height={px(b.h + 6)} rx={9} />
                  )}
                  <ChangeOutline box={b} />
                  <rect className="sa-scene__body" x={b.x} y={b.y} width={b.w} height={b.h} rx={6} />
                  {child ? (
                    <text className="sa-scene__label" x={px(b.x + 8)} y={px(b.y + 16)}>
                      {b.label}
                    </text>
                  ) : (
                    <>
                      {b.icon &&
                        (() => {
                          const x = b.x + PAD;
                          const y = b.y + PAD;
                          lx += ICON + 6;
                          return (
                            <svg x={px(x)} y={px(y)} width={ICON} height={ICON} viewBox="0 0 14 14" className="sa-scene__icon">
                              <Icon name={b.icon} presentation={presentation} className="sa-scene__icon-inner" title={b.icon} />
                            </svg>
                          );
                        })()}
                      <text className="sa-scene__label" x={px(lx)} y={px(b.y + PAD + 13)}>
                        {b.label}
                      </text>
                      {b.lines.map((line, k) => (
                        <text key={k} className="sa-scene__line" x={px(b.x + PAD)} y={px(b.y + PAD + LABEL_H + 11 + k * LINE_H)}>
                          {line}
                        </text>
                      ))}
                    </>
                  )}
                </g>
              );
              // A collapsed region's box links the view of the region and its parts, a group's box the view of its parts.
              // In select mode no box links anything (D452).
              return select ? (
                box
              ) : b.collapsed ? (
                <a key={`${b.id}-${i}`} href={`#view-${viewKey(b.collapsed.view)}`} {...anchorStop(`b${i}`)}>
                  {box}
                </a>
              ) : b.focus ? (
                // A part's box opens the part's focus page.
                <a key={`${b.id}-${i}`} href={route(b.focus)} {...anchorStop(`b${i}`)}>
                  {box}
                </a>
              ) : (
                box
              );
            })}
          </g>
          <NestLayer boxes={scene.boxes} prefix={`${p}-`} presentation={presentation} stop={(i) => anchorStop(`n${i}`)} off={off} inactive={inactive} />
          {badges.length > 0 && (
            <g>
              {badges.map((h, i) => {
                const classes = ['sa-scene__badge'];
                if (h.findings.length > 0) classes.push('sa-scene__badge--marked');
                classes.push(...changeClass('badge', changeOf(h.change)));
                const pick = link(h.id, h.links);
                if (select?.on(pick)) classes.push('sa-scene__badge--selected');
                const dimmed = off.badges.has(i);
                if (dimmed) classes.push('sa-scene__badge--inactive');
                if (kept && !kept.badges.has(i)) classes.push('sa-scene__badge--dim');
                const marks = h.findings.reduce((sum, n) => sum + markWidth(`link:${h.id}`, n) + 3, 0);
                const r = h.at;
                // A badge cut to its caller's box draws its label with `…` and its title begins with the
                // whole label, as on the static page (D313, D326).
                const room = r.w - h.findings.reduce((sum, n) => sum + markW(n) + 3, 0) - 14;
                const label = fit(h.label, Math.max(room, 0), 11, false);
                return (
                  <g key={`${h.id}-${i}`} className={classes.join(' ')} id={`${p}-h${i}`} data-id={h.id} data-change={changeOf(h.change)} data-inactive={dimmed ? 'true' : undefined} {...(select ? {...selectable(select, pick, tab(`h${i}`)), ...stopOf(`h${i}`)} : {})}>
                    <title>{dimTitle(changeTitle(label === h.label ? h.title : `${h.label}\n${h.title}`, changeOf(h.change)), dimmed)}</title>
                    <rect className="sa-scene__pill" x={r.x} y={r.y} width={r.w} height={r.h} rx={9} />
                    <text className="sa-scene__edge-label" x={px(r.x + marks + (r.w - marks) / 2)} y={px(r.y + 13)} textAnchor="middle">
                      {label}
                    </text>
                  </g>
                );
              })}
            </g>
          )}
          {!direct && edges}
          <g>
            {direct &&
              scene.edges.map((e, i) => {
                // `i` is the edge's place in the scene, by which `off` names it (D541).
                if (e.weight === undefined || e.findings.length === 0) return null;
                const marks = e.findings.reduce((sum, n) => sum + markWidth(`link:${e.id}`, n) + 3, 0);
                const r = e.label_at;
                const classes = ['sa-scene__edge', 'sa-scene__edge--marked'];
                if (e.added_by) classes.splice(1, 0, 'sa-scene__edge--added');
                classes.push(...changeClass('edge', changeOf(e.change)));
                // Select mode: the pill lies over the boxes, so it emits its edge itself, marked like
                // its edge; the edge's own group stays the one stop of the keyboard (D366, D455).
                const pick = link(e.id, e.links);
                if (select?.on(pick)) classes.push('sa-scene__edge--selected');
                const dimmed = off.edges.has(i);
                if (dimmed) classes.push('sa-scene__edge--inactive');
                if (kept && !kept.edges.has(i)) classes.push('sa-scene__edge--dim');
                return (
                  <g key={`pill-${e.id}-${i}`} className={classes.join(' ')} data-id={e.id} data-change={changeOf(e.change)} data-inactive={dimmed ? 'true' : undefined} {...(select ? {...selectable(select, pick), tabIndex: -1} : {})}>
                    <title>{dimTitle(changeTitle(e.title, changeOf(e.change)), dimmed)}</title>
                    <rect className="sa-scene__pill" x={r.x} y={r.y} width={r.w} height={r.h} rx={9} />
                    <text className="sa-scene__edge-label" x={px(r.x + marks + (r.w - marks) / 2)} y={px(r.y + 13)} textAnchor="middle">
                      {e.label}
                    </text>
                  </g>
                );
              })}
            {scene.marks.map((m, k) => {
              // In select mode a mark takes no pointer events: a click on it reaches the box or edge under it (D459).
              const mark = (
                <g key={`${m.finding}-${m.subject}`} className={m.gate ? 'sa-scene__mark' : 'sa-scene__mark sa-scene__mark--note'} pointerEvents={select ? 'none' : undefined}>
                  <title>{`finding ${m.finding}: ${m.rule} on ${m.subject}${markNote(m.gate, m.outcome)}`}</title>
                  <rect x={px(m.x - m.w / 2)} y={px(m.y - 8)} width={m.w} height={16} rx={8} />
                  <text x={m.x} y={px(m.y + 3.5)} textAnchor="middle">
                    {`!${m.finding}`}
                  </text>
                </g>
              );
              // In select mode a finding mark links nothing (D452).
              return select ? (
                mark
              ) : (
                <a key={`${m.finding}-${m.subject}`} href={`#finding-${m.finding}`} {...anchorStop(`m${k}`)}>
                  {mark}
                </a>
              );
            })}
          </g>
          {live && <LiveMarks scene={scene} store={live} />}
          </World>
        </svg>
      </div>
      {local && <FollowCaption scene={scene} picked={picked} />}
      {scene.legend.length > 0 && (
        <ul className="sa-legend" aria-label={`Legend of ${scene.view.title}`}>
          {scene.legend.map((entry) => (
            <li key={entry.label} className={`sa-c-${entry.colour}`}>
              <Icon name={entry.icon} presentation={presentation} className="sa-legend__icon" />
              <strong>{entry.label}</strong>
              {entry.blocks.length > 0 ? `: ${entry.blocks.join(', ')}` : ''}
            </li>
          ))}
        </ul>
      )}
    </figure>
  );
}

/**
 * The world group of the viewport (D522): while `active`, what is drawn lies in one `<g>` whose
 * transform the viewport writes through `world`, not through React; before, it is drawn as before.
 */
function World({active, world, children}: {active: boolean; world: RefObject<SVGGElement | null>; children: ReactNode}): ReactNode {
  return active ? (
    <g className="sa-scene__world" ref={world}>
      {children}
    </g>
  ) : (
    children
  );
}

/** The caption of the docs site's Follow mode: the part followed and a link to its page (D525). */
function FollowCaption({scene, picked}: {scene: Scene; picked: Selection | null}): ReactNode {
  const b = picked ? scene.boxes.find((x) => x.id === picked.id) : undefined;
  return (
    <p className="sa-graph__follow" aria-live="polite">
      {b ? (
        <>
          Following <strong>{b.label}</strong>
          {b.focus ? (
            <>
              : <a href={route(b.focus)}>open its page</a>
            </>
          ) : b.collapsed ? (
            <>
              : <a href={`#view-${viewKey(b.collapsed.view)}`}>open its view</a>
            </>
          ) : null}
        </>
      ) : (
        'Pick a part to follow it: the parts and links around it stay, the rest is dimmed.'
      )}
    </p>
  );
}

type Nesting = SceneBox & {nested: SceneNested};

/**
 * The parts of `boxes` that nest a document (story:graph-nested-expand): per part a button in the
 * top left of the room its box reserves, outside any link of the box, with `aria-expanded`; the
 * drawing of the nested document in that room while expanded. The room is in the scene whether the
 * drawing is shown or not, so expanding moves no other box. Nothing for boxes without one.
 * `prefix` is the stem of the nested drawings' ids: the drawing's prefix and `-`, then `n<i>` per
 * level, with no `-` after the drawing's prefix, so no id meets one of another view (D513). `stop`
 * gives the attributes of each button as a stop of the drawing's keyboard (D523). `off` names the
 * dimmed boxes of `boxes` by their index there: the button of a dimmed part is dimmed and stays a
 * button (D602). `inactive`, the host's flat list of ids, goes on to each nested drawing (D600).
 */
function NestLayer({
  boxes,
  prefix,
  presentation,
  stop,
  off,
  inactive,
}: {boxes: SceneBox[]; prefix: string; presentation?: Presentation; stop?: (i: number) => {tabIndex?: number}; off: Inactive; inactive?: readonly string[]}): ReactNode {
  const [open, setOpen] = useState<ReadonlySet<string>>(() => new Set());
  const nesting = boxes.flatMap((b, k) => (b.nested !== undefined ? [{b: b as Nesting, dimmed: off.boxes.has(k)}] : []));
  if (nesting.length === 0) return null;
  const toggle = (id: string) =>
    setOpen((was) => {
      const next = new Set(was);
      if (!next.delete(id)) next.add(id);
      return next;
    });
  return (
    <g className="sa-scene__nests">
      {nesting.map(({b, dimmed}, i) => {
        const n = b.nested;
        const expanded = open.has(b.id);
        return (
          <g key={`${b.id}-${i}`}>
            {expanded && <NestedDrawing part={b} prefix={`${prefix}n${i}`} presentation={presentation} inactive={inactive} />}
            <g
              role="button"
              tabIndex={0}
              {...stop?.(i)}
              className={dimmed ? 'sa-scene__expand sa-scene__expand--inactive' : 'sa-scene__expand'}
              data-id={b.id}
              data-inactive={dimmed ? 'true' : undefined}
              aria-expanded={expanded}
              aria-label={`${expanded ? 'Collapse' : 'Expand'} ${b.label}: ${n.document}`}
              onClick={() => toggle(b.id)}
              onKeyDown={(e) => {
                if (e.key === 'Enter' || e.key === ' ') {
                  e.preventDefault();
                  toggle(b.id);
                }
              }}>
              <title>{dimTitle(`${expanded ? 'Hide' : 'Show'} ${n.document} inside ${b.label}`, dimmed)}</title>
              <rect x={px(n.x + 1)} y={px(n.y + 1)} width={14} height={14} rx={3} />
              <text x={px(n.x + 8)} y={px(n.y + 12)} textAnchor="middle">
                {expanded ? '−' : '+'}
              </text>
            </g>
          </g>
        );
      })}
    </g>
  );
}

/**
 * The drawing of the document `part` nests, in the room of its box: boxes, badges and edges, and the
 * parts of it that nest in turn. It dims by the host's ids on its own boxes, edges and badges (D600,
 * D603); whether `part` itself is dimmed does not reach it (D601).
 */
function NestedDrawing({part, prefix, presentation, inactive}: {part: Nesting; prefix: string; presentation?: Presentation} & InactiveProps): ReactNode {
  const n = part.nested;
  const off = inactiveParts(n, inactive);
  const curved = n.layout === 'rows';
  // A drawing of a view with `route: direct` (its edges have a weight) is drawn as a direct scene is
  // (D363, D364, D367): each edge one curve (an arc through its `bend`), its line by its weight, no
  // pill, the edges behind the boxes and the arrowhead in px. A nested drawing has no findings (D462),
  // so no edge of it has a pill over the boxes.
  const direct = n.edges.some((e) => e.weight !== undefined);
  const edges = (
    <g>
      {n.edges.map((e, i) => {
        const classes = ['sa-scene__edge'];
        if (e.added_by) classes.push('sa-scene__edge--added');
        classes.push(...changeClass('edge', changeOf(e.change)));
        const dimmed = off.edges.has(i);
        if (dimmed) classes.push('sa-scene__edge--inactive');
        const r = e.label_at;
        const stroke = e.weight !== undefined ? directStroke(e.weight, false) : undefined;
        return (
          <g key={`${e.id}-${i}`} className={classes.join(' ')} data-id={e.id} data-change={changeOf(e.change)} data-inactive={dimmed ? 'true' : undefined}>
            <title>{dimTitle(changeTitle(e.title, changeOf(e.change)), dimmed)}</title>
            <path
              d={e.weight !== undefined ? directCurve(e) : curved ? curve(e.points) : polyline(e.points)}
              markerEnd={`url(#${prefix}arrow)`}
              style={stroke !== undefined ? {strokeWidth: stroke} : undefined}
            />
            {e.weight === undefined && (
              <>
                <rect className="sa-scene__pill" x={r.x} y={r.y} width={r.w} height={r.h} rx={9} />
                <text className="sa-scene__edge-label" x={px(r.x + r.w / 2)} y={px(r.y + 13)} textAnchor="middle">
                  {e.label}
                </text>
              </>
            )}
          </g>
        );
      })}
    </g>
  );
  return (
    <g className="sa-scene__nested" data-nests={part.id}>
      <defs>
        <marker
          id={`${prefix}arrow`}
          viewBox="0 0 10 10"
          refX="9"
          refY="5"
          {...(direct ? {markerUnits: 'userSpaceOnUse', markerWidth: '10', markerHeight: '10'} : {markerWidth: '7', markerHeight: '7'})}
          orient="auto-start-reverse">
          <path d="M0 0L10 5L0 10z" className="sa-scene__arrowhead" />
        </marker>
      </defs>
      <rect className="sa-scene__nested-room" x={n.x} y={n.y} width={n.w} height={n.h} rx={4} />
      {(n.rows ?? []).length > 0 && (
        <g>
          {(n.rows ?? []).map((band) => (
            <g key={`${band.title}-${band.y}`}>
              <rect className="sa-scene__band" x={px(n.x + 4)} y={band.y} width={px(n.w - 8)} height={band.h} rx={6} />
              <text className="sa-scene__band-title" x={px(n.x + 12)} y={px(band.y + 16)}>
                {band.title}
              </text>
            </g>
          ))}
        </g>
      )}
      {direct && edges}
      <g>
        {n.boxes.map((b, i) => {
          const child = b.parent !== undefined && b.lines.length === 0;
          const classes = ['sa-scene__box', `sa-c-${b.colour}`];
          if (b.ghost) classes.push('sa-scene__box--ghost');
          if (b.container) classes.push('sa-scene__box--container');
          if (child) classes.push('sa-scene__box--child');
          if (b.hub) classes.push('sa-scene__box--hub');
          if (b.collapsed) classes.push('sa-scene__box--collapsed');
          classes.push(...changeClass('box', changeOf(b.change)));
          const dimmed = off.boxes.has(i);
          if (dimmed) classes.push('sa-scene__box--inactive');
          const lx = b.x + PAD + (b.icon ? ICON + 6 : 0);
          return (
            <g key={`${b.id}-${i}`} className={classes.join(' ')} data-id={b.id} data-change={changeOf(b.change)} data-inactive={dimmed ? 'true' : undefined}>
              <title>{dimTitle(changeTitle(b.title, changeOf(b.change)), dimmed)}</title>
              <ChangeOutline box={b} />
              <rect className="sa-scene__body" x={b.x} y={b.y} width={b.w} height={b.h} rx={6} />
              {child ? (
                <text className="sa-scene__label" x={px(b.x + 8)} y={px(b.y + 16)}>
                  {b.label}
                </text>
              ) : (
                <>
                  {b.icon && (
                    <svg x={px(b.x + PAD)} y={px(b.y + PAD)} width={ICON} height={ICON} viewBox="0 0 14 14" className="sa-scene__icon">
                      <Icon name={b.icon} presentation={presentation} className="sa-scene__icon-inner" title={b.icon} />
                    </svg>
                  )}
                  <text className="sa-scene__label" x={px(lx)} y={px(b.y + PAD + 13)}>
                    {b.label}
                  </text>
                  {b.lines.map((line, k) => (
                    <text key={k} className="sa-scene__line" x={px(b.x + PAD)} y={px(b.y + PAD + LABEL_H + 11 + k * LINE_H)}>
                      {line}
                    </text>
                  ))}
                </>
              )}
            </g>
          );
        })}
      </g>
      <g>
        {(n.badges ?? []).map((h, i) => {
          const room = h.at.w - 14;
          const label = fit(h.label, Math.max(room, 0), 11, false);
          const dimmed = off.badges.has(i);
          const classes = ['sa-scene__badge', ...changeClass('badge', changeOf(h.change))];
          if (dimmed) classes.push('sa-scene__badge--inactive');
          return (
            <g key={`${h.id}-${i}`} className={classes.join(' ')} data-id={h.id} data-change={changeOf(h.change)} data-inactive={dimmed ? 'true' : undefined}>
              <title>{dimTitle(changeTitle(label === h.label ? h.title : `${h.label}\n${h.title}`, changeOf(h.change)), dimmed)}</title>
              <rect className="sa-scene__pill" x={h.at.x} y={h.at.y} width={h.at.w} height={h.at.h} rx={9} />
              <text className="sa-scene__edge-label" x={px(h.at.x + h.at.w / 2)} y={px(h.at.y + 13)} textAnchor="middle">
                {label}
              </text>
            </g>
          );
        })}
      </g>
      {!direct && edges}
      <NestLayer boxes={n.boxes} prefix={prefix} presentation={presentation} off={off} inactive={inactive} />
    </g>
  );
}
