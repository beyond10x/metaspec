// ui-pack-files.mjs: the paths of the files of one package in the output of
// `npm pack --dry-run --json`, one per line. npm 10 writes a list with one entry per package,
// npm 11 and later an object keyed by the package name; both are read. Any other shape exits 1
// with a message. Used by check-ui-package.sh; tested by check-ui-package.test.sh.
//
//   node scripts/ui-pack-files.mjs <pack.json>

import {readFileSync} from 'node:fs';

function fail(message) {
  process.stderr.write(`ui-pack-files: ${message}\n`);
  process.exit(1);
}

const file = process.argv[2];
if (!file) fail('usage: node scripts/ui-pack-files.mjs <pack.json>');

let json;
try {
  json = JSON.parse(readFileSync(file, 'utf8'));
} catch (e) {
  fail(`${file} is not JSON: ${e.message}`);
}

const entries = Array.isArray(json) ? json : json !== null && typeof json === 'object' ? Object.values(json) : [];
if (entries.length !== 1) fail(`${file} names ${entries.length} packages, wanted 1 (npm pack --json of one package)`);
const files = entries[0]?.files;
if (!Array.isArray(files)) fail(`${file} has no list of files`);
for (const f of files) {
  if (typeof f?.path !== 'string') fail(`${file} has a file without a path`);
  process.stdout.write(`${f.path}\n`);
}
