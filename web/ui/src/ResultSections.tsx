import {Fragment, useEffect, useMemo, useRef, useState, type MouseEvent, type ReactNode} from 'react';
import {useScrollRegion} from './scroll.js';
import type {CheckStateWord, Edit, Presentation, ResultData, ResultSectionsData, ScoreData, ScoreFigure, Verdict} from './types.js';

/** A KPI value: an integer as is, any other value with 4 significant digits, trailing zeros cut. */
function number(v: number | null | undefined): string {
  if (v === null || v === undefined || Number.isNaN(v)) return '–';
  if (Number.isInteger(v)) return String(v);
  return String(Number(v.toPrecision(4)));
}

/** A KPI id as a label: the empty id, which the score schema admits, is named. */
function label(id: string): string {
  return id === '' ? '(empty id)' : id;
}

/** The member `key` of a record read from data, only when the record has it as its own. */
function own<T>(record: Record<string, T> | undefined, key: string): T | undefined {
  return record !== undefined && Object.hasOwn(record, key) ? record[key] : undefined;
}

/** A part of a written name, as metaspec writes it in `verdicts` and `gate_failed`: `~` as `~0`, a space as `~s`. */
function escaped(part: string): string {
  return part.replace(/~/g, '~0').replace(/ /g, '~s');
}

/** The written name of a figure: `<id> of <axis> <subject>`, each part escaped. */
function figureName(f: ScoreFigure): string {
  return `${escaped(f.id)} of ${escaped(f.axis)} ${escaped(f.subject)}`;
}

/** A figure as a label: its KPI id, then its axis and subject. */
function figureLabel(f: ScoreFigure): string {
  return `${label(f.id)} · ${f.axis} ${f.subject}`;
}

function shown(v: unknown): string {
  if (v === undefined) return '–';
  return typeof v === 'string' ? v : JSON.stringify(v);
}

/** Why the search stopped, one sentence per reason, read from `stop` alone. */
function stopSentence(stop: ResultData['stop']): string {
  switch (stop.reason) {
    case 'deadline':
      return 'Stopped: the time limit passed.';
    case 'budget':
      return `Stopped: the budget was used up after ${stop.evaluated} candidates.`;
    case 'no_better_neighbour':
      return 'Stopped: no better neighbour was left to move to.';
    case 'exhausted':
      return 'Stopped: every candidate was scored.';
  }
}

/** A mark of a variant: its word in the page, its name for assistive technology. */
function Mark({kind}: {kind: 'front' | 'best'}): ReactNode {
  return (
    <span role="img" aria-label={kind === 'front' ? 'in the front' : 'best variant'} className={`sa-result__mark sa-result__mark--${kind}`}>
      {kind}
    </span>
  );
}

function stateWord(state: CheckStateWord): string {
  return state.replace(/_/g, ' ');
}

function verdictWord(v: Verdict): string {
  return v.replace(/_/g, ' ');
}

/** One edit as a line: `<subject> <path>: <as written> -> <value>` for a field, else its members. */
function editLine(e: Edit, written: ResultSectionsData['written']): string {
  if (e.op === 'set_field') {
    const before = written?.find((w) => w.subject === e.subject && w.path === e.path);
    return `${e.subject} ${e.path}: ${before ? shown(before.value) : '–'} -> ${shown(e.value)}`;
  }
  const {op, ...members} = e;
  return `${op} ${Object.entries(members)
    .map(([k, v]) => `${k}: ${shown(v)}`)
    .join(', ')}`;
}

/** The filters and the order of the rows, kept in the address so that every state has a URL. */
interface View {
  q: string;
  state: string[];
  sort: string;
  up: boolean;
}

const DEFAULT: View = {q: '', state: [], sort: 'variant', up: true};

function readView(search: string): View {
  const p = new URLSearchParams(search);
  return {
    q: p.get('q') ?? '',
    state: (p.get('state') ?? '').split(',').filter(Boolean),
    sort: p.get('sort') ?? DEFAULT.sort,
    up: p.get('desc') === null,
  };
}

