---
format: aep.planning-md/3
id: story:release-binaries
kind: story
status: implemented
title: A release carries prebuilt binaries for Linux, macOS and Windows
scope:
- confidence: cited
  path: .cargo/config.toml
- confidence: cited
  path: .github/workflows/gate.yml
- confidence: cited
  path: .github/workflows/release.yml
- confidence: cited
  path: AGENTS.md
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: Cargo.lock
- confidence: cited
  path: Cargo.toml
- confidence: cited
  path: README.md
- confidence: cited
  path: Taskfile.yml
- confidence: cited
  path: crates
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: rust-toolchain.toml
- confidence: cited
  path: scripts/ess-replay.rs
- confidence: cited
  path: scripts/release-adversary.test.sh
- confidence: cited
  path: scripts/release.sh
- confidence: cited
  path: scripts/release.test.sh
revision: 8
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T21:13:17Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-29T21:13:17Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-30T06:54:33Z", actor: "human:operator", revision: 8, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# A release carries prebuilt binaries for Linux, macOS and Windows

## Context

metaspec 0.1.0 and 0.2.0 are published on GitHub with no binary attached: a user builds from
source with `cargo` and `task web:install web:build`. CI builds and tests on Linux x86_64 only
(`.github/workflows/gate.yml`). ess publishes `ess-<version>-<target>.tar.gz` for four targets and
a `SHA256SUMS` per release; metaspec's own CI downloads ess that way. The owner approved prebuilt
binaries for Linux, macOS and Windows on 2026-11-29 ("A", relayed in the coordinating session).

## Decisions (2026-11-29)

- D319: a release of metaspec attaches one archive per target: `x86_64-unknown-linux-gnu`,
  `aarch64-unknown-linux-gnu`, `x86_64-apple-darwin`, `aarch64-apple-darwin` (each
  `metaspec-<version>-<target>.tar.gz`) and `x86_64-pc-windows-msvc`
  (`metaspec-<version>-<target>.zip`), plus one `SHA256SUMS` over all of them, in the form ess
  uses. Each archive holds the `metaspec` binary (`metaspec.exe` on Windows), `LICENSE` and
  `README.md`.
- D320: the workflow `.github/workflows/release.yml` builds every target on a native runner (no
  cross-compiling toolchain), with the rustc of `rust-toolchain.toml`. A version tag push
  (`<major>.<minor>.<patch>`) builds and attaches to that tag's release; `workflow_dispatch`, and a pull
  request that changes `release.yml`, build and upload the archives as workflow artifacts only,
  attaching nothing. Attaching to
  an existing release (0.2.0) is a separate publication and is not done by this story.
- D321: each built binary runs a smoke step on its own runner: `metaspec --version` names the tag's
  version, and `metaspec pack check` on a fixture pack exits 0. The full test suite stays on Linux
  in `gate.yml`; code that is Unix-only (process groups, signals) builds on Windows behind `cfg`,
  with a Windows path that keeps the same contract where it is reachable.
- D322: the binary is self-contained for what it embeds today (schemas, catalogues). Whether a
  docs build needs the web assets beside the binary is established while scoping; if it does,
  the archive carries them and the README says where they go.

## Scope

`.github/workflows/release.yml` (new), `Cargo.toml` (release profile, if needed), the crates where
Unix-only code needs a `cfg` path, `README.md` (install from a release), `design/metaspec.md`,
`CHANGELOG.md`.

## Acceptance

- The run of `release.yml` on the batch pull request ends green on all 5 targets, and its
  artifacts are the 5 archives and `SHA256SUMS`; `sha256sum -c SHA256SUMS` passes on the
  downloaded artifacts.
- Each target's smoke step logs `metaspec --version` with the workspace version and `pack check`
  exit 0 on a fixture pack.
- The Linux x86_64 archive, unpacked on this host, runs `metaspec --version` and `metaspec pack
  check` on a fixture pack with exit 0.
- `gate.yml` and the local gate are unchanged in what they run and stay green.

## Decisions in delivery (2026-11-29)

- D335: one ess stand-in (`scripts/ess-replay.rs`) replays a compile answer the real ess recorded
  in a Linux job, on all five runners, since ess publishes no Windows binary; the real ess stays
  covered by `gate.yml`.
- D336: `attach` uploads with the workflow's own token and never
  creates a release; a tag without a release fails with a line saying so.
- D337: no file is needed beside the binary; turning a docs build into HTML needs a source
  checkout's `web/` and npm, as the README says.
- D338: on Windows a child runs in a job object that ends with it; a tool counts as a program as
  `.exe`, `.com`, `.bat` or `.cmd`; the home directory falls back to `USERPROFILE`.
- D371: `scripts/release-adversary.test.sh` guards the workflow: one write permission, in `attach`,
  on a pushed tag only; the tag equals the workspace version; the sums cover exactly the five archives.
- D372: `attach` uploads without `--clobber`: an asset already on the release with the same digest is
  skipped, one with another digest fails the job.
- D373: the Windows binary links the C runtime statically, and its smoke fails on a VCRUNTIME import.
- D374: `rust-toolchain.toml` names the Windows target and `task check` runs clippy for it, so the
  Windows code paths are checked on every change, locally and on the forge.
- D375: on Windows a tool name without a program extension is checked with `.exe` appended, as
  `std::process::Command` starts it.
