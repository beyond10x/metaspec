/**
 * Renders every component tag of every committed page of both fixture packs (their parts of the
 * one site fixtures/expected/site, written by `metaspec docs build`) with the data and
 * presentation the page's MDX hands it, and checks what each draws against that data.
 */
import {cleanup, fireEvent, render} from '@testing-library/react';
import {existsSync, readdirSync, readFileSync, statSync} from 'node:fs';
import {join, relative, resolve} from 'node:path';
import type {ComponentType} from 'react';
import {afterAll, afterEach, describe, expect, it} from 'vitest';
import * as ui from '../src/index.js';
import type {
  FindingsData,
  GraphSwitchData,
  KpiCatalogueData,
  LayerMapData,
  Presentation,
  RecordTableData,
  Scene,
  SceneBox,
  SceneEdge,
} from '../src/index.js';

const expected = resolve(process.cwd(), '../../fixtures/expected/site');
const packs = (JSON.parse(readFileSync(join(expected, 'index.json'), 'utf8')) as {packs: {pack: string}[]}).packs
  .map((p) => p.pack)
  .filter((n) => existsSync(join(expected, n, 'site.json')))
  .sort();
if (packs.length < 2) throw new Error(`fixtures/expected/site holds ${packs.length} packs; metaspec docs build writes them`);

function walk(dir: string): string[] {
  return readdirSync(dir).flatMap((n) => {
    const p = join(dir, n);
    return statSync(p).isDirectory() ? walk(p) : [p];
  });
}

interface Tag {
  name: string;
  data: unknown;
}