function writeView(v: View): string {
  const p = new URLSearchParams();
  if (v.q) p.set('q', v.q);
  if (v.state.length) p.set('state', v.state.join(','));
  if (v.sort !== DEFAULT.sort) p.set('sort', v.sort);
  if (!v.up) p.set('desc', '');
  const s = p.toString();
  return s ? `?${s}` : '';
}

type Row = ResultData['variants'][number];

function kpiValue(score: ScoreData, id: string): number | undefined {
  return score.state === 'ran' ? score.kpis?.find((k) => k.id === id)?.value : undefined;
}

function figureValue(score: ScoreData, name: string): number | undefined {
  return score.state === 'ran' ? score.figures?.find((f) => figureName(f) === name)?.value : undefined;
}

/** The value a column sorts a row by; a row without one sorts last. */
function sortValue(r: Row, key: string): number | string | undefined {
  if (key === 'variant') return Number(r.id.slice(1));
  if (key === 'state') return r.score.state;
  if (key === 'valid') return r.score.valid === undefined ? undefined : Number(r.score.valid);
  if (key === 'gated') return r.score.gated;
  if (key.startsWith('kpi:')) return kpiValue(r.score, key.slice(4));
  if (key.startsWith('fig:')) return figureValue(r.score, key.slice(4));
  return undefined;
}

/**
 * The order of two rows by a column, ascending when `up`: a row without a value sorts last in
 * both directions, the direction applies to the rows that have one.
 */
function compare(a: Row, b: Row, key: string, up = true): number {
  const x = sortValue(a, key);
  const y = sortValue(b, key);
  if (x === undefined || y === undefined) return x === y ? 0 : x === undefined ? 1 : -1;
  const order = typeof x === 'number' && typeof y === 'number' ? x - y : String(x).localeCompare(String(y));
  return up ? order : -order;
}

/**
 * A search result (metaspec-result/1) given to the docs build for this page's document: the
 * baseline with its KPI values, the unit and the direction of each catalogue row, the seed, the
 * budget, the number of tool runs and why the search stopped, and one row per variant with its
 * edits, state, validity, gated findings, KPI values and figures (a KPI value per subject of an
 * axis, one column each). The change from the baseline is the verdict the result records for each
 * KPI and figure, under its written name; this component computes no comparison. A variant whose
 * check did not run shows its state and no values. The front and the best variant are those the
 * result records (`front`, `best`): the front is listed as its own block above the table, its
 * member `baseline` as the baseline row, each variant of it with a link to its row that clears the
 * filters of the table, and each variant of it, and the best one, carries a named
 * mark in the table; a variant whose score records `feasible` false is shown as not feasible and
 * never marked. The strategy and the beam width are drawn when the result has them.
 */
