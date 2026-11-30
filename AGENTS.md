# metaspec: rules for agent sessions

Read `design/metaspec.md` first. The rules of the folder above this repository apply; these add to
them.

## What this repository is

The user interface (docs site and studio) of every specification pack, the top-level application
over all of them. A pack is another repository. metaspec knows the packs; a pack knows nothing of
metaspec. metaspec describes a pack in a manifest of its own: `packs/<name>.yaml` for a public pack
it knows (agenticspec, cloudspec, orgspec), a file given at run time for any
other.

## Rules

- **metaspec knows the packs; a pack knows nothing of metaspec.** No file, format, command or
  word of metaspec is asked of a pack. A pack's manifest and the adapters of its tool live in
  metaspec (`packs/`), or, for a private pack, outside this repository. metaspec runs a pack's
  tool as the pack ships it and maps its own answer with the manifest's adapter. Owner's order,
  2026-11-28.
- **No feature for one pack only.** Whatever metaspec can do with one pack it must do with every
  pack it knows: a feature that one pack's tool supports is offered for every pack through the
  manifest's adapter, and what a pack lacks for it is listed per pack in "Gaps per pack" of
  `design/metaspec.md`. Owner's order, 2026-11-28.

- **No pack vocabulary in the code.** No block name, link name, rule id, KPI id, layer name or
  colour of any pack under `crates/` or `web/`. What a pack calls its things comes from its
  manifest (`packs/`, `fixtures/manifests/`, or a file given at run time) and its tool at run
  time; the manifests are not code. A change that needs such a word in the code is a gap of the
  manifest or of a neutral format: change the format in `design/metaspec.md` and `schema/`.
- **metaspec implements no rule of a pack.** A finding, a KPI value and a refusal come from the
  pack's tool. metaspec draws them.
- **Two fixture packs.** Every test of the generator, the layout and the components runs on both
  packs under `fixtures/packs/`. Both are invented. Their manifests are
  `fixtures/manifests/<name>.yaml`; a fixture pack directory holds nothing of metaspec, and its
  tool answers in a format of its own (`scripts/check-pack-dirs.sh`).
- **This repository is public.** No content of a real pack (no block, document, finding or other
  file of it), no company, product, person or host name, no path of a home directory. Two
  exceptions, both for public packs only: their manifests under `packs/`, and the recorded
  answers of their tools under `fixtures/answers/<pack>/`, for inputs this repository invents
  (`scripts/record-answers.sh`). A private pack is
  loaded from its own checkout at run time with a manifest given by its path, and nothing of it
  is written here: no manifest, no fixture, no screenshot, no baseline, no test name.
- A session that has read a private pack sets `METASPEC_DENYLIST` to that organization's deny
  list and runs `scripts/check-public.sh` before it reports. The deny list is a file outside
  this repository; it is never committed here and no digest of it is published.
- **A format has a version and a schema.** A change that an older reader cannot read is a new
  version.
- The studio's nouns are modelled in ESS (`spec/`) before a server route or a screen is written.
- The test budget of the folder above applies to every runner here: a test is killed at 60 s,
  the test step ends within 120 s, tests draw from fixtures and start no server per test.
- No Python. Tools are Rust or POSIX sh.

## No private target/ on this disk

The machine operator's order of 2026-11-30, passed on from the machine's owner.

- A build of another commit (a base to compare with, a mutant, a comparison run) runs in a
  managed worktree of this repository, `worktree create --base <sha> --id <id>`, and is built
  through slot on the repository's build node, like every other build.
- Only the binary the comparison needs is copied into the session's scratch directory. No copy of
  the sources with a `target/` of its own lies under scratch.
- When the comparison is done, `worktree discard-cache <id>` drops that tree's build cache.

## Delivery

- The remote is `github.com/beyond10x/metaspec`. Only the organization's bot writes a ref, and
  every commit has the bot as author and committer. Commit with
  `b10x-gates bot -- commit -F <file>`, push with `b10x-gates bot -- push`, open a pull request
  with `b10x-gates gh -- pr create`.
- `.github/workflows/shared-gates.yml` runs the organization's source gates, pinned by commit.
  `main` requires its check `common / Security and privacy`.
- `task check` is the gate: `check:public` (`scripts/check-public.sh`: home paths, e-mail
  addresses, IP addresses, and the terms of the deny list `METASPEC_DENYLIST` names, in file
  contents and file names; without `METASPEC_DENYLIST`, as in CI and on a build node, it skips
  the deny check and says so), script tests, `ess specify validate` of the fixture packs' blocks
  and `scripts/check-pack-dirs.sh` (no fixture pack holds anything of metaspec), `check:spec`
  (`scripts/check-spec-conform.sh`: metaspec's own ESS specification `spec/`, validated with
  `--strict-requires` by the ess release `spec/ess-inputs.yaml` pins (0.99.11, resolved from
  inside `spec/`), then its conformance suite on the interpreted target, synthesized once per
  digest of its sources under `target/spec-conform/`; the scenarios that fail because the
  synthesized scenario is wrong are listed in `spec/known-failing.txt`), `cargo fmt` and
  clippy with `-D warnings`, clippy for `x86_64-pc-windows-msvc` too (the target
  `rust-toolchain.toml` names; no link), the tests under cargo-nextest (a test is killed at
  60 s, the step fails over 120 s; `.config/nextest.toml`), `check:docs` (`metaspec docs
  build --pack fixtures/manifests/<pack>.yaml=fixtures/packs/<pack>` for both fixture packs,
  each with its recorded search result `--result fixtures/expected/search/<pack>.json`, `--check` against the
  one committed site `fixtures/expected/site`, which holds those results; every build that
  compares itself with that site passes them), `check:web` (tsc of `web/ui` and `web/docusaurus`, vitest of
  `web/ui` on the committed pages of both fixture packs, and `scripts/check-ui-package.sh`, the
  published package as a consumer gets it; needs `task web:install`), and
  `scripts/check-vocabulary.sh` on the fixture packs (it searches `crates/`, `web/src` and
  `web/*/src`, not the manifests). A command of the gate that is no cargo call starts with
  `{{.SLOT}}`, which is `slot` where slot is installed and empty in CI.
