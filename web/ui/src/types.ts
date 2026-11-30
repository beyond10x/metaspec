/**
 * The data the components draw. It is written by `metaspec docs build` (site.json,
 * pages/<id>.json) and later served by the studio; the shapes follow the schemas in schema/ of
 * metaspec: metaspec-site/1 (Presentation), metaspec-page/1 (the data of each component),
 * metaspec-scene/1 (Scene) and metaspec-kpis/1 (KpiRow).
 */

/** How one block is drawn, from the pack's manifest through metaspec. */
export interface BlockStyle {
  label: string;
  colour: string;
  icon: string | null;
  group: string;
  layer: number | null;
  layer_name: string | null;
  route: string | null;
}

export interface Group {
  label: string;
  colour: string;
  icon: string | null;
}

/** The presentation table of a pack: one per site, read by every component. */
export interface Presentation {
  blocks: Record<string, BlockStyle>;
  groups: Group[];
  /** The 14 by 14 stroke path of each icon metaspec draws; any other icon is its first letter. */
  icons: Record<string, string>;
  vocabulary: Record<string, string>;
}

export interface MapRow {
  layer: number | null;
  name: string;
  y: number;
  h: number;
}

export interface MapBlock {
  name: string;
  label: string;
  layer: number | null;
  summary: string;
  route: string | null;
  kpis: number;
  entities: number;
  commands: number;
  events: number;
  views: number;
  uses: string[];
  used_by: string[];
  band: boolean;
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface MapEdge {
  from: string;
  to: string;
  count: number;
  d: string;
}

export interface LayerMapData {
  width: number;
  height: number;
  rows: MapRow[];
  blocks: MapBlock[];
  edges: MapEdge[];
}

export type Counts = Partial<Record<'entities' | 'commands' | 'events' | 'views' | 'refusals' | 'kpis', number>>;

export interface BlockHeaderData {
  name: string;
  label: string;
  layer: number | null;
  layer_name: string | null;
  planned: boolean;
  counts: Counts;
}

export interface Transition {
  name: string;
  from: string[];
  to: string;
}

export interface LifecycleData {
  entity: string;
  initial: string;
  states: string[];
  terminal?: string[] | null;
  transitions: Transition[];
}

export interface KpiMode {
  mode: string;
  direction: string;
}

export interface KpiRow {
  id: string;
  block: string;
  measure: string;
  unit: string;
  summary: string;
  how: string;
  direction: string;
  modes: KpiMode[];
  gate: boolean;
  reads: string[];
  status: string;
  extra: Record<string, string>;
  layer: number | null;
  planned: boolean;
  route: string | null;
}

export interface KpiCatalogueData {
  format: string;
  /** The pack's name of the measure field, shown as its column. */
  measure: string;
  /** The pack's name of the modes field. */
  modes: string;
  kpis: KpiRow[];
}

/**
 * How a part or link differs between two variants of a document (`metaspec diff`, metaspec-diff/1): only the
 * other document has it, only the base has it, a field of it differs, or a part of the document it nests differs.
 */
export type Change = 'added' | 'removed' | 'changed' | 'inside';

export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface SceneBox extends Rect {
  id: string;
  block?: string;
  label: string;
  lines: string[];
  colour: string;
  icon?: string;
  group: string;
  parent?: string;
  container: boolean;
  on_border: boolean;
  ghost: boolean;
  /** A hub of the view: drawn once, apart; each link to it is a badge on its caller. */
  hub?: boolean;
  /**
   * A collapsed region: one box for it and its parts, linking the view `<view>/<region>`; or a group
   * of the parts of one block outside a region, linking `<view>/<box id>`, with its `members` and,
   * when the view splits the block by a field, `by`.
   */
  collapsed?: {
    parts: number;
    view: string;
    findings: number[];
    members?: string[];
    by?: {field: string; value: string};
    /** For the card of a region in the layout cards: the text of the view's summary field of its part. */
    summary?: string;
    /** For the card of a region in the layout cards: the sequences with a step from or to the region or a part inside it. */
    sequences?: string[];
  };
  /** The route of the part's focus page, which its box opens; absent for a ghost, a collapsed region or a group. */
  focus?: string;
  /** For a group box `group:<holder>[:<side>][:<value>]` of the layout sides: the ids of the parts it stands for. */
  members?: string[];
  findings: number[];
  title: string;
  /**
   * For the box of a part that nests a document: that document's drawing in the room the box
   * reserves (`x`, `y`, `w`, `h`), in the coordinates of the scene. GraphView shows or hides it in
   * place; no other box moves.
   */
  nested?: SceneNested;
  /**
   * Set by `metaspec diff` only (D495): how the part differs between two variants of the document.
   * GraphView draws a class (`sa-scene__box--new`, `--removed`, `--changed`, `--inside`), `data-change`, a
   * word in the title and an outline; nothing moves. Absent in every scene without a diff.
   */
  change?: Change;
}

/** The drawing of the document a part nests, inside the part's box. */
export interface SceneNested extends Rect {
  /** `sha256:` and the SHA-256 of the nested document's bytes. */
  digest: string;
  document: string;
  view: string;
  /** `nested` or `rows`. */
  layout: string;
  /** For layout `rows`: the bands of the drawing, each across the room. */
  rows?: {title: string; y: number; h: number}[];
  boxes: SceneBox[];
  edges: SceneEdge[];
  badges?: SceneBadge[];
}

export interface SceneEdge {
  id: string;
  from: string;
  to: string;
  carries?: string;
  label: string;
  points: [number, number][];
  label_at: Rect;
  added_by?: string;
  findings: number[];
  title: string;
  /** For an edge across the border of a collapsed region: how many links it stands for. */
  count?: number;
  /** For an edge across the border of a collapsed region: the links it stands for. */
  links?: string[];
  /**
   * For an edge of a view with `route: direct`: the links it stands for, its `count` or 1. Written for
   * every edge of such a view and no other, so a scene with it is drawn direct.
   */
  weight?: number;
  /**
   * For a direct edge between two boxes of one row (or a box and itself): the height of both control points of
   * its curve, an arc over the row or under it. Absent for every other edge.
   */
  bend?: number;
  /** Set by `metaspec diff` only: how the link differs between two variants of the document; `inside` for an edge that stands for several links of which one differs. */
  change?: Change;
}

/** A link to a hub drawn as a badge inside its caller's box. */
export interface SceneBadge {
  id: string;
  from: string;
  to: string;
  carries?: string;
  label: string;
  at: Rect;
  added_by?: string;
  findings: number[];
  title: string;
  /** For a badge of a link across the border of a collapsed region: how many links it stands for. */
  count?: number;
  /** For a badge of a link across the border of a collapsed region: the links it stands for. */
  links?: string[];
  /** Set by `metaspec diff` only, as on an edge. */
  change?: Change;
}

export interface SceneMark {
  finding: number;
  rule: string;
  gate: boolean;
  subject: string;
  /** The finding's outcome (D639): the mark's title reads it in place of "(not gated)". Left out: none. */
  outcome?: 'unknown' | 'excepted';
  x: number;
  y: number;
  w: number;
}

export interface LegendEntry {
  label: string;
  colour: string;
  icon?: string;
  blocks: string[];
}

/** A part of a matrix: a column's or a row's head, or a part listed below it. */
export interface MatrixHead {
  id: string;
  block?: string;
  /** The block in the pack's words: the heads are grouped by it. */
  block_label: string;
  colour: string;
  icon?: string;
  group: string;
  findings: number[];
  title: string;
  collapsed?: SceneBox['collapsed'];
}

/** The links from one caller to one target. */
export interface MatrixCell {
  caller: string;
  target: string;
  /** The link names in the pack's words, sorted; `×<n>` after a rolled-up link of n links. */
  names: string[];
  links: string[];
  findings: number[];
  /** The number of links the cell stands for: in every cell of a view with `cells: count`, else when one of its links is rolled up. */
  count?: number;
  /** With `cells: count`: 1 to 4, ceil(4 * count / max), max the largest count of the matrix. */
  shade?: number;
}

/** A link of a matrix in no cell, listed below it. */
export interface MatrixLink {
  id: string;
  from: string;
  to: string;
  carries?: string;
  label: string;
  findings: number[];
  title: string;
  count?: number;
  links?: string[];
}

/** A view of layout matrix: the targets as columns, their callers as rows, the link names in the cells. */
export interface Matrix {
  targets: MatrixHead[];
  callers: MatrixHead[];
  cells: MatrixCell[];
  parts: MatrixHead[];
  links: MatrixLink[];
  marks: {finding: number; rule: string; gate: boolean; subject: string; outcome?: 'unknown' | 'excepted'}[];
  /** With `cells: count`: the cell counts plus the links listed below the matrix. */
  total?: number;
}

/** A laid-out view of a document, metaspec-scene/1. */
export interface Scene {
  format: string;
  document: string;
  view: {id: string; title: string; layout: string; implicit: boolean};
  width: number;
  height: number;
  rows: {title: string; y: number; h: number}[];
  boxes: SceneBox[];
  edges: SceneEdge[];
  badges?: SceneBadge[];
  marks: SceneMark[];
  legend: LegendEntry[];
  /** For layout matrix only; such a scene has no coordinates and no boxes. */
  matrix?: Matrix;
}

/** A view with hubs and its view `<id>/edges`, drawn as one view with a switch. */
export interface GraphSwitchData {
  views: [Scene, Scene];
}

/** What a click on a view does: open what it links (the docs site), or tell the host what was selected. */
export type Interaction = 'navigate' | 'select';

/** A part or a link of a scene, by its id. */
export interface SelectionRef {
  kind: 'part' | 'link';
  id: string;
}

/** What a click, Enter or Space selected in select mode. */
export interface Selection extends SelectionRef {
  /** For a rolled-up edge or badge: the ids of the links it stands for. */
  links?: string[];
  /** For a group box: the ids of the parts it stands for. */
  members?: string[];
}

/**
 * The select mode of `GraphView` and `GraphSwitch`. With `interaction: 'select'` the view draws no
 * link, calls `onSelect` and marks what `selected` names; the default `navigate` ignores both.
 */
export interface SelectProps {
  interaction?: Interaction;
  onSelect?: (selection: Selection) => void;
  selected?: readonly SelectionRef[];
}

/**
 * The parts a host marks inactive, by part id (D530): `GraphView` and `GraphSwitch` draw their boxes
 * and the edges and badges at them dimmed. A matrix ignores it.
 */
export interface InactiveProps {
  inactive?: readonly string[];
}

/**
 * The viewport of a drawing of `GraphView` and `GraphSwitch` (story:graph-viewport). Once its
 * frame has a width it opens fitted to it, never below `minLabelPx`, and zooms and pans.
 */
export interface ViewportProps {
  /**
   * In select mode: dim every box, edge and badge outside the neighbourhood of the selected parts
   * (D525). The docs site has a Follow toggle in the toolbar instead.
   */
  follow?: boolean;
  /** The least size on screen, in px, of the drawing's 11 px text: the floor of the zoom (D520). Default 12; 0 turns the floor off. */
  minLabelPx?: number;
}

export interface FindingRow {
  n: number;
  rule: string;
  gate: boolean;
  subject: string;
  message: string;
  drawn_in: string[];
  /** The tool did not run the rule on the document: no break of it. Left out: false. */
  not_run?: boolean;
  /** An outcome beyond a break (D615): no break of the rule, never gated. Left out: an ordinary finding. */
  outcome?: 'unknown' | 'excepted';
}

export interface FindingsData {
  findings: FindingRow[];
  views: {id: string; title: string}[];
}

export interface RecordTableData {
  title: string;
  at: string;
  key: string | null;
  columns: string[];
  rows: string[][];
}

/** The state of a check, as metaspec-score/1 names it. */
export type CheckStateWord = 'ran' | 'no_tool' | 'no_check' | 'not_trusted' | 'timed_out' | 'refused' | 'failed';

/** The verdict of one KPI of a variant against the baseline, computed by metaspec. */
export type Verdict = 'better' | 'worse' | 'same' | 'not_ordered';

/** One KPI value of a score with the direction and the gate of its catalogue row. */
export interface ScoreKpi {
  id: string;
  value: number;
  direction: 'higher' | 'lower' | 'none';
  gate: boolean;
}

/** One figure of a score: a KPI value the simulation answered for a subject of an axis. */
export interface ScoreFigure {
  id: string;
  axis: string;
  subject: string;
  value: number;
  direction: 'higher' | 'lower' | 'none';
  gate: boolean;
  source: 'simulate';
}

/** The score of one document, metaspec-score/1. */
export interface ScoreData {
  format: string;
  pack: string;
  document: string;
  state: CheckStateWord;
  message?: string;
  valid?: boolean;
  gated?: number;
  findings?: {format: string; valid: boolean; findings: {rule: string; gate: boolean; subject: string; message: string}[]};
  kpis?: ScoreKpi[];
  figures?: ScoreFigure[];
  /** By the written name of each KPI and figure (a KPI id without a space or `~` as it is). */
  verdicts?: Record<string, Verdict>;
  /** Only in a variant's score whose check ran and that fails a gate: the written names it fails. */
  gate_failed?: string[];
  /** In every variant's score: whether the candidate is feasible, as metaspec computed it. */
  feasible?: boolean;
}

/** One edit of a patch, metaspec-patch/1: tagged by `op`. */
export type Edit =
  | {op: 'add_part'; part: string; block: string; fields: Record<string, unknown>}
  | {op: 'remove_part'; part: string}
  | {op: 'set_field'; subject: string; path: string; value: unknown}
  | {op: 'add_link'; from: string; to: string; carries: string; fields: Record<string, unknown>}
  | {op: 'remove_link'; link: string}
  | {op: 'move'; part: string; kind?: string; into?: string}
  | {op: 'mark'; subject: string; path: string; vary: unknown}
  | {op: 'unmark'; subject: string; path: string}
  | {op: 'set_border'; parts: string[]}
  | {op: 'pack_verb'; verb: string; arguments: unknown};

/** The result of a search, metaspec-result/1. */
export interface ResultData {
  format: string;
  pack: string;
  document: string;
  digest: string;
  verb: 'search';
  baseline: {score: ScoreData};
  seed: number | null;
  budget: number;
  deadline_seconds: number;
  time_limit_seconds?: number;
  /** The strategy of the search; absent means enumerate. */
  strategy?: 'enumerate' | 'hill_climb' | 'beam';
  /** The width of a beam search: present when `strategy` is `beam` and only then. */
  beam_width?: number;
  runs: number;
  /** The best variant as metaspec recorded it; absent when the result has none. */
  best?: string;
  /** The front as metaspec recorded it, in evaluation order: variant ids, or `baseline`. */
  front?: string[];
  variants: {id: string; edits: {format: string; edits: Edit[]}; score: ScoreData}[];
  trace: {eval: number; variant: string}[];
  stop: {reason: 'deadline' | 'budget' | 'no_better_neighbour' | 'exhausted'; evaluated: number};
}

/**
 * The data of ResultSections: a search result given to the build for the page's document, the
 * unit of the catalogue row of each KPI it names, and the value as written of each marked place
 * of the document (`subject` and `path` as an edit names them).
 */
export interface ResultSectionsData {
  result: ResultData;
  units?: Record<string, string>;
  written?: {subject: string; path: string; value: unknown}[];
}

/** One link of a page to a page outside the pack (D327). */
export interface PageLink {
  title: string;
  href: string;
}

/** The data of PageLinks: the links of a page to pages outside the pack, in the manifest's order. */
export interface PageLinksData {
  links: PageLink[];
}