export function ResultSections({data}: {data: ResultSectionsData | null; presentation?: Presentation}): ReactNode {
  const result = data?.result;
  const [view, setView] = useState<View>(DEFAULT);
  const loaded = useRef(false);
  const scroller = useRef<HTMLDivElement>(null);
  const region = useScrollRegion(scroller, 'Variants of the search');

  useEffect(() => {
    if (typeof window === 'undefined') return;
    setView(readView(window.location.search));
    loaded.current = true;
  }, []);
  useEffect(() => {
    if (typeof window === 'undefined' || !loaded.current) return;
    const next = writeView(view);
    if (next !== window.location.search) {
      window.history.replaceState(window.history.state, '', `${window.location.pathname}${next}${window.location.hash}`);
    }
  }, [view]);

  const variants = useMemo(() => result?.variants ?? [], [result]);
  const ids = useMemo(() => {
    const out: string[] = [];
    for (const s of [result?.baseline.score, ...variants.map((v) => v.score)]) {
      for (const k of s?.kpis ?? []) if (!out.includes(k.id)) out.push(k.id);
    }
    return out;
  }, [result, variants]);
  // The figures of every score, by written name, in the order first met: one column each.
  const figures = useMemo(() => {
    const out = new Map<string, ScoreFigure>();
    for (const s of [result?.baseline.score, ...variants.map((v) => v.score)]) {
      for (const f of s?.figures ?? []) if (!out.has(figureName(f))) out.set(figureName(f), f);
    }
    return out;
  }, [result, variants]);
  const directions = useMemo(() => {
    const out = new Map<string, string>();
    for (const s of [result?.baseline.score, ...variants.map((v) => v.score)]) {
      for (const k of s?.kpis ?? []) if (!out.has(k.id)) out.set(k.id, k.direction);
    }
    return out;
  }, [result, variants]);
  const states = useMemo(() => {
    const out: string[] = [];
    for (const v of variants) if (!out.includes(v.score.state)) out.push(v.score.state);
    return out;
  }, [variants]);
  // A state of the address that no variant has is dropped: it would hide every row and has no
  // control to clear it.
  useEffect(() => {
    const known = view.state.filter((s) => states.includes(s));
    if (known.length !== view.state.length) setView({...view, state: known});
  }, [view, states]);
  const rows = useMemo(() => {
    const q = view.q.trim().toLowerCase();
    const filter = view.state.filter((s) => states.includes(s));
    const out = variants.filter(
      (v) =>
        (filter.length === 0 || filter.includes(v.score.state)) &&
        (!q || `${v.id} ${v.edits.edits.map((e) => editLine(e, data?.written)).join(' ')}`.toLowerCase().includes(q)),
    );
    out.sort((a, b) => compare(a, b, view.sort, view.up) || compare(a, b, 'variant'));
    return out;
  }, [variants, view, states, data]);
  // A link of the front block clears the search and the state filter; when they hid its row, the
  // row is reached once it is drawn again.
  const pending = useRef<string | null>(null);
  useEffect(() => {
    const id = pending.current;
    if (id === null || typeof document === 'undefined') return;
    const target = document.getElementById(`variant-${id}`);
    if (!target) return;
    pending.current = null;
    target.scrollIntoView?.();
    window.history.replaceState(window.history.state, '', `${window.location.pathname}${window.location.search}#variant-${id}`);
  }, [rows]);

  if (!data || !result) {
    return <p className="sa-result__none">No run result was given to the build for this document.</p>;
  }
  const unit = (id: string) => own(data.units, id);
  const base = result.baseline.score;
  const direction = (id: string) => {
    const d = directions.get(id);
    return d === undefined || d === 'none' ? 'no direction' : `${d} is better`;
  };
  const columns: [string, string][] = [
    ['variant', 'variant'],
    ['state', 'state'],
    ['valid', 'valid'],
    ['gated', 'gated findings'],
    ...ids.map((id): [string, string] => [`kpi:${id}`, label(id)]),
    ...[...figures].map(([name, f]): [string, string] => [`fig:${name}`, figureLabel(f)]),
  ];
  // The unit of a KPI column, or of a figure column by its KPI id.
  const unitOf = (key: string) =>
    key.startsWith('kpi:') ? unit(key.slice(4)) : key.startsWith('fig:') ? unit(figures.get(key.slice(4))?.id ?? '') : undefined;
  const facts = [
    result.seed === null ? 'no seed' : `seed ${result.seed}`,
    `budget ${result.budget}`,
    `${result.runs} tool runs`,
    `${result.deadline_seconds} s per tool run`,
    ...(result.time_limit_seconds !== undefined ? [`time limit ${result.time_limit_seconds} s`] : []),
    ...(result.strategy !== undefined ? [`strategy ${result.strategy.replace(/_/g, ' ')}`] : []),
    ...(result.beam_width !== undefined ? [`beam width ${result.beam_width}`] : []),
  ];
  const count = (state: string) => variants.filter((v) => v.score.state === state).length;
  // The marks read `front`, `best` and `feasible` as the result records them; a variant whose
  // score says it is not feasible is never marked.
  const infeasible = (v: Row) => v.score.feasible === false;
  const inFront = (v: Row) => !infeasible(v) && (result.front ?? []).includes(v.id);
  const isBest = (v: Row) => !infeasible(v) && result.best === v.id;
  const marked = result.front !== undefined || result.best !== undefined || variants.some((v) => v.score.feasible !== undefined);
  const toRow = (e: MouseEvent<HTMLAnchorElement>, id: string) => {
    if (view.q !== '' || view.state.length > 0) setView({...view, q: '', state: []});
    if (!rows.some((r) => r.id === id)) {
      e.preventDefault();
      pending.current = id;
    }
  };
  const frontMembers = (result.front ?? []).filter((m) => {
    if (m === 'baseline') return true;
    const v = variants.find((x) => x.id === m);
    return v !== undefined && !infeasible(v);
  });

  return (
    <section className="sa-result" aria-label="Search result">
      <p className="sa-result__stop">{stopSentence(result.stop)}</p>
      <p className="sa-result__facts">
        {facts.join(', ')}; {result.variants.length} variants evaluated.
      </p>
      <div className="sa-result__baseline">
        <p>
          The document as written: check {stateWord(base.state)}
          {base.state === 'ran'
            ? `, ${base.valid ? 'valid' : 'not valid'}, ${base.gated ?? 0} gated findings.`
            : `${base.message ? `: ${base.message}` : ''}.`}
        </p>
        {(base.kpis ?? []).length > 0 && (
          <div className="sa-table">
            <table>
              <caption>KPI values of the document as written</caption>
              <thead>
                <tr>
                  <th scope="col">KPI</th>
                  <th scope="col">value</th>
                  <th scope="col">unit</th>
                  <th scope="col">better</th>
                </tr>
              </thead>
              <tbody>
                {(base.kpis ?? []).map((k) => (
                  <tr key={k.id}>
                    <td>
                      <code>{label(k.id)}</code>
                    </td>
                    <td>{number(k.value)}</td>
                    <td>{unit(k.id) ?? '–'}</td>
                    <td>{direction(k.id)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
        {(base.figures ?? []).length > 0 && (
          <div className="sa-table">
            <table className="sa-result__figures">
              <caption>Figures of the document as written, per subject</caption>
              <thead>
                <tr>
                  <th scope="col">KPI</th>
                  <th scope="col">axis</th>
                  <th scope="col">subject</th>
                  <th scope="col">value</th>
                  <th scope="col">unit</th>
                  <th scope="col">better</th>
                </tr>
              </thead>
              <tbody>
                {(base.figures ?? []).map((f) => (
                  <tr key={figureName(f)} data-figure={figureName(f)}>
                    <td>
                      <code>{label(f.id)}</code>
                    </td>
                    <td>{f.axis}</td>
                    <td>{f.subject}</td>
                    <td>{number(f.value)}</td>
                    <td>{unit(f.id) ?? '–'}</td>
                    <td>{f.direction === 'none' ? 'no direction' : `${f.direction} is better`}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </div>
      {result.front !== undefined && (
        <div className="sa-result__front" role="group" aria-label="Front of the search">
          <p className="sa-result__front-title">Front of the search, as the result records it</p>
          {frontMembers.length === 0 ? (
            <p className="sa-result__none">The result records no candidate in the front.</p>
          ) : (
            <ul>
              {frontMembers.map((m) => {
                if (m === 'baseline') {
                  return (
                    <li key={m} data-front={m} className="sa-result__front-baseline">
                      baseline: the document as written
                    </li>
                  );
                }
                const v = variants.find((x) => x.id === m)!;
                return (
                  <li key={m} data-front={m}>
                    <a href={`#variant-${m}`} onClick={(e) => toRow(e, m)}>
                      {m}
                    </a>
                    {isBest(v) && <Mark kind="best" />}
                    {v.edits.edits.map((e, n) => (
                      <code key={n} className="sa-result__edit">
                        {editLine(e, data.written)}
                      </code>
                    ))}
                  </li>
                );
              })}
            </ul>
          )}
        </div>
      )}
      {variants.length === 0 ? (
        <p className="sa-result__none">The search evaluated no variant.</p>
      ) : (
        <>
          <div className="sa-kpis__controls sa-result__controls">
            <label className="sa-kpis__field">
              Search
              <input type="search" value={view.q} placeholder="variant or edit" onChange={(e) => setView({...view, q: e.target.value})} />
            </label>
            <div className="sa-kpis__group" role="group" aria-label="State">
              <span>State</span>
              {states.map((s) => (
                <button
                  key={s}
                  type="button"
                  className="sa-chip"
                  aria-pressed={view.state.includes(s)}
                  onClick={() => setView({...view, state: view.state.includes(s) ? view.state.filter((x) => x !== s) : [...view.state, s]})}
                >
                  {stateWord(s as CheckStateWord)}
                  <small>{count(s)}</small>
                </button>
              ))}
            </div>
          </div>
          <p className="sa-kpis__count" aria-live="polite">
            {rows.length} of {variants.length} variants
          </p>
          <div className="sa-kpis__scroll sa-result__variants" ref={scroller} {...region}>
            <table>
              <thead>
                <tr>
                  {columns.map(([key, name]) => (
                    <Fragment key={key}>
                      <th scope="col" aria-sort={view.sort === key ? (view.up ? 'ascending' : 'descending') : 'none'}>
                        <button type="button" onClick={() => setView({...view, sort: key, up: view.sort === key ? !view.up : true})}>
                          {name}
                          {unitOf(key) ? ` (${unitOf(key)})` : ''}
                          {view.sort === key ? (view.up ? ' ▲' : ' ▼') : ''}
                        </button>
                      </th>
                      {key === 'variant' && <th scope="col">edits</th>}
                      {key === 'variant' && marked && <th scope="col">front and best</th>}
                    </Fragment>
                  ))}
                </tr>
              </thead>
              <tbody>
                {rows.map((v) => {
                  const ran = v.score.state === 'ran';
                  return (
                    <tr key={v.id} id={`variant-${v.id}`}>
                      <th scope="row">{v.id}</th>
                      <td>
                        {v.edits.edits.map((e, n) => (
                          <code key={n} className="sa-result__edit">
                            {editLine(e, data.written)}
                          </code>
                        ))}
                      </td>
                      {marked && (
                        <td data-col="mark">
                          {infeasible(v) ? (
                            <span className="sa-result__infeasible">not feasible</span>
                          ) : (
                            <>
                              {inFront(v) && <Mark kind="front" />}
                              {isBest(v) && <Mark kind="best" />}
                            </>
                          )}
                        </td>
                      )}
                      <td data-col="state">
                        {stateWord(v.score.state)}
                        {!ran && v.score.message && <small className="sa-result__message">{v.score.message}</small>}
                      </td>
                      <td data-col="valid">{ran ? (v.score.valid ? 'valid' : 'not valid') : ''}</td>
                      <td data-col="gated">{ran ? String(v.score.gated ?? 0) : ''}</td>
                      {ids.map((id) => {
                        const value = kpiValue(v.score, id);
                        const verdict = ran ? own(v.score.verdicts, escaped(id)) : undefined;
                        return (
                          <td key={id} data-kpi={id}>
                            {ran && value !== undefined && number(value)}
                            {verdict && (
                              <>
                                {' '}
                                <span className={`sa-result__verdict sa-result__${verdict}`}>{verdictWord(verdict)}</span>
                              </>
                            )}
                          </td>
                        );
                      })}
                      {[...figures.keys()].map((name) => {
                        const value = figureValue(v.score, name);
                        const verdict = ran ? own(v.score.verdicts, name) : undefined;
                        return (
                          <td key={`fig:${name}`} data-figure={name}>
                            {ran && value !== undefined && number(value)}
                            {verdict && (
                              <>
                                {' '}
                                <span className={`sa-result__verdict sa-result__${verdict}`}>{verdictWord(verdict)}</span>
                              </>
                            )}
                          </td>
                        );
                      })}
                    </tr>
                  );
                })}
              </tbody>
            </table>
            {rows.length === 0 && <p className="sa-kpis__empty">No variant matches these filters.</p>}
          </div>
        </>
      )}
    </section>
  );
}
