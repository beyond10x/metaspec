import type {ReactNode} from 'react';
import {viewKey} from './anchor.js';
import {Icon} from './Icon.js';
import {link, part, type Select, selectMode} from './select.js';
import {markNote} from './text.js';
import type {Matrix, MatrixHead, Presentation, Scene, Selection, SelectProps} from './types.js';

/** The heads in runs of one block: the first head of each run and its length. */
function runs(heads: MatrixHead[]): [MatrixHead, number][] {
  const out: [MatrixHead, number][] = [];
  for (const h of heads) {
    const last = out[out.length - 1];
    if (last && last[0].block === h.block) last[1] += 1;
    else out.push([h, 1]);
  }
  return out;
}

/**
 * Select mode: a native button that selects a part or a link of the matrix (D454). A held Enter
 * or Space clicks it once: the default of a repeated keydown is prevented (D458).
 */
function Pick({select, pick, children}: {select: Select; pick: Selection; children: ReactNode}): ReactNode {
  return (
    <button
      type="button"
      className="sa-matrix__select"
      aria-pressed={select.on(pick)}
      onClick={() => select.emit(pick)}
      onKeyDown={(e) => {
        if (e.repeat && (e.key === 'Enter' || e.key === ' ')) e.preventDefault();
      }}>
      {children}
    </button>
  );
}

/** The number marks of findings, each a link to its row in the list of findings; in select mode text only. */
function Marks({matrix, ns, select}: {matrix: Matrix; ns: number[]; select?: Select}): ReactNode {
  return ns.map((n) => {
    const mark = matrix.marks.find((m) => m.finding === n);
    const gate = mark?.gate ?? true;
    const title = `finding ${n}: ${mark?.rule ?? ''}${markNote(gate, mark?.outcome)}`;
    if (select) {
      return (
        <span key={n} className={gate ? 'sa-badge' : 'sa-badge sa-badge--note'} title={title}>
          {`!${n}`}
        </span>
      );
    }
    return (
      <a key={n} className={gate ? 'sa-badge' : 'sa-badge sa-badge--note'} href={`#finding-${n}`} title={title}>
        {`!${n}`}
      </a>
    );
  });
}

/** A head: its id, for a collapsed region or a group a link to the view of its parts. */
function HeadText({matrix, head, marks, select}: {matrix: Matrix; head: MatrixHead; marks: boolean; select?: Select}): ReactNode {
  const id = <code>{head.id}</code>;
  const c = head.collapsed;
  const shown = select ? (
    <Pick select={select} pick={part(head.id, c?.members)}>
      {id}
    </Pick>
  ) : c ? (
    <a href={`#view-${viewKey(c.view)}`}>{id}</a>
  ) : (
    id
  );
  const inside = c
    ? `${c.members && c.members.length > 0 ? `${c.parts} parts` : `${c.parts} part(s) inside`}${c.findings.length > 0 ? `, ${c.findings.length} finding(s) inside` : ''}`
    : '';
  return (
    <>
      {shown}
      {c && (
        <>
          <br />
          <span className="sa-matrix__inside">{inside}</span>
        </>
      )}
      {marks && <Marks matrix={matrix} ns={head.findings} select={select} />}
    </>
  );
}

/**
 * A view of layout matrix (metaspec-scene/1 with `matrix`) as a table: the targets as columns, the
 * parts that link to one of them as rows, both grouped by block, the names of the links from a row
 * to a column in its cell; the headers stay in sight while the table scrolls. A finding is a
 * numbered mark in its cell or head that links to its row in the list of findings. The parts and
 * links in no row, column or cell are listed below the table, so the view hides nothing. With
 * `cells: count` each cell writes its count before the names and carries its shade, and the matrix
 * says its total below the table.
 */