const TAG = /<([A-Z][A-Za-z]*) data=\{(?:page\.data\["([^"]+)"\]|page\.data\.tables\[(\d+)\]|(null))\} presentation=\{site\.presentation\} \/>/g;

function tags(mdx: string, page: {data: Record<string, unknown>}): Tag[] {
  return [...mdx.matchAll(TAG)].map((m) => ({
    name: m[1],
    data: m[2] !== undefined ? page.data[m[2]] : m[3] !== undefined ? (page.data.tables as unknown[])[Number(m[3])] : null,
  }));
}

afterEach(cleanup);

let regionsDrawn = 0;
let groupsDrawn = 0;
let matricesDrawn = 0;
let focusLinked = 0;

afterAll(() => {
  // The fixture site holds a matrix view in each pack, so the test of the tables checks something.
  expect(matricesDrawn).toBeGreaterThan(1);
  // The fixture site has focus pages, so the test of the boxes that open them checks something.
  expect(focusLinked).toBeGreaterThan(10);
  // The fixture site holds collapsed regions, so the test of their links checks something.
  expect(regionsDrawn).toBeGreaterThan(1);
  // The fixture site holds groups (the harbor view fleets), so the test of their boxes checks something.
  expect(groupsDrawn).toBeGreaterThan(2);
});

describe.each(packs)('pack %s', (pack) => {
  const root = join(expected, pack);
  const site = JSON.parse(readFileSync(join(root, 'site.json'), 'utf8')) as {
    presentation: Presentation;
    counts: Record<string, number>;
  };
  const docs = walk(join(root, 'docs')).filter((p) => p.endsWith('.mdx'));

  it('every page draws each of its components without an error', () => {
    let drawn = 0;
    for (const file of docs) {
      const id = relative(join(root, 'docs'), file).replace(/\.mdx$/, '');
      const page = JSON.parse(readFileSync(join(root, 'pages', `${id}.json`), 'utf8'));
      const mdx = readFileSync(file, 'utf8');
      const found = tags(mdx, page);
      expect(new Set(found.map((t) => t.name)), id).toEqual(new Set(page.components));
      for (const tag of found) {
        const Component = (ui as unknown as Record<string, ComponentType<{data: unknown; presentation: Presentation}>>)[tag.name];
        expect(Component, `${id}: ${tag.name}`).toBeTypeOf('function');
        if (tag.name !== 'ResultSections') expect(tag.data, `${id}: ${tag.name} has data`).toBeTruthy();
        const {container} = render(<Component data={tag.data} presentation={site.presentation} />);
        expect(container.innerHTML.length, `${id}: ${tag.name}`).toBeGreaterThan(0);
        expect(container.innerHTML, `${id}: ${tag.name}`).not.toContain('undefined');
        cleanup();
        drawn += 1;
      }
    }
    expect(drawn).toBeGreaterThan(5);
  });

  it('the layer map draws one card per block, each in its colour class', () => {
    const page = JSON.parse(readFileSync(join(root, 'pages/blocks/index.json'), 'utf8'));
    const map = page.data.map as LayerMapData;
    const {container} = render(<ui.LayerMap data={map} presentation={site.presentation} />);
    const cards = container.querySelectorAll('.sa-card');
    expect(cards.length).toBe(map.blocks.length);
    expect(cards.length).toBe(site.counts.blocks);
    for (const b of map.blocks) {
      const colour = site.presentation.blocks[b.name]?.colour ?? 'slate';
      expect(container.querySelector(`.sa-card.sa-c-${colour}`), b.name).not.toBeNull();
    }
    expect(container.querySelectorAll('.sa-map__edge').length).toBe(map.edges.length);
  });

  it('the KPI catalogue lists every KPI with an anchor', () => {
    const page = JSON.parse(readFileSync(join(root, 'pages/kpis.json'), 'utf8'));
    const data = page.data.catalogue as KpiCatalogueData;
    const {container} = render(<ui.KpiCatalogue data={data} presentation={site.presentation} />);
    expect(data.kpis.length).toBe(site.counts.kpis);
    for (const k of data.kpis) {
      expect(container.querySelector(`#kpi-${k.id}`), k.id).not.toBeNull();
    }
  });

  it('each drawing has its boxes, edges and finding marks, and each mark links to a finding row', () => {
    for (const file of walk(join(root, 'pages'))) {
      const page = JSON.parse(readFileSync(file, 'utf8'));
      const scenes = Object.entries(page.data).filter(([k]) => k.startsWith('scene-'));
      if (scenes.length === 0) continue;
      const findings = page.data.findings as FindingsData | undefined;
      const list = findings ? render(<ui.FindingsList data={findings} presentation={site.presentation} />).container : null;
      const drawings = scenes.flatMap(([key, value]) =>
        'views' in (value as object) ? (value as GraphSwitchData).views.map((s) => [key, s] as const) : [[key, value as Scene] as const],
      );
      for (const [key, scene] of drawings) {
        const {container} = render(<ui.GraphView data={scene} presentation={site.presentation} />);
        const where = `${relative(root, file)} ${key}`;
        if (scene.matrix) {
          // A matrix is a table: a column head per target, a row head per caller, a cell per
          // caller and target with its link names; every finding mark links to a finding row.
          const m = scene.matrix;
          expect(container.querySelector(`[id="view-${ui.viewKey(scene.view.id)}"]`), where).not.toBeNull();
          expect(container.querySelector('svg.sa-scene'), where).toBeNull();
          expect(container.querySelectorAll('th[scope="col"]').length, where).toBe(m.targets.length);
          expect(container.querySelectorAll('th[scope="row"]').length, where).toBe(m.callers.length);
          const cells = container.querySelectorAll('td.sa-matrix__cell');
          expect(cells.length, where).toBe(m.cells.length);
          m.cells.forEach((c, i) => {
            for (const name of c.names) expect(cells[i].textContent, `${where} ${c.caller} ${c.target}`).toContain(name);
            for (const n of c.findings) expect(cells[i].querySelector(`a[href="#finding-${n}"]`), `${where} ${n}`).not.toBeNull();
          });
          for (const l of m.links) expect(container.textContent, `${where} ${l.id}`).toContain(l.id);
          for (const a of container.querySelectorAll('a[href^="#finding-"]')) {
            const target = a.getAttribute('href')!.slice(1);
            expect(list?.querySelector(`#${target}`), `${where} ${target}`).not.toBeNull();
          }
          matricesDrawn += 1;
          continue;
        }
        expect(container.querySelectorAll('g.sa-scene__badge').length, where).toBe(scene.badges?.length ?? 0);
        expect(container.querySelectorAll('g.sa-scene__box--hub').length, where).toBe(scene.boxes.filter((b) => b.hub).length);
        expect(container.querySelector(`[id="view-${ui.viewKey(scene.view.id)}"]`), where).not.toBeNull();
        expect(container.querySelectorAll('g.sa-scene__box').length, where).toBe(scene.boxes.length);
        // A part's box opens its focus page; a collapsed region's or a group's box its view, a ghost nothing.
        scene.boxes.forEach((b, k) => {
          const link = container.querySelectorAll('g.sa-scene__box')[k].closest('a');
          if (b.collapsed) return;
          if (b.focus) {
            expect(link?.getAttribute('href'), `${where} ${b.id}`).toBe(b.focus);
            focusLinked += 1;
          } else {
            expect(link, `${where} ${b.id}`).toBeNull();
          }
        });
        expect(container.querySelectorAll('g.sa-scene__edge').length, where).toBe(scene.edges.length);
        const marks = container.querySelectorAll('a[href^="#finding-"]');
        expect(marks.length, where).toBe(scene.marks.length);
        for (const a of marks) {
          const target = a.getAttribute('href')!.slice(1);
          expect(list?.querySelector(`#${target}`), `${where} ${target}`).not.toBeNull();
        }
        expect(container.querySelector('svg.sa-scene')?.getAttribute('width'), where).toBe(String(scene.width));
      }
      cleanup();
    }
  });

  it('the box of a collapsed region links the view of its parts on the same page', () => {
    let regions = 0;
    for (const file of walk(join(root, 'pages'))) {
      const page = JSON.parse(readFileSync(file, 'utf8'));
      const scenes = Object.entries(page.data)
        .filter(([k]) => k.startsWith('scene-'))
        .flatMap(([, value]) => ('views' in (value as object) ? (value as GraphSwitchData).views : [value as Scene]));
      for (const scene of scenes) {
        const collapsed = scene.boxes.filter((b) => b.collapsed);
        const {container} = render(<ui.GraphView data={scene} presentation={site.presentation} />);
        const where = `${relative(root, file)} ${scene.view.id}`;
        expect(container.querySelectorAll('g.sa-scene__box--collapsed').length, where).toBe(collapsed.length);
        for (const b of collapsed) {
          const link = container.querySelector(`a[href="#view-${ui.viewKey(b.collapsed!.view)}"]`);
          expect(link, `${where} ${b.id}`).not.toBeNull();
          expect(link!.querySelector(`g.sa-scene__box[data-id="${b.id}"]`), `${where} ${b.id}`).not.toBeNull();
          expect(scenes.some((s) => s.view.id === b.collapsed!.view), `${where}: the page draws ${b.collapsed!.view}`).toBe(true);
          regions += 1;
        }
        cleanup();
      }
    }
    regionsDrawn += regions;
  });

  it('the box of a group names its parts and the drawing counts the groups', () => {
    let groups = 0;
    for (const file of walk(join(root, 'pages'))) {
      const page = JSON.parse(readFileSync(file, 'utf8'));
      const scenes = Object.entries(page.data)
        .filter(([k]) => k.startsWith('scene-'))
        .flatMap(([, value]) => ('views' in (value as object) ? (value as GraphSwitchData).views : [value as Scene]));
      for (const scene of scenes) {
        const grouped = scene.boxes.filter((b) => (b.collapsed?.members?.length ?? 0) > 0);
        if (grouped.length === 0) continue;
        const {container} = render(<ui.GraphView data={scene} presentation={site.presentation} />);
        const where = `${relative(root, file)} ${scene.view.id}`;
        const n = grouped.length;
        expect(container.querySelector('desc')!.textContent, where).toContain(n === 1 ? '1 group of parts' : `${n} groups of parts`);
        for (const b of grouped) {
          const box = container.querySelector(`g.sa-scene__box[data-id="${b.id}"]`);
          expect(box, `${where} ${b.id}`).not.toBeNull();
          const title = box!.querySelector('title')!.textContent ?? '';
          for (const m of b.collapsed!.members!) expect(title.split('\n'), `${where} ${b.id}`).toContain(m);
          expect(b.collapsed!.parts, `${where} ${b.id}`).toBe(b.collapsed!.members!.length);
          groups += 1;
        }
        cleanup();
      }
    }
    groupsDrawn += groups;
  });

  it('a view with hubs and its edges view are one drawing with a switch', () => {
    let switches = 0;
    let tagged = 0;
    for (const file of walk(join(root, 'pages'))) {
      const page = JSON.parse(readFileSync(file, 'utf8'));
      const mdx = join(root, 'docs', relative(join(root, 'pages'), file).replace(/\.json$/, '.mdx'));
      tagged += readFileSync(mdx, 'utf8').split('<GraphSwitch ').length - 1;
      for (const [key, value] of Object.entries(page.data)) {
        if (!key.startsWith('scene-') || !('views' in (value as object))) continue;
        const data = value as GraphSwitchData;
        const [hubs, edges] = data.views;
        const where = `${relative(root, file)} ${key}`;
        expect(edges.view.id, where).toBe(`${hubs.view.id}/edges`);
        const {container} = render(<ui.GraphSwitch data={data} presentation={site.presentation} />);
        const buttons = container.querySelectorAll('button');
        expect(buttons.length, where).toBe(2);
        expect(container.querySelector(`[id="view-${ui.viewKey(hubs.view.id)}"]`), where).not.toBeNull();
        expect(container.querySelector(`[id="view-${ui.viewKey(edges.view.id)}"]`), where).not.toBeNull();
        expect(container.querySelectorAll('g.sa-scene__badge').length, where).toBe(hubs.badges?.length ?? 0);
        expect(container.querySelectorAll('g.sa-scene__edge').length, where).toBe(hubs.edges.length);
        fireEvent.click(buttons[1]);
        expect(buttons[1].getAttribute('aria-pressed'), where).toBe('true');
        expect(container.querySelectorAll('g.sa-scene__badge').length, where).toBe(0);
        expect(container.querySelectorAll('g.sa-scene__edge').length, where).toBe(edges.edges.length);
        expect(edges.edges.length, where).toBe(hubs.edges.length + (hubs.badges?.length ?? 0));
        cleanup();
        switches += 1;
      }
    }
    expect(switches, pack).toBe(tagged);
  });

  it('a record table has one row per record', () => {
    for (const file of walk(join(root, 'pages'))) {
      const page = JSON.parse(readFileSync(file, 'utf8'));
      for (const table of (page.data.tables ?? []) as RecordTableData[]) {
        const {container} = render(<ui.RecordTable data={table} presentation={site.presentation} />);
        expect(container.querySelectorAll('tbody tr').length).toBe(table.rows.length);
        expect(container.querySelectorAll('thead th').length).toBe(table.columns.length);
        cleanup();
      }
    }
  });
});

describe('components know no pack', () => {
  it('a block missing from the presentation table is drawn in slate', () => {
    const presentation: Presentation = {blocks: {}, groups: [], icons: {}, vocabulary: {}};
    const {container} = render(
      <ui.BlockHeader
        data={{name: 'x', label: 'x', layer: null, layer_name: null, planned: true, counts: {}}}
        presentation={presentation}
      />,
    );
    expect(container.querySelector('.sa-c-slate')).not.toBeNull();
  });

  it('a finding of a rule the tool did not run reads "not run" in its gate cell', () => {
    const row = {n: 1, rule: 'r', gate: false, subject: 'document', message: 'm', drawn_in: []};
    const {container} = render(
      <ui.FindingsList data={{findings: [row, {...row, n: 2, not_run: true}], views: []}} />,
    );
    const cells = [...container.querySelectorAll('tbody tr')].map((tr) => tr.querySelectorAll('td')[2].textContent);
    expect(cells).toEqual(['not gated', 'not run']);
  });

  it('a finding with an outcome reads "unknown" or "excepted" in its gate cell (D616)', () => {
    const row = {n: 1, rule: 'r', gate: false, subject: 'document', message: 'm', drawn_in: []};
    const findings = [
      row,
      {...row, n: 2, outcome: 'unknown' as const},
      {...row, n: 3, outcome: 'excepted' as const},
      {...row, n: 4, not_run: true, outcome: 'unknown' as const},
      {...row, n: 5, not_run: true},
      {...row, n: 6, gate: true},
    ];
    const {container} = render(<ui.FindingsList data={{findings, views: []}} />);
    const cells = [...container.querySelectorAll('tbody tr')].map((tr) => tr.querySelectorAll('td')[2].textContent);
    expect(cells).toEqual(['not gated', 'unknown', 'excepted', 'unknown', 'not run', 'gate']);
  });

  it('a view id is an HTML id by its key: injective, no whitespace, plain ids unchanged', () => {
    expect(ui.viewKey('v/x-y_z/edges')).toBe('v/x-y_z/edges');
    expect(ui.viewKey('v/b=eu west')).toBe('v/b~3deu~20west');
    expect(ui.viewKey('v/b=a.b')).toBe('v/b~3da~2eb');
    expect(ui.viewKey('v/b~3d')).toBe('v/b~7e3d');
    expect(ui.viewKey('v/ü')).toBe('v/~c3~bc');
  });

  it('a cards scene draws its cards in bands, no edge, each region card a link to its view', () => {
    const box = (id: string, x: number, y: number, lines: string[], collapsed?: Scene['boxes'][number]['collapsed']) => ({
      id,
      label: id,
      lines,
      colour: 'slate',
      group: 'g',
      x,
      y,
      w: 140,
      h: 60,
      container: false,
      on_border: false,
      ghost: false,
      findings: [],
      title: id,
      ...(collapsed ? {collapsed} : {}),
    });
    const scene: Scene = {
      format: 'metaspec-scene/1',
      document: 'd/x.yaml',
      view: {id: 'v', title: 'Overview', layout: 'cards', implicit: false},
      width: 400,
      height: 220,
      rows: [
        {title: 'entries', y: 16, h: 88},
        {title: 'reached from an entry', y: 112, h: 88},
      ],
      boxes: [
        box('g', 20, 40, ['b']),
        box('p1', 20, 136, ['3 parts inside', 'north row', 'sequences: t1'], {
          parts: 3,
          view: 'v/p1',
          findings: [],
          summary: 'north row',
          sequences: ['t1'],
        }),
      ],
      edges: [],
      marks: [],
      legend: [],
    };
    const {container} = render(<ui.GraphView data={scene} />);
    expect(container.querySelector('desc')!.textContent).toContain('2 cards in 2 bands, no edges');
    expect(container.querySelectorAll('.sa-scene__band').length).toBe(2);
    expect(container.querySelectorAll('g.sa-scene__edge').length).toBe(0);
    const link = container.querySelector('a[href="#view-v/p1"]');
    expect(link).not.toBeNull();
    const lines = [...link!.querySelectorAll('text.sa-scene__line')].map((t) => t.textContent);
    expect(lines).toEqual(['3 parts inside', 'north row', 'sequences: t1']);
  });

  it('a sides drawing gives each box and edge its own HTML id, a part drawn on both sides too', () => {
    const box = (id: string, parent: string | undefined, y: number, extra: Partial<SceneBox> = {}): SceneBox => ({
      id, label: id, lines: [], colour: 'slate', group: 'g', parent, container: parent === undefined && id.startsWith('side:'),
      on_border: false, ghost: false, findings: [], title: id, x: 0, y, w: 80, h: 20, ...extra,
    });
    const edge = (id: string, from: string, to: string): SceneEdge => ({
      id, from, to, label: id, points: [[0, 0], [10, 10]], label_at: {x: 0, y: 0, w: 10, h: 10}, findings: [], title: id,
    });
    const scene: Scene = {
      format: 'metaspec-scene/1', document: 'd', view: {id: 'focus', title: 'b', layout: 'sides', implicit: false},
      width: 400, height: 200, rows: [],
      boxes: [
        box('side:callers:lamp', undefined, 0),
        box('group:i1:lamp', 'side:callers:lamp', 10, {members: ['w1', 'w3'], lines: ['w1', 'w3']}),
        box('side:callers:horn', undefined, 40),
        box('group:i1:horn', 'side:callers:horn', 50, {members: ['w2', 'w4'], lines: ['w2', 'w4']}),
        box('a', 'side:callers:horn', 70, {lines: ['kind: horn']}),
        box('side:callees:horn', undefined, 0),
        box('a', 'side:callees:horn', 10, {lines: ['kind: horn']}),
        box('b', undefined, 0, {lines: ['3 callers']}),
      ],
      edges: [
        edge('group:i1:lamp->b', 'group:i1:lamp', 'b'),
        edge('group:i1:horn->b', 'group:i1:horn', 'b'),
        edge('a->b', 'a', 'b'),
        edge('b->a', 'b', 'a'),
      ],
      marks: [], legend: [],
    };
    const {container} = render(<ui.GraphView data={scene} />);
    const ids = [...container.querySelectorAll('[id]')].map((e) => e.id);
    expect(new Set(ids).size).toBe(ids.length);
    const drawn = [...container.querySelectorAll('[data-id]')].map((e) => e.getAttribute('data-id'));
    expect(drawn.filter((d) => d === 'a')).toHaveLength(2);
    expect(drawn).toContain('group:i1:lamp');
    expect(drawn).toContain('group:i1:horn');
  });

  it('a result stub says that no result is committed', () => {
    const {container} = render(<ui.ResultSections data={null} />);
    expect(container.textContent).toContain('No run result');
  });
});
