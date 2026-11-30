---
format: aep.planning-md/3
id: review-result:adversary-release-binaries-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:release-binaries
relations:
- reviews: story:release-binaries
revision: 1
---
# aep:adversary, pass 1, story:release-binaries


unit: story:release-binaries, uncommitted tree at <worktree> (branch release-binaries, base 33af574, my additions on top)
verdict: NEEDS-CHANGE
cases: executed 749→750 (nextest), 9→10 (scripts/*.test.sh), red 0 on this tree (both new cases are red on mutated copies)
origin: introduced 4 / pre-existing 1 / undecided 0
wrote-outside-worktree: 12 paths, all under the assigned scratch directory
needs-coordinator: none

**1. Diff stat**

```
 CHANGELOG.md                                       | 15 ++++++++
 Cargo.lock                                         |  1 +
 Cargo.toml                                         |  1 +
 README.md                                          | 25 +++++++++++++
 crates/metaspec-core/Cargo.toml                    |  5 +++
 crates/metaspec-core/src/lib.rs                    |  1 +
 crates/metaspec-core/src/pack.rs                   | 25 ++++++++++++-
 crates/metaspec-core/src/paths.rs                  |  8 +++++
 .../src/quality/spec/static_measures/ess_answer.rs | 40 ++++++++-------------
 crates/metaspec-core/src/tool.rs                   | 28 ++++++---------
 .../tests/cases/quality/spec_adversary.rs          | 41 ++++++++++++++++++++++
 design/metaspec.md                                 | 41 +++++++++++++++++++++-
```

Two paths in the tree are mine, and both are test files:
- `crates/metaspec-core/tests/cases/quality/spec_adversary.rs` (+41 lines)
- `scripts/release-adversary.test.sh` (new, untracked)

Every other path is the implementor's change, unchanged. No non-test path was touched.

**2. Cases added**

Both cases are green on this tree. They are red only on mutated copies in scratch, which shows guards the suite does not check.

- **`scripts/release-adversary.test.sh`** (the gate runs it through `check:scripts`, under 1 s). It does two things:
  - It takes the `run:` scripts of two steps out of `release.yml` and runs them:
    - The version step must refuse tag `9.9.9` and tag `0.2.0-rc1`, and must accept the workspace version and a branch run.
    - The SHA256SUMS step must refuse four archives, a sixth archive, and an archive of another version.
  - It checks these guards inside the job they belong to:
    - The top-level permissions are `contents: read`, there is exactly one `write`, and it is in `attach`.
    - The `if:` of `attach` needs `event_name == 'push'` and a tag ref.
    - The `pull_request` paths include `scripts/release.sh` and `scripts/ess-replay.rs`.
    - Build, smoke and archive all use the same `target/$TARGET/release/metaspec$EXE`.

  Results on mutated copies of `release.yml`:
  ```
  M0-unchanged          release.test.sh exit 0 | release-adversary.test.sh exit 0: ok
  M1-attach-any-event   release.test.sh exit 0 | release-adversary.test.sh exit 1: FAIL: attach: runs on 'startsWith(github.ref, 'refs/tags/')', not only on a push of a tag
  M2-workflow-write     release.test.sh exit 0 | release-adversary.test.sh exit 1: FAIL: permissions: the workflow grants '  contents: write', wanted '  contents: read'
  M3-no-tag-check       release.test.sh exit 0 | release-adversary.test.sh exit 1: FAIL: version: a tag 9.9.9 that is not the workspace version 0.2.0 builds
  M4-sums-any-count     release.test.sh exit 0 | release-adversary.test.sh exit 1: FAIL: sums: a sixth archive passes
  M5-pr-paths-dropped   release.test.sh exit 0 | release-adversary.test.sh exit 1: FAIL: pull_request: a change of scripts/release.sh does not run the workflow
  M6-pack-other-binary  release.test.sh exit 0 | release-adversary.test.sh exit 1: FAIL: build: archive packs another binary than "target/$TARGET/release/metaspec$EXE"
  M7-build-job-write    release.test.sh exit 0 | release-adversary.test.sh exit 1: FAIL: permissions: 'write' is granted more than once
  ```
  All 7 mutants pass `release.test.sh`. Its workflow section greps text, and none of its checks cover permissions, the tag check, the sums count or the event guard.

- **`spec_adversary.rs::adversary_release_binaries_ess_over_its_deadline_gets_sigterm_before_sigkill`** (1.1 s). A stand-in ess traps TERM and writes a mark. The test gives it a 1 s deadline and asserts that the mark was written. Run alone on this tree it passes. On a scratch copy with `group.rs:47` mutated (`terminate` sends SIGKILL), it fails, while the other 34 process and deadline tests all pass:
  ```
  FAIL [1.122s] cases::quality::spec_adversary::adversary_release_binaries_ess_over_its_deadline_gets_sigterm_before_sigkill
  panicked at crates/metaspec-core/tests/cases/quality/spec_adversary.rs:281:5:
  assertion `left == right` failed: ess over its deadline is asked to end with SIGTERM before it is killed
    left: None
   right: Some("term\n")
  Summary [5.714s] 35 tests run: 34 passed, 1 failed, 435 skipped
  ```

**3. Suite runs** (all after the cases existed)

- `SLOT_TIMEOUT=20m cargo nextest run --workspace --locked --no-fail-fast`: `750 tests run: 750 passed, 0 skipped` in 31.9 s, exit 0.
- Before count, same command with `-E 'not test(adversary_release_binaries_)'` (my case left out): `749 tests run: 749 passed, 1 skipped`.
- All `scripts/*.test.sh`, as `check:scripts` runs them: 10 scripts, all exit 0. `release.test.sh` takes 1 s, `release-adversary.test.sh` 0 s. Leaving my script out gives 9.
- `cargo fmt --all --check` passes, `cargo clippy -p metaspec-core --all-targets -D warnings` is clean, and `check-public.sh` reports 0 findings.

So the suite is green. The finding is not a red case on this tree but the guards the suite does not check, shown by the mutants above.

**4. Judgement findings** (they cover the working tree above)

| file:line | finding | verdict | origin | what reaches it |
|---|---|---|---|---|
| scripts/release.test.sh:127 | The workflow section cannot fail on the security and publication guards. 7 of 7 mutants pass (attach on any event, workflow-wide write, no tag check, no sums count, PR paths dropped, another binary packed). | NEEDS-CHANGE | introduced | Any later edit of `release.yml`. The gate's only guard of the workflow is this script. |
| .github/workflows/release.yml:243 | `gh release upload --clobber` silently replaces the binaries and SHA256SUMS of a release that is already published. Release builds are not shown to be byte-reproducible across runner images, so the checksums users recorded change. | NEEDS-CHANGE | introduced | "Re-run all jobs" on a finished tag run in the GitHub UI, or a tag deleted and pushed again. Possible fix: upload without `--clobber`, and on a re-run skip a name that already exists with the same digest and fail when the digest differs. |
| .github/workflows/release.yml:145 | The MSVC build links the C runtime dynamically: `rustc --print cfg --target x86_64-pc-windows-msvc` shows no `crt-static`, and there is no `.cargo/config.toml` or RUSTFLAGS that turns it on. So `metaspec.exe` needs `VCRUNTIME140.dll`. windows-2022 has Visual Studio installed, so the smoke step cannot catch this. It contradicts D322's "needs no file beside it". | NEEDS-CHANGE | introduced | Every user of the Windows zip on a machine without the VC++ redistributable. Fix: `-C target-feature=+crt-static` for that target. |
| .github/workflows/release.yml:7 | The Windows `cfg` paths have no guard between releases. `gate.yml` builds on Linux only, and `release.yml` runs on a PR only when the workflow or its two scripts change. A new `std::os::unix` use in a crate first fails when a version tag is pushed. | CONFIRMED | introduced | The next PR that touches Unix-only code. Fix: add `crates/**`, `Cargo.*` and `rust-toolchain.toml` to the PR paths, or run a Windows clippy in the gate. |
| crates/metaspec-core/src/pack.rs:1755 | On Windows, a tool path without an extension is checked as `with_extension("exe")`, but `std::process::Command` appends `.exe`. For `./tool/run.v2`, metaspec reports `tool_not_started` while `Command` would start `run.v2.exe`. | INFEASIBLE | introduced | Nothing found: no pack names a dotted tool. This was not run, because there is no Windows host. |
| crates/metaspec-core/src/group.rs:47 | No case told SIGTERM from SIGKILL at ess's deadline. The case is added above. | CONFIRMED | pre-existing | The base `ess_answer.rs::signal(group, SIGTERM)` had the same gap. The deadline is reached whenever `METASPEC_ESS_DEADLINE` or the 600 s default expires. |

**5. Attacked and not broken**

- **Script injection:** every `${{ github.* }}` that reaches a `run:` goes through `env:`. The only interpolations left are in `with:`, `name:` and `concurrency`.
- **Fork PRs:** the token is read-only, there are no secrets beyond `GITHUB_TOKEN`, and `persist-credentials: false` is set. Actions are pinned by SHA.
- **attach:** it is the only job with write, it is guarded by `event_name == 'push'`, and it never creates a release.
- **Tag pattern:** `[0-9]+.[0-9]+.[0-9]+` excludes `0.3.0-rc1` and `v0.3.0`. The version step refuses a tag other than the workspace version (driven by my case).
- **SHA256SUMS:** it covers exactly the 5 names, and the 4-, 6- and other-version cases fail.
- **Linux archive:** packed from the release binary, it has one top directory, `metaspec` at 0755, and `LICENSE` and `README.md` (`tar -tvzf`).
- **`pack check` without ess on PATH:** exits 1 (`blocks_refused … ess cannot be started`), so the smoke does not pass a missing ess. With real ess 0.99.14 it exits 0.
- **Smoke on Windows:** with a tool that cannot start (simulated by `chmod -x`), `pack check` gives warning `tool_not_started` and exits 0, so the Windows smoke passes as designed.
- **ess stand-in:** it refuses any argument list other than the compile call. It does not check its working directory; only the gate's tests cover that.
- **Unix process groups after the refactor:** all 34 deadline and kill tests pass, as does the SIGTERM case.
- **Home directory:** `paths::home()` with `HOME=""` gives None on Unix, the same as the base for both callers. On Windows it falls back to `USERPROFILE`.
- **CRLF:** `core.autocrlf false` is set in `--global` before checkout, and there is no `.gitattributes` that overrides it.

**6. Paths written outside the worktree**

All are under `<scratch>/rb/adversary/`:
- `cache/`, `emptybin/`, `harbor/`, `dist/`: probe fixtures and one packed archive
- `noess.out`, `realess.out`, `noexec.out`: `pack check` logs
- `mutants.sh`, `mut/`: the workflow mutants and their logs
- `scripts.sh`, `scripts.log`: one unused runner and its refused log
- `sigmut/`: a copy of the tree with `group.rs` mutated, including a 467 MB `sigmut/target/` build directory

In the worktree itself, `target/` holds the test and clippy builds.

**7. Findings**

```findings
[
{"file":"scripts/release.test.sh","line":127,"category":"mutant","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the workflow section greps text and stays green on 7 of 7 mutants of release.yml's guards (attach on any event, workflow-wide write, no tag-version check, no sums count, PR paths dropped, another binary packed); scripts/release-adversary.test.sh catches all 7"},
{"file":".github/workflows/release.yml","line":243,"category":"judgement","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"gh release upload --clobber silently replaces the assets and SHA256SUMS of an already published release on a full re-run or a re-pushed tag"},
{"file":".github/workflows/release.yml","line":145,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the x86_64-pc-windows-msvc build links the CRT dynamically (no crt-static), so metaspec.exe needs VCRUNTIME140.dll, contrary to D322, and the windows-2022 smoke cannot see it"},
{"file":".github/workflows/release.yml","line":7,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"no gate builds the Windows cfg paths between releases, so a Unix-only change first fails at a version tag push"},
{"file":"crates/metaspec-core/src/pack.rs","line":1755,"category":"contract-drift","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"the Windows executable() uses with_extension(\"exe\") where std::process::Command appends .exe, so a dotted tool name is reported tool_not_started though Command would start it; no pack is shown to use one"},
{"file":"crates/metaspec-core/src/group.rs","line":47,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"pre-existing","message":"no case told SIGTERM from SIGKILL at ess's deadline, so terminate() sending SIGKILL passed all 34 process tests; the added case catches it"}
]
```