export function MatrixTable({data, presentation, ...props}: {data: Scene; presentation?: Presentation} & SelectProps): ReactNode {
  const scene = data;
  const m = scene.matrix!;
  const select = selectMode(props);
  const cell = (caller: string, target: string) => m.cells.find((c) => c.caller === caller && c.target === target);
  let k = 0;
  return (
    <figure className="sa-graph sa-matrix" id={`view-${viewKey(scene.view.id)}`}>
      {m.targets.length === 0 ? (
        <p className="sa-matrix__empty">No part is a target in this view, so the matrix is empty; its parts and links are listed below.</p>
      ) : (
        // The frame scrolls both ways, so the heads stay in sight; it is always a focusable region.
        <div className="sa-table sa-matrix__frame" tabIndex={0} role="region" aria-label={`${scene.view.title}, matrix`}>
          <table className="sa-matrix__table">
            <caption>
              {`Rows: the parts that link to a target; columns: the targets; a cell: ${m.total !== undefined ? 'the number of the links from its row to its column, shaded by it, and their names' : 'the names of the links from its row to its column'}.`}
            </caption>
            <thead>
              <tr>
                <td className="sa-matrix__corner" rowSpan={2} />
                {runs(m.targets).map(([first, n]) => (
                  <th key={`${first.id}-run`} scope="colgroup" colSpan={n} className={`sa-matrix__block sa-c-${first.colour}`}>
                    {first.block_label}
                  </th>
                ))}
              </tr>
              <tr>
                {m.targets.map((t) => (
                  <th key={t.id} scope="col" className={`sa-matrix__head sa-c-${t.colour}${t.findings.length > 0 ? ' sa-matrix--marked' : ''}`} title={t.title}>
                    <HeadText matrix={m} head={t} marks select={select} />
                  </th>
                ))}
              </tr>
            </thead>
            {runs(m.callers).map(([first, n]) => {
              const rows = m.callers.slice(k, k + n);
              k += n;
              return (
                <tbody key={`${first.id}-run`}>
                  <tr>
                    <th scope="rowgroup" colSpan={m.targets.length + 1} className={`sa-matrix__block sa-c-${first.colour}`}>
                      {first.block_label}
                    </th>
                  </tr>
                  {rows.map((c) => (
                    <tr key={c.id}>
                      <th scope="row" className={`sa-matrix__head sa-c-${c.colour}${c.findings.length > 0 ? ' sa-matrix--marked' : ''}`} title={c.title}>
                        <HeadText matrix={m} head={c} marks select={select} />
                      </th>
                      {m.targets.map((t) => {
                        const x = cell(c.id, t.id);
                        if (!x) return <td key={t.id} />;
                        // `cells: count`: the shade in the class, the count before the names.
                        const counted = x.shade !== undefined && x.count !== undefined;
                        return (
                          <td
                            key={t.id}
                            className={`sa-matrix__cell${counted ? ` sa-matrix__shade-${x.shade}` : ''}${x.findings.length > 0 ? ' sa-matrix--marked' : ''}`}
                            title={x.links.join('\n')}
                          >
                            {counted && (
                              <>
                                <strong className="sa-matrix__count">{x.count}</strong>
                                <br />
                              </>
                            )}
                            {x.names.map((name, i) => (
                              <span key={name}>
                                {i > 0 && <br />}
                                {name}
                              </span>
                            ))}
                            <Marks matrix={m} ns={x.findings} select={select} />
                          </td>
                        );
                      })}
                    </tr>
                  ))}
                </tbody>
              );
            })}
          </table>
        </div>
      )}
      {m.total !== undefined && (
        <p className="sa-matrix__total">
          {`${m.total} ${m.total === 1 ? 'link' : 'links'} in total, in the cells and listed below; a collapsed region or group with links inside it counts them in its diagonal cell.`}
        </p>
      )}
      {m.parts.length > 0 && (
        <div className="sa-table">
          <table>
            <caption>Parts outside the matrix</caption>
            <thead>
              <tr>
                <th>Part</th>
                <th>Block</th>
                <th>Findings</th>
              </tr>
            </thead>
            <tbody>
              {m.parts.map((p) => (
                <tr key={p.id}>
                  <td title={p.title}>
                    <HeadText matrix={m} head={p} marks={false} select={select} />
                  </td>
                  <td>{p.block_label}</td>
                  <td>
                    <Marks matrix={m} ns={p.findings} select={select} />
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
      {m.links.length > 0 && (
        <div className="sa-table">
          <table>
            <caption>Links outside the matrix</caption>
            <thead>
              <tr>
                <th>Link</th>
                <th>From</th>
                <th>To</th>
                <th>Name</th>
                <th>Findings</th>
              </tr>
            </thead>
            <tbody>
              {m.links.map((l) => (
                <tr key={l.id}>
                  <td title={l.title}>
                    {select ? <Pick select={select} pick={link(l.id, l.links)}><code>{l.id}</code></Pick> : <code>{l.id}</code>}
                  </td>
                  <td>{l.from}</td>
                  <td>{l.to}</td>
                  <td>{l.label}</td>
                  <td>
                    <Marks matrix={m} ns={l.findings} select={select} />
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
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