- `task ux` (`scripts/ux.sh`) is the UX lane, outside `task check`: it builds the one site of both
  fixture packs and runs the Playwright and axe-core gates (`/` and every page, both themes, no
  serious or critical violation at 1440x900; at 1440x900 and 1280x800 no sideways scroll, the
  navbar title metaspec and one navbar item per pack, every component of the page visible, `/`
  lists every pack; a test is killed at 60 s, the run at 120 s, the gates step stays under 60 s).
  axe runs once per page and theme, in the page (`setLegacyMode`): the default mode opens a blank
  page per call, and four calls per page cost the step 100 s on a loaded host. Run it after a
  change under `web/` or of the generated pages.
- `web/` is one npm workspace (`ui`, `docusaurus`, `site`). One package is published:
  `@beyond10x/metaspec-ui` (`web/ui`, the components and the web component `<metaspec-graph>`),
  on npm by `.github/workflows/publish-ui.yml`. A pull request runs `npm publish --dry-run` with
  no token; the real publish runs only on a version tag, in the protected environment `npm`, and
  only while the repository variable `METASPEC_UI_PUBLISH` is `yes`. The variable, the environment
  and its secret `NPM_TOKEN` are the owner's settings (`web/ui/README.md`, "Publishing"); until
  the owner sets them, a version tag publishes nothing. Never set them, push a tag or publish. Its version is the workspace version of `Cargo.toml`, and the
  other two pin it exactly (`scripts/ui-version.sh check`, `sync` rewrites them). `docusaurus`
  and `site` are private and never published. `@beyond10x/docs-system` is a git dependency of the workspace root, pinned at the
  commit agenticspec uses; `.npmrc` allows git for the root only. `npm ci` runs without slot;
  builds and tests run through it.
- One site, titled metaspec, holds every pack, each under `/<pack>` with its own navbar item and
  sidebar. It is built from here, never from a pack: `metaspec docs build --pack
  <NAME|FILE>=<dir> [--pack ...] --out <dir>` (or `[NAME | --manifest <file>] --pack <dir>` for
  one pack) and a site shell over the output (`web/site` with `METASPEC_SITE_OUT`). A pack
  carries no site shell, no dependency on these packages and no task of metaspec.
- `.github/workflows/gate.yml` runs `task check` (job `gate`) with the toolchain
  `rust-toolchain.toml` names, `ess` 0.99.2 and cargo-nextest 0.9.143. A pull request that
  changes only planning or prose files passes it without `task check`; the path list is
  `scripts/planning-only.sh`, and `scripts/planning-only.test.sh` holds both sides of it.
- `scripts/acceptance.sh <orgspec-dir> <agenticspec-dir> <cloudspec-dir>` is the acceptance of a
  wave: no pack directory given holds a manifest of metaspec (`scripts/check-pack-dirs.sh`);
  `metaspec pack check` on both fixture packs and the three real packs (manifests from `packs/`
  by name), with the counts compared to what each pack's own tooling prints; `metaspec render`
  of every pack (pages = documents) with the tools trusted in a state directory of the run, and
  for every broken design and example of orgspec and every architecture and broken architecture
  of cloudspec the rule ids of the page equal to the pack's own check (`orgspec check --json`;
  `cloudspec check --json --batch --binding-beside`, as `packs/cloudspec.yaml` runs it, each
  architecture with the binding beside it, the rules it did not run, `not_run`, counted among
  the rule ids) and every finding about a part or link marked; then the vocabulary
  check with all five packs; `metaspec docs build` of all five packs (block pages, KPI rows and
  document pages equal the counts of `pack check`; each fixture site equal to the committed
  one), the site of the three real packs through `web/site`, and the agenticspec parity summary
  (`scripts/parity.sh <agenticspec-dir> [<manifest>]`). Then the row files
  `scripts/acceptance.d/*.sh`; for cloudspec's companions
  (`scripts/acceptance.d/cloudspec-check-companions.sh`): the broken architectures valid on
  their page equal, by name, those cloudspec answers valid with their bindings; each broken
  architecture with a binding beside it is not valid; each broken load profile
  (`architectures/broken/*.load.yaml`) is refused by `metaspec score`, against the architecture
  its summary names, with cloudspec's rules; and the score of every valid architecture lists
  each rule not run as a finding that does not gate. It is not part of `task check` and not
  run in CI.
- Tests read `fixtures/expected/<pack>.json` for what a fixture pack must count, so no test
  names a word of a pack. The compiled model of a fixture's blocks is made once per digest of
  its sources under the target directory (`tests/cases/common.rs`).
- The scenes and pages of the fixture packs are committed under `fixtures/expected/<pack>/`, the
  one docs site of both under `fixtures/expected/site/`, and compared byte for byte. A change of the layout or the page rewrites them with
  `METASPEC_BLESS=1 cargo nextest run`; the diff of those files is part of the review.
- A test or script that runs a pack's tool trusts it in a state directory of its own
  (`XDG_STATE_HOME`), never in the user's.

## Open decisions

The open questions Q1 to Q8 are at the end of `design/metaspec.md`, each with the default the
design takes.
