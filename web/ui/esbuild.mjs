// Bundles the web component <metaspec-graph> (src/element.tsx) with React and its style sheets
// into one file, dist/element.js, that a page loads with no bundler of its own. A style sheet
// imported with `?raw` is its text, as vitest reads it. Run by `npm run build` after tsc.
import {build} from 'esbuild';
import {dirname, resolve} from 'node:path';
import {fileURLToPath} from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));

/** `import css from './x.css?raw'`: the text of the file. */
const raw = {
  name: 'raw',
  setup(b) {
    b.onResolve({filter: /\?raw$/}, (args) => ({path: resolve(args.resolveDir, args.path.slice(0, -'?raw'.length)), namespace: 'raw'}));
    b.onLoad({filter: /.*/, namespace: 'raw'}, async (args) => {
      const {readFile} = await import('node:fs/promises');
      return {contents: await readFile(args.path, 'utf8'), loader: 'text'};
    });
  },
};

await build({
  absWorkingDir: here,
  entryPoints: ['src/element.tsx'],
  outfile: 'dist/element.js',
  bundle: true,
  format: 'esm',
  platform: 'browser',
  target: 'es2022',
  minify: true,
  legalComments: 'eof',
  define: {'process.env.NODE_ENV': '"production"'},
  plugins: [raw],
  logLevel: 'warning',
});
