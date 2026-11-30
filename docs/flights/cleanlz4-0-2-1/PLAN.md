# cleanlz4 build plan

Derived from docs/SPEC.md v0.4 on 2026-11-30. SPEC.md wins over this file.

## Decisions

- Phases → SPEC §8's four phases of the 0.2.1 flight (0 to 3), in order, none merged. Nothing built in 0.1.0 or 0.2.0 is rebuilt.
- Parallel streams → none; the plan is fully serial. The corpora and the generated conformance corpus are untracked, so a stream worktree could not verify, and seventeen small tasks gain nothing from a wave.
- Flight slug → `cleanlz4-0-2-1`, as SPEC's header names it. `docs/flights/cleanlz4/` and `docs/flights/cleanlz4-0-2-0/` are taken.
- `baseBranch` → `main`, the branch the plan is committed on; `branchPrefix` → `build/`.
- Task ids → restart at P0-01. "0.2.0's P2-01" names a task of `docs/flights/cleanlz4-0-2-0/PLAN.md`; "0.1.0's P2-12" one of `docs/flights/cleanlz4/PLAN.md`.
- Result file names → every `TASK` is `0.2.1-<task id>` (SPEC §5.4). This flight writes exactly four: `conformance-0.2.1-P0-03.json`, `malformed-0.2.1-P1-01.json`, `conformance-0.2.1-P2-01.json` and `malformed-0.2.1-P2-02.json`. None exists today.
- Showing that a runner refuses (P1-01) → the malformed runner is run twice with `TASK=0.2.1-P1-01`: the first run writes a real result file, which is committed as evidence, and the second must be refused. Probing with an earlier flight's `TASK` would break SPEC's "every `TASK` … is `0.2.1-<task-id>`", and probing with P0-03's file would make P1-01 depend on P0-03.
- Lockdown → P0-03, as SPEC and `docs/cleanroom.json` say. No task, before or after it, downloads anything.
- Phase 0 has a fourth task → SPEC lists three; P0-04 is the phase-end task every phase needs (push, manual check). The lockdown task is still P0-03.
- Decoder freeze (SPEC §8: "The planner makes this a constraint rule") → a line pattern cannot see a diff, so the rule is a `verify` command: `git diff --stat --exit-code v0.2.0 HEAD -- crates/cleanlz4/src/`. It compares two commits and not the working tree, so a reviewer's mutant under `crates/cleanlz4/src/` is not "killed" by it. Tag `v0.2.0` exists and the command exits 0 on the base commit. CLAUDE.md states the rule as the first constraint of this flight.
- §5.3 similarity pairs → all six, in two groups. Kūkulu 0.9.1 takes a `group` on each pair and wants one negative, one positive and at least one test per group: `rust-vs-c` holds `independent-vs-c`, `derived-vs-c` and `subject-vs-c`; `rust-vs-rust` holds `rust-independent-vs-indep`, `rust-derived-vs-indep` and `subject-vs-indep`. The dry run loaded the config. Without `group` the six pairs are refused as in 0.2.0. See Spec issues, first entry.
- §9 Q1, Q2, Q3 → resolved in SPEC; no task.
- §9 Q4 → resolved by the groups above: each test pair is placed against its own group's controls, which is the reading SPEC §5.3 asks for. No spike. P3-03 carries the note for the summarizer.
- `policies` → `{ "finalize": "draft" }` and nothing else, as SPEC's 0.4 change list says.
- §5.1 tunables → one new key, `test.hang_seconds`, default 10, ⚠️ ASSUMPTION (SPEC §8 Phase 1). P1-03 adds it, P1-04 measures it. No other key changes. `testdata/config.json` cannot carry the mark, so `docs/DESIGN.md` does.
- `test.hang_seconds` in a crate with no dependencies → the test in `crates/cleanlz4/tests/block.rs` reads the key from `testdata/config.json` with `std` only (find the key, read the digits). `crates/cleanlz4` may not use the oracle crate or a JSON crate. A test in `crates/oracle/tests/config.rs` holds that this plain reading and the parsed config agree.
- Tuning criterion for `test.hang_seconds` → keep 10 when the slowest healthy decode, measured alone and while the whole suite runs, takes at most a tenth of the limit and the mutant fails by assertion; raise to 30 when it takes more; never lower (SPEC's default is the floor). P1-04 has the figures.
- Zero-offset test name → `offset_zero_in_the_first_match_is_the_zero_offset_error`, so the filter `offset_zero_in_the_first_match` selects it alone. Every other zero-offset test spins forever under the mutant (see Spec issues).
- The mutation command → `cargo test --workspace -- {filter}`, with a 15-minute timeout. Kūkulu 0.9.1 refuses `{filter}` before `--`, which is the form SPEC §7 writes.
- The no-overwrite writer → `write_result_in(dir, name, value)` opens with `create_new`, and `write_result` calls it with `testdata/results/`. The four runners already exit 1 with the error text, so they do not change. The real-directory wrapper is tested with the name `divergences`, which exists there as a directory: no version of the writer, broken or mutated, can write through that name, so the test can damage no result.
- The strict corpus check → one helper in `crates/oracle/tests/manifest.rs` used by the lenient test, the `#[ignore]` strict test and five scratch-directory tests of its failure paths. The real corpora are never moved to show a failure.
- `CLAUDE.md`'s Commands line for the strict check → written by this plan, because CLAUDE.md is the planner's file. P1-02 confirms the line and adds the test it names.
- "Docs agree with the code" → the `xxh32.rs` row of CLAUDE.md already says `core`, `std`; a new rule (`xxh32-imports-no-crate-module`) and a test hold code and row together. `README.md`'s Attestation section, which the owner wrote after SPEC 0.4, keeps its published-copy text and gains the archived paths.
- Fuzz smoke → a crash or a divergence in `make fuzz-smoke` blocks P2-03 and changes no code: this flight has no triage task. The command exits zero even with a crash, so the task reads the five final lines.
- Fuzz build → checked offline in P0-02 (SPEC) and again before the smoke run in P2-03, both through `kukulu_verify` with its 30-minute timeout.
- Done checklist items "every §7 command exits zero" and "the fuzz campaign has run" → `docs/EVIDENCE.md` says `make fuzz-run` and `make bench` stand on 0.2.0's runs, with the decoder-freeze command as the reason they still apply.
- CHANGELOG date → the UTC date of P3-01's commit (`date -u +%F`). `crates/oracle/tests/release.rs` already holds "the crate versions match it".
- Phase 3 order → the CHANGELOG entry and versions first (P3-01), then the evidence refresh (P3-02). Similarity, attestation and `SUMMARY.md` are the summarize stage's and have no task.
- Review rounds → the defaults (3 non-converging, 6 hard).
- New constraint rules → `xxh32-imports-no-crate-module`, `results-writer-never-truncates` (from P1-01), `no-hardcoded-hang-seconds`, `no-literal-durations-in-decoder-tests` and `no-unarchived-attestation-path`. `single-magic-classifier` loses its `from`: it has held since 0.2.0. Twenty-four rules in all.

## Conventions

- Commit template: `CLAUDE.md` `## Commit template`, title `<ID>: <title>`, written to a file and committed with `git commit -F <file>`.
- Every task's verification includes `kukulu_verify`. Shared protocols are in `CLAUDE.md` `## Task protocols`; a task names the ones it follows.
- Spec documents are cited as "Block format, <section>", "Frame format, <section>" and "xxHash spec, <section>"; SPEC sections as "SPEC §n".
- "The invariants" in a task means the `## Constraints` section of `CLAUDE.md` and the constraint lines of its `## Flight cleanlz4-0-2-1 notes`, which bind every file the task touches. The first of them: nothing under `crates/cleanlz4/src/` is changed by any commit.
- A file name without a version, such as `conformance-P2-01.json`, is an earlier flight's.

## Phase 0 — Baseline and lockdown

### P0-01: Confirm the corpora, the tool versions and the 0.2.0 decoder

**Goal:** Prove the inputs of 0.2.0 are the ones on disk: the two corpora, the `lz4` program and binding versions, and a decoder identical to tag `v0.2.0`.

**Files touched:** none

**Design constraints:**

- SPEC §5.2 (last paragraph), §8 Phase 0 (P0-01), §8 preamble ("This flight changes nothing under `crates/cleanlz4/src/`"), Operator notes ("This flight must run with the same versions. A mismatch blocks Phase 0."). Follow the check-only protocol and the clean-room protocol in CLAUDE.md.
- This flight downloads nothing. No `curl`, `wget`, `cargo fetch`, `cargo update` or `make manifest-corpora`, in this task or any other.
- Check 1, the corpora are present: `ls testdata/corpora/cantrbry | wc -l` and `ls testdata/corpora/silesia | wc -l` both print a number above zero (0.2.0 saw 11 and 12). Do this first: the test in check 2 passes with a notice when `testdata/corpora/` is absent.
- Check 2, the corpora match: `cargo test -p oracle --test manifest -- --nocapture` passes its three tests and does not print `testdata/corpora/ absent`.
- Check 3, the tool versions match `testdata/MANIFEST.json` `tools`. Run `lz4 -V 2>&1 | head -n 1`, then `node -e 'const m=require("./testdata/MANIFEST.json").tools;const l=require("fs").readFileSync("Cargo.lock","utf8").split("\n");const i=l.indexOf("name = \""+m.oracle_binding.crate+"\"");console.log(m.lz4_cli);console.log(m.oracle_binding.version+" | "+l[i+1])'`. The first line node prints must equal the `lz4 -V` line, and the version before the bar must equal the version in the `Cargo.lock` line after it. 0.1.0 recorded `*** LZ4 command line interface 64-bits v1.9.4, by Yann Collet ***` and `1.11.1+lz4-1.10.0`. The manifest's `rustc`, `cargo` and `cargo_fuzz` lines may differ from the installed tools: quote them in the log and go on.
- Check 4, the decoder is 0.2.0's: `git diff --stat --exit-code v0.2.0 HEAD -- crates/cleanlz4/src/` prints nothing and exits 0. `kukulu_verify` runs this command on every task. If git answers that `v0.2.0` is an unknown revision, block naming the missing tag.
- A failed check blocks: call `kukulu_task_block` naming the check, the expected value and the observed one. Repair nothing, and never move, rename or delete anything under `testdata/corpora/` (SPEC §5.2: the owner restores the corpora by hand and records an intervention).

**Acceptance tests:** the existing `crates/oracle/tests/manifest.rs` tests `manifest_lists_both_corpora_with_hashes`, `manifest_records_tool_versions` and `corpus_files_on_disk_match_manifest` pass with the corpora present. No new test.

**Out of scope:** any file change; `make corpus` (P0-03); `make check` (P0-02); the strict corpus test (P1-02).

**Verification:** the four checks in the foreground, then `kukulu_verify` with no files. The log entry quotes the two file counts, the `lz4 -V` line, the binding version and that check 4 printed nothing.

**Depends on:** none

### P0-02: Confirm make check and the offline fuzz build

**Goal:** Prove the 0.2.0 code is green on the base commit and that the five fuzz targets still build offline.

**Files touched:** none

**Design constraints:**

- SPEC §8 Phase 0 (P0-02: "`make check` is green, `node scripts/verify-spec-sources.mjs` passes, and `cargo +nightly fuzz build` succeeds offline"), §7. Follow the check-only protocol in CLAUDE.md.
- Step 1: call `kukulu_verify` with `fuzz/Cargo.toml` as the one file. It runs every command of `make check` under its own timeout, which also warms the build, and then `cargo +nightly fuzz build` under a 30-minute timeout. Cargo is offline (`.cargo/config.toml`).
- Step 2: `make check` in the foreground with the shell timeout at ten minutes (one to two minutes once built). It runs fmt, clippy, the tests, the guard self-test, both deps scripts and both spec-source scripts, and must exit 0. Its output has the lines `guard self-test: ok (<n> cases)` and `spec sources: ok (3 files)`.
- `cargo test --workspace` reads files under `testdata/conformance/`. If tests fail only because those files are missing, run `make corpus` once (about two minutes), confirm `git status --short testdata/MANIFEST.json` prints nothing, run step 2 again, and say so in the log.
- If the fuzz build fails because a crate is not in the local cache, block naming the crate. Never go online.
- Any other failure blocks with the failing output. Fix nothing in this task.

**Acceptance tests:** none new; the whole existing suite passes inside `make check`.

**Out of scope:** any file change; fixing a red check; `make fuzz-smoke` (P2-03).

**Verification:** as above. The log entry quotes `guard self-test: ok (<n> cases)`, `spec sources: ok (3 files)`, and the fuzz build's result from `kukulu_verify`.

**Depends on:** none

### P0-03: Regenerate the corpus, record the baseline conformance run and lock down

**Goal:** Regenerate the conformance corpus, show it is 0.2.0's byte for byte, and commit 2349 of 2349 as this flight's baseline; this is the lockdown task.

**Files touched:** `testdata/results/conformance-0.2.1-P0-03.json`, `docs/EVIDENCE.md`

**Design constraints:**

- SPEC §8 Phase 0 (P0-03), §5.2, §3.6, §5.4 ("Task ids in result files": the `TASK` is `0.2.1-P0-03`). Follow the results protocol in CLAUDE.md.
- Lockdown: `docs/cleanroom.json` names this task id in `lockdown.after`. Once this task is done no URL is allowed. The flight needs no network before or after it.
- Step 1: the name is free. `git ls-files --error-unmatch testdata/results/conformance-0.2.1-P0-03.json` must fail. If the file is on disk and untracked it is this task's own interrupted attempt: `rm` it.
- Step 2: `make corpus` in the foreground (about two minutes). It rewrites the gitignored `testdata/conformance/` and `testdata/MANIFEST.json`. Then `git diff --exit-code -- testdata/MANIFEST.json` must exit 0: generation is deterministic from `fuzz.seed`. A difference means the corpora, the oracle library or the `lz4` program changed: quote `git diff --stat -- testdata/MANIFEST.json`, restore the file with `git checkout -- testdata/MANIFEST.json`, and block.
- Step 3: `make conformance TASK=0.2.1-P0-03 CATEGORIES=all` in the foreground. It must print `conformance 0.2.1-P0-03: 2349 of 2349 passed`, exit 0 and write the file with `"task": "0.2.1-P0-03"`, `total` 2349, `passed` 2349, `failed` 0 and ten categories.
- Step 4: `diff <(grep -v '"task"' testdata/results/conformance-P2-01.json) <(grep -v '"task"' testdata/results/conformance-0.2.1-P0-03.json)` must print nothing: the same `corpus_sha256` and the same count in every category as 0.2.0's full run. `make conformance-check` alone would not do: it writes no file (SPEC §3.6).
- Step 5, `docs/EVIDENCE.md`: add `testdata/results/conformance-0.2.1-P0-03.json` to the fenced list under `## Evidence files`, in byte order (it goes after `testdata/results/bench-P4-11.json` and before `testdata/results/conformance-P0-03.json`, because `0` sorts before `P`). Add a last row to the `## Results` table: `0.2.1`, the file's path in backticks, and "2349 of 2349 passed across all ten categories (baseline of the 0.2.1 flight)" with the `corpus_sha256` read from the file.
- Any other count, or any difference in step 4, blocks with the `FAIL <id>: <reason>` lines the tool printed. Change no code.

**Acceptance tests:** the existing `crates/oracle/tests/results.rs` tests `every_result_file_matches_its_schema`, `conformance_counts_are_consistent`, `evidence_index_lists_every_result_file` and `evidence_results_table_names_every_result_file` pass with the new file staged.

**Out of scope:** any change to code, the generator, the config or `testdata/MANIFEST.json`.

**Verification:** the five steps in the foreground; `git add` both files; `cargo test -p oracle --test results`; `kukulu_verify` with the Files touched. The log entry carries `Lockdown: P0-03 done, no URL is allowed from here`, the counts and the `corpus_sha256`.

**Depends on:** P0-01

### P0-04: Phase 0 end: push and record the manual check

**Goal:** Push the branch and record Phase 0's manual check for a human.

**Files touched:** none

**Design constraints:** SPEC §8 Phase 0 (Manual check). Follow the phase-end protocol in CLAUDE.md. No code change.

**Acceptance tests:** none beyond `kukulu_verify` being green.

**Out of scope:** any change to code or docs.

**Verification:** `kukulu_verify` with no files. The log entry carries `Manual check: NOT VERIFIED (human): testdata/results/conformance-0.2.1-P0-03.json matches 0.2.0's conformance-P2-01.json in corpus_sha256, total, passed and every category; the log entries of P0-01 and P0-02 show both corpora matching testdata/MANIFEST.json, the lz4 program at v1.9.4, the binding at 1.11.1+lz4-1.10.0, the decoder identical to tag v0.2.0, make check green and the fuzz build succeeding offline; kukulu_status reports cleanroom.lockdown true`.

**Depends on:** none

## Phase 1 — Close the 0.2.0 notes

### P1-01: The results writer never overwrites

**Goal:** The shared results writer refuses to write a result file that already exists, names the path, and leaves the file as it was.

**Files touched:** `crates/oracle/src/results.rs`, `crates/oracle/tests/results.rs`, `testdata/results/malformed-0.2.1-P1-01.json`, `docs/EVIDENCE.md`, `docs/DESIGN.md`

**Design constraints:**

- SPEC §8 Phase 1 (first bullet), §5.4 ("The results writer refuses to overwrite an existing file: it exits non-zero and names the path"), §3.6. Follow the design-note protocol, the mutant protocol and the results protocol. The invariants apply; nothing under `crates/cleanlz4/` changes.
- Today `oracle::results::write_result(file_name, value)` ends in `std::fs::write`, which silently replaces an existing file.
- New function `pub fn write_result_in<T: Serialize>(dir: &std::path::Path, file_name: &str, value: &T) -> Result<PathBuf, String>`: the same pretty-printed JSON with a trailing newline as today; `create_dir_all(dir)`; the file is opened with `std::fs::OpenOptions` using `write(true)` and `create_new(true)` (one atomic step, never an "exists?" test followed by a write) and written with `write_all`. When the open fails with `std::io::ErrorKind::AlreadyExists` the error is `<path>: result file already exists; not overwritten`; any other failure is `<path>: <the io error>`. `<path>` is `dir.join(file_name)` as `display()` prints it.
- `write_result(file_name, value)` keeps its signature and becomes one call: `write_result_in(&results_dir(), file_name, value)`.
- The four runners (`src/bin/conformance.rs`, `src/malformed.rs` through `src/bin/malformed.rs`, `src/bin/fuzz_run.rs`, `examples/bench_decode.rs`) already print an `Err` from `write_result` on stderr and exit with status 1. They do not change. `fuzz_run --smoke` writes its throw-away file into a temporary directory by itself and stays as it is.
- The module comment of `results.rs` says that a result file is never overwritten.
- The constraint `results-writer-never-truncates` is active from this task: `fs::write(`, `File::create(`, `.create(true)`, `.truncate(true)`, `.append(true)`, `fs::rename(`, `fs::copy(` and `fs::remove_file(` in `crates/oracle/src/results.rs` fail `kukulu_verify`.
- Tests, in `crates/oracle/tests/results.rs`. The scratch directory is `std::env::temp_dir()` joined with a name that carries the process id and a tag; it is removed at the end. No test writes a `.json` file into `testdata/results/`.
    - `results_writer_refuses_an_existing_file_and_keeps_its_bytes`: write a `MalformedResult` to `malformed-scratch.json` in the scratch directory and read the bytes; write a different `MalformedResult` to the same name; the second call is `Err`, and the file's bytes equal the first read. A write to a second name in the same directory succeeds.
    - `results_writer_error_names_the_path`: the `Err` text of the refused write contains the path's `display()` text and the words `already exists`.
    - `write_result_refuses_a_name_that_exists_in_the_results_directory`: `write_result("divergences", &value)` is `Err`, and its text contains `already exists` and the `display()` text of `results_dir().join("divergences")`. `testdata/results/divergences/` is a tracked directory, and opening an existing name with `create_new` fails with `AlreadyExists` whether the name is a file or a directory. This shows `write_result` goes through the guarded function, and no version of the writer can write through a directory's name, so the test cannot damage a result file.
    - `results_writer_writes_pretty_json_with_a_trailing_newline`: the first write's bytes end in a newline and parse back to an equal value.
- Show the tests bite: replace `create_new(true)` with `create(true).truncate(true)` using the Edit tool, run `cargo test -p oracle --test results`, see the first three of these tests fail, and undo. The file carries this task's own edit, so prove the undo with `grep -c 'create_new(true)' crates/oracle/src/results.rs` printing 1 and `grep -c 'truncate' crates/oracle/src/results.rs` printing 0. Then `git status --short testdata/results/` prints nothing.
- Show a runner refuses, with the malformed runner (a few seconds, no corpus needed) and this task's own `TASK`, by the results protocol:
    - the name is free: `git ls-files --error-unmatch testdata/results/malformed-0.2.1-P1-01.json` must fail; an untracked file of that name is this task's own interrupted attempt, and is removed with `rm`;
    - first run: `make malformed TASK=0.2.1-P1-01` prints `malformed 0.2.1-P1-01: 144 of 144 matched, 0 panics`, exits 0 and writes `testdata/results/malformed-0.2.1-P1-01.json`; note `sha256sum testdata/results/malformed-0.2.1-P1-01.json`;
    - second run, the same command: it must end with `malformed: <path>/testdata/results/malformed-0.2.1-P1-01.json: result file already exists; not overwritten` on stderr and a non-zero exit (`make` prints `Error 1`), and `sha256sum` prints the same hash as before;
    - if the second run exits 0 the writer is wrong: fix it, `rm` the file and start this step again. If the first run prints any other count, block with its `MISMATCH` lines and do not edit the decoder.
- `docs/EVIDENCE.md`: the file goes into the fenced list in byte order (after the `testdata/results/fuzz-*` lines and before `testdata/results/malformed-P2-02.json`) and gets a `0.2.1` row in the `## Results` table: 144 of 144 matched their expected error, 0 panics; the first file written by the no-overwrite writer, and a second run with the same `TASK` was refused.
- `docs/DESIGN.md`, one new Decisions entry: the writer creates and never replaces; implements SPEC section 5.4 (Task ids in result files), a tooling decision of cleanlz4's own; held by the four tests and the rule `results-writer-never-truncates`.

**Acceptance tests:** `crates/oracle/tests/results.rs`: `results_writer_refuses_an_existing_file_and_keeps_its_bytes`, `results_writer_error_names_the_path`, `write_result_refuses_a_name_that_exists_in_the_results_directory`, `results_writer_writes_pretty_json_with_a_trailing_newline`. The existing tests of that file, among them `every_result_file_matches_its_schema`, `evidence_index_lists_every_result_file` and `evidence_results_table_names_every_result_file`, pass with the new result file staged.

**Out of scope:** any change to the four runners, the Makefile or a result file's keys; checking the name before a run starts (see Spec issues); a `TASK` without the `0.2.1-` prefix; `crates/cleanlz4/`.

**Verification:** `git add` the files; `cargo test -p oracle --test results`; `kukulu_verify` with the Files touched plus `fuzz/Cargo.toml` (it rebuilds the fuzz targets against the changed oracle crate). The log entry quotes the three failures under the mutant, the counts of the first `make malformed` run and the stderr line of the refused second run.

**Depends on:** none

### P1-02: A strict corpus-manifest check

**Goal:** An `#[ignore]` test fails when `testdata/corpora/` or either corpus directory is absent and otherwise checks every corpus file against the manifest, while the existing test keeps passing without the corpora.

**Files touched:** `crates/oracle/tests/manifest.rs`, `docs/DESIGN.md`

**Design constraints:**

- SPEC §8 Phase 1 (second bullet), §5.2. Follow the design-note protocol. The invariants apply.
- Today `corpus_files_on_disk_match_manifest` prints `testdata/corpora/ absent: nothing to check` and passes when the directory is missing, so a green run does not show the corpora match.
- One helper in the test file, `fn verify_corpora(base: &std::path::Path, manifest: &Manifest) -> Result<usize, String>`. It returns the number of files checked, or the first problem as text:
    - `base` is not a directory: an error that names `base`;
    - for each corpus of the manifest, its directory under `base` (`cantrbry` for the corpus named `canterbury`, `silesia` for the other, as the existing test maps them) is not a directory: an error that names that directory;
    - a file of the manifest cannot be read, has another length, or has another SHA-256 (`oracle::manifest::sha256_hex`): an error that names the file.
- The existing test keeps its name and its early return when `testdata/corpora/` is absent, and otherwise calls the helper and expects `Ok`. `cargo test --workspace` must still pass on a machine without the corpora.
- The new strict test `corpus_files_on_disk_match_manifest_strict` carries `#[ignore = "needs testdata/corpora/; run with -- --ignored"]`. It calls the helper on `repo_root().join("testdata").join("corpora")` with `Manifest::load()`, expects `Ok(n)`, and asserts that `n` is above zero and equals the number of files the manifest lists over both corpora. No count is written as a literal.
- Five tests of the helper that need no corpora. Each builds a small `Manifest` in code (all its fields are public; two corpora named `canterbury` and `silesia` with one or two short files each, hashes from `sha256_hex`) and a scratch tree under `std::env::temp_dir()` named with the process id and a tag, removed at the end:
    - `strict_corpus_check_passes_on_a_matching_tree`: `Ok` with the number of files;
    - `strict_corpus_check_fails_when_the_corpora_directory_is_absent`: a base that does not exist gives `Err` naming it;
    - `strict_corpus_check_fails_when_one_corpus_directory_is_absent`: only `cantrbry/` exists; the `Err` names `silesia`;
    - `strict_corpus_check_fails_on_a_missing_file`: the `Err` names the file;
    - `strict_corpus_check_fails_on_a_changed_file`: once with the same length and other bytes, once with another length; both `Err` name the file.
- Never move, rename or delete `testdata/corpora/` to see the strict test fail. The scratch-tree tests are the proof of its failure paths.
- `CLAUDE.md`'s `## Commands` already carries the strict form, `cargo test -p oracle --test manifest -- --ignored`: confirm with `grep -n 'manifest -- --ignored' CLAUDE.md` and quote the line. This task does not edit CLAUDE.md.
- `docs/DESIGN.md`, one new Decisions entry: two corpus checks, a lenient one inside every `cargo test --workspace` and a strict one behind `#[ignore]` that a flight's Phase 0 runs; implements SPEC section 5.2 (corpus provenance); held by the tests named here.

**Acceptance tests:** `crates/oracle/tests/manifest.rs`: `corpus_files_on_disk_match_manifest_strict` (ignored by default, passing with `-- --ignored`), `strict_corpus_check_passes_on_a_matching_tree`, `strict_corpus_check_fails_when_the_corpora_directory_is_absent`, `strict_corpus_check_fails_when_one_corpus_directory_is_absent`, `strict_corpus_check_fails_on_a_missing_file`, `strict_corpus_check_fails_on_a_changed_file`. Unchanged and passing: `manifest_lists_both_corpora_with_hashes`, `manifest_records_tool_versions`, `corpus_files_on_disk_match_manifest`.

**Out of scope:** `crates/oracle/src/manifest.rs`; a Makefile target; any change under `testdata/`; editing `CLAUDE.md` or `README.md` (P3-02 adds the command to the README).

**Verification:** `cargo test -p oracle --test manifest` shows eight passed and one ignored; `cargo test -p oracle --test manifest -- --ignored` shows one passed; `kukulu_verify` with the Files touched, which runs the strict form as an extra command. The log entry quotes both result lines.

**Depends on:** none

### P1-03: Kill the zero-offset mutant by assertion

**Goal:** A test under `crates/cleanlz4/tests/` decodes a minimal block whose first match has offset 0, asserts the zero-offset error, and fails by assertion within `test.hang_seconds` even when the decoder never returns.

**Files touched:** `crates/cleanlz4/tests/block.rs`, `testdata/config.json`, `crates/oracle/src/config.rs`, `crates/oracle/tests/config.rs`, `crates/oracle/tests/design.rs`, `docs/DESIGN.md`

**Design constraints:**

- SPEC §8 Phase 1 (third bullet), §3.5 ("A tunable a new task introduces is added to `testdata/config.json` and marked ⚠️ ASSUMPTION until it is measured"), §6.2 (offset of zero), §3.2; Block format, "Compressed block format" (the offset paragraph: "Note that 0 is an invalid `offset` value. The presence of a 0 `offset` value denotes an invalid (corrupted) block.") and "End of block conditions". Follow the clean-room protocol, the mutant protocol and the design-note protocol. The invariants apply: no commit changes `crates/cleanlz4/src/`.
- Why: in 0.2.0's review, deleting the `if offset == 0 { return Err(Error::ZeroOffset); }` check in `crates/cleanlz4/src/block.rs` was caught only because a test hung until its timeout. Without the check the match copy never advances and the decoder spins forever.
- The key ⚠️ ASSUMPTION: `test.hang_seconds`, default 10, whole seconds. Add it to `testdata/config.json` as a new last top-level object, `"test": { "hang_seconds": 10 }`. The number is written there and nowhere else: not in the test, not in the oracle crate, not as a fallback default (rules `no-hardcoded-hang-seconds` and `no-literal-durations-in-decoder-tests`). P1-04 measures it.
- `crates/oracle/src/config.rs`: a new struct `TestConfig { pub hang_seconds: u64 }` with `#[serde(deny_unknown_fields)]`, and a field `pub test: TestConfig` on `Config`. `Config` denies unknown fields, so the key and the struct land in this one commit; otherwise every runner and fuzz target fails to load its config.
- `crates/oracle/tests/config.rs`: add `c.test.hang_seconds` to the list in `tunable_values_are_positive`. New test `the_hang_seconds_key_appears_once_as_a_plain_integer`: the raw text of `testdata/config.json` contains `"hang_seconds"` exactly once, and the run of ASCII digits after that key, its colon and any spaces parses to the same number as `Config::load()`'s `test.hang_seconds`. This holds the plain reading the decoder's test uses.
- `crates/cleanlz4/tests/block.rs` is a new file. `crates/cleanlz4` has no dependencies and never names the oracle crate, so the file uses `std` and `cleanlz4` only, and its comments do not write the oracle crate's name followed by `::` or `=`.
    - `hang_seconds()`: read `testdata/config.json` through `env!("CARGO_MANIFEST_DIR")` and `../../testdata/config.json`; find the text `"hang_seconds"`; skip the colon and spaces; parse the ASCII digits that follow as `u64`. A missing key, no digits or a value of zero panics with a message naming `test.hang_seconds`.
    - A helper that decodes on a thread: it spawns a thread that calls `cleanlz4::decompress_block(&block, 64)`, measures how long the call took, and sends the result and that time through a `std::sync::mpsc` channel. The test thread waits with `recv_timeout(Duration::from_secs(hang_seconds()))`. When the value arrives it prints one line, `decode returned in <n> us` (microseconds; P1-04 reads this line), and returns the result. When the wait times out it panics with `decompress_block did not return within <n> s (test.hang_seconds)`. When the channel is closed it panics saying the decode thread panicked. The spawned thread is never joined: a join would hang with it.
    - The block, byte for byte: `0x10`, `b'a'`, the two offset bytes (low byte first), `0xC0`, then the twelve bytes `0123456789AB`. The token `0x10` means one literal and a match of the minimum length 4; the token `0xC0` opens a last sequence of twelve literals, so every end-of-block condition holds and only the offset is wrong.
    - `offset_zero_in_the_first_match_is_the_zero_offset_error`: with the offset bytes `0x00 0x00`, the helper returns `Err(Error::ZeroOffset)`.
    - `offset_one_in_the_same_block_decodes`: with the offset bytes `0x01 0x00`, the helper returns `Ok` with the bytes `aaaaa0123456789AB`. This shows the block is valid apart from the offset.
    - `hang_seconds_is_read_from_the_config_file`: `hang_seconds()` is above zero.
- The mutant, by the mutant protocol: with the Edit tool delete the three lines of the zero-offset check in `crates/cleanlz4/src/block.rs`. Run only `cargo test -p cleanlz4 --test block` (shell timeout five minutes). `offset_zero_in_the_first_match_is_the_zero_offset_error` must fail with the `did not return within` panic after about `test.hang_seconds`, the other two must pass, and the command must return by itself. Undo the edit and prove it with `git diff --exit-code -- crates/cleanlz4/src/`.
- While the mutant is applied never run `cargo test --workspace`, `cargo test -p cleanlz4` without `--test block`, `make check` or `kukulu_verify`: the unit test `zero_offset_is_rejected` and several oracle tests never return under it.
- If the mutated run does not return within the shell timeout, the helper is wrong (it joined the thread, or waited without a limit): undo the mutant, fix the helper and repeat.
- `docs/DESIGN.md`, one new Decisions entry. It must contain the words `Block format, Offset` (SPEC names the section so) and the heading the paragraph sits under, "Compressed block format", with the sentence quoted above; the decision (a zero offset is `ZeroOffset`, and the test that holds it fails by assertion and not by hanging, by decoding on a thread it stops waiting for after `test.hang_seconds`); the test's name; and "`test.hang_seconds` (default 10) is ⚠️ ASSUMPTION until P1-04 measures it".
- `crates/oracle/tests/design.rs`, new test `design_report_cites_block_format_offset`: `docs/DESIGN.md` contains `Block format, Offset` and `offset_zero_in_the_first_match_is_the_zero_offset_error`.

**Acceptance tests:** `crates/cleanlz4/tests/block.rs`: `offset_zero_in_the_first_match_is_the_zero_offset_error`, `offset_one_in_the_same_block_decodes`, `hang_seconds_is_read_from_the_config_file`. `crates/oracle/tests/config.rs`: `the_hang_seconds_key_appears_once_as_a_plain_integer` (new), `tunable_values_are_positive` (extended). `crates/oracle/tests/design.rs`: `design_report_cites_block_format_offset`.

**Out of scope:** any committed change under `crates/cleanlz4/src/`, including the unit test `zero_offset_is_rejected` (see Spec issues); making other tests safe against the mutant; a dependency or dev-dependency for `crates/cleanlz4`; tuning the key (P1-04); `docs/EVIDENCE.md`.

**Verification:** after the undo is proved, `kukulu_verify` with the Files touched plus `fuzz/Cargo.toml` (the fuzz targets load the changed config through the oracle crate). The log entry quotes the failing line under the mutant, how many seconds that run took, and the `decode returned in` line of a healthy run (`cargo test -p cleanlz4 --test block -- --nocapture`).

**Depends on:** none

### P1-04: Measure test.hang_seconds and decide

**Goal:** Measure how long a healthy decode takes to return and how long the mutant takes to fail at 2, 10 and 30 seconds, record the table, and keep or raise `test.hang_seconds` by the criterion below.

**Files touched:** `docs/DESIGN.md`; `testdata/config.json` only when the criterion says raise

**Design constraints:**

- SPEC §3.5, §8 Phase 1 (third bullet: `test.hang_seconds`, default 10, ⚠️ ASSUMPTION), §5.1. Follow the tuning protocol (before: the current value, 10; after: the alternatives 2 and 30) and the mutant protocol. The invariants apply: no commit changes `crates/cleanlz4/src/`. Shell variables do not last from one call to the next, so the test binary's path is kept in a file under the gitignored `target/`.
- Step 1, the binary: `cargo test -p cleanlz4 --test block --no-run 2>&1 | grep -o 'target/[^ )]*' | tail -n 1 > target/hang-bin.txt; cat target/hang-bin.txt` prints a path like `target/debug/deps/block-<hash>`.
- Step 2, healthy and alone, 200 runs: `BIN=$(cat target/hang-bin.txt); for i in $(seq 200); do "$BIN" --nocapture offset_zero_in_the_first_match 2>&1 | grep -oE 'returned in [0-9]+ us|did not return'; done > target/hang-alone.txt; wc -l < target/hang-alone.txt; grep -c 'did not return' target/hang-alone.txt; sort -k3 -n target/hang-alone.txt | tail -n 1`. Record the number of runs, the number of `did not return` lines and the largest time.
- Step 3, healthy while the whole suite runs, in one shell call with the timeout at ten minutes: `BIN=$(cat target/hang-bin.txt); cargo test --workspace > target/hang-load.log 2>&1 & LOAD=$!; while kill -0 "$LOAD" 2>/dev/null; do "$BIN" --nocapture offset_zero_in_the_first_match 2>&1 | grep -oE 'returned in [0-9]+ us|did not return'; done > target/hang-load.txt; wait "$LOAD"; echo "suite exit=$?"; wc -l < target/hang-load.txt; grep -c 'did not return' target/hang-load.txt; sort -k3 -n target/hang-load.txt | tail -n 1`. The suite must exit 0. Record the same three figures.
- Step 4, the mutant at each value. With the Edit tool delete the three lines of the `if offset == 0` check in `crates/cleanlz4/src/block.rs`, then rebuild with the command of step 1. For each value 2, 10 and 30 in turn: set `"hang_seconds"` in `testdata/config.json` to it with the Edit tool (the test reads the file when it runs, so no rebuild), then `BIN=$(cat target/hang-bin.txt); S=$SECONDS; "$BIN" offset_zero_in_the_first_match > target/hang-mutant.txt 2>&1; echo "exit=$? seconds=$((SECONDS-S))"; grep -E 'did not return|test result' target/hang-mutant.txt`. Each run must exit non-zero by itself, show the `did not return within <value> s` panic, and take about `<value>` seconds. Record the seconds for each value.
- While the mutant is applied run nothing but that binary: never `cargo test --workspace`, `make check` or `kukulu_verify`.
- Step 5, undo: restore the three lines with the Edit tool, set `"hang_seconds"` to the decided value, and prove both with `git diff --exit-code -- crates/cleanlz4/src/` (exit 0) and `git diff --stat -- testdata/config.json` (empty when the value is kept). Then `cargo test -p cleanlz4 --test block` passes its three tests.
- The criterion. Let H be the largest healthy time over steps 2 and 3, in microseconds.
    - Keep 10 when H is at most 1,000,000 (a tenth of the limit), no healthy run printed `did not return`, and the mutant run at 10 failed by the `did not return` assertion within 15 seconds.
    - Raise to 30 when H is above 1,000,000 and at most 3,000,000, and the mutant run at 30 failed by assertion within 35 seconds.
    - Otherwise block with the figures: the machine is too loaded to measure, or the test does not fail by assertion.
    - 2 is never chosen. SPEC's default of 10 is the floor; the row for 2 shows what a shorter limit would save on a mutant and whether any healthy run would have failed under it.
- `docs/DESIGN.md`, `## Measurements`, new heading `### test.hang_seconds (0.2.1 P1-04)`: a table with the rows "healthy, alone" and "healthy, suite running" (runs, largest time in microseconds, runs that did not return) and "mutant at 2", "mutant at 10", "mutant at 30" (seconds to fail, failed by assertion yes or no); then one sentence with H, the criterion and the decision. In the Decisions entry P1-03 wrote, replace "is ⚠️ ASSUMPTION until P1-04 measures it" with "was measured in 0.2.1's P1-04 and kept" (or "and raised to 30"). `design_report_cites_block_format_offset` must still pass.
- The commit body's `Measurement:` line and the log entry carry H, the three mutant times and the decision.

**Acceptance tests:** none new. `crates/cleanlz4/tests/block.rs`'s three tests and `crates/oracle/tests/config.rs` pass with the decided value; `design_report_cites_block_format_offset` passes.

**Out of scope:** any committed change under `crates/cleanlz4/src/`; a value other than 10 or 30; a result file under `testdata/results/` (SPEC §5.4 has no kind for this measurement); changing the test.

**Verification:** after step 5, `kukulu_verify` with the Files touched that changed. The log entry quotes the figures of steps 2 to 4.

**Depends on:** P1-03

### P1-05: Docs agree with the code: the xxh32 row and the archived bundle path

**Goal:** The module map's `xxh32.rs` row matches the code and is held by a test, and `README.md` and `docs/EVIDENCE.md` give an attestation bundle's archived path wherever they name one.

**Files touched:** `README.md`, `docs/EVIDENCE.md`, `crates/oracle/tests/docs.rs`

**Design constraints:**

- SPEC §8 Phase 1 (fourth bullet), §4 (the `xxh32.rs` row: `core`, `std`), §1 ("The bundle is written under `docs/attestation/`, and archiving moves it to `docs/flights/<slug>/attestation/`, where the owner verifies it"). The invariants apply.
- The `xxh32.rs` row. SPEC §4 and `CLAUDE.md`'s module map both say `core`, `std` already, and `crates/cleanlz4/src/xxh32.rs` imports nothing crate-internal (the rule `xxh32-imports-no-crate-module` holds that). Confirm with `grep -n 'xxh32.rs' CLAUDE.md docs/SPEC.md` and quote both rows. This task edits neither file. If the two rows disagree, block and quote them.
- `README.md`, section `## Attestation`. The owner wrote it after 0.2.0. Keep, byte for byte, the fingerprint block, the sentences about the published copy in `attestation/cleanlz4-0-2-0/` and the release tarball, and the clone-and-verify command. Add one paragraph after them:
    - every flight's bundle is archived with the flight at `docs/flights/<slug>/attestation/`: `docs/flights/cleanlz4/attestation/` for 0.1.0 and `docs/flights/cleanlz4-0-2-0/attestation/` for 0.2.0;
    - `attestation/cleanlz4-0-2-0/` is a published copy of the 0.2.0 bundle;
    - the command that verifies the archived 0.2.0 bundle from a checkout: `node docs/flights/cleanlz4-0-2-0/attestation/verify.mjs docs/flights/cleanlz4-0-2-0/attestation --key sha256:<the fingerprint above, written out>`.
- Run that command before writing it down. Its last line must be `verify-attestation: PASS` and it must exit 0. If it does not, leave the command out of the README, keep the paths, and say so in the log.
- `docs/EVIDENCE.md`: in item 4 of the Done checklist, after the words about the bundle that passes `verify.mjs`, add that 0.1.0's bundle is archived at `docs/flights/cleanlz4/attestation/` and 0.2.0's at `docs/flights/cleanlz4-0-2-0/attestation/`. Change nothing else there (P3-02 rewrites the checklist).
- The rule `no-unarchived-attestation-path` scans both files: a line that names `docs/attestation` must also name a `docs/flights/` path.
- New test file `crates/oracle/tests/docs.rs`, which reads files through `oracle::config::repo_root()`:
    - `module_map_row_for_xxh32_says_core_and_std`: in `CLAUDE.md`, exactly one line starts with a bar, a space and `crates/cleanlz4/src/xxh32.rs` in backticks (the module-map row), and its last table cell, trimmed, is `core`, `std` with both words in backticks as the row writes them; and no line of `crates/cleanlz4/src/xxh32.rs` other than `use super::*;` contains `crate::` or `super::`.
    - `readme_and_evidence_give_the_archived_attestation_path`: `README.md` and `docs/EVIDENCE.md` each contain `docs/flights/cleanlz4-0-2-0/attestation/`, and neither has a line that contains `docs/attestation` without `docs/flights/`.
- Do not edit `CHANGELOG.md`'s 0.1.0 entry, which names `docs/attestation/` as it was then.

**Acceptance tests:** `crates/oracle/tests/docs.rs`: `module_map_row_for_xxh32_says_core_and_std`, `readme_and_evidence_give_the_archived_attestation_path`.

**Out of scope:** editing `CLAUDE.md`, `docs/SPEC.md`, `CHANGELOG.md`, anything under `attestation/` or `docs/flights/`; the 0.2.1 section of the README and the rewritten checklist (P3-02); calling `kukulu_attest`.

**Verification:** `kukulu_verify` with the Files touched. The log entry quotes the two module-map rows and the last line the verify command printed.

**Depends on:** none

### P1-06: Phase 1 end: push and record the manual check

**Goal:** Push the branch and record Phase 1's manual check for a human.

**Files touched:** none

**Design constraints:** SPEC §8 Phase 1 (Manual check). Follow the phase-end protocol in CLAUDE.md. No code change.

**Acceptance tests:** none beyond `kukulu_verify` being green.

**Out of scope:** any change to code or docs.

**Verification:** `kukulu_verify` with no files. The log entry carries `Manual check: NOT VERIFIED (human): read the three new tests, results_writer_refuses_an_existing_file_and_keeps_its_bytes in crates/oracle/tests/results.rs, corpus_files_on_disk_match_manifest_strict in crates/oracle/tests/manifest.rs and offset_zero_in_the_first_match_is_the_zero_offset_error in crates/cleanlz4/tests/block.rs; confirm from P1-03's log entry, which quotes the failure line, that the zero-offset test failed by assertion and not by hanging when the mutant was applied; read DESIGN.md Measurements, test.hang_seconds (0.2.1 P1-04), and confirm the decision follows its table`.

**Depends on:** none

## Phase 2 — Re-verify

### P2-01: The full conformance run

**Goal:** Run every conformance category on the 0.2.1 tree and commit the counts; the bar is 2349 of 2349.

**Files touched:** `testdata/results/conformance-0.2.1-P2-01.json`, `docs/EVIDENCE.md`, `docs/DESIGN.md`

**Design constraints:**

- SPEC §8 Phase 2 (first bullet), §5.4, §3.6, §6.3. Follow the results protocol in CLAUDE.md.
- Step 1: the name is free. `git ls-files --error-unmatch testdata/results/conformance-0.2.1-P2-01.json` must fail. If the file is on disk and untracked it is this task's own interrupted attempt: `rm` it. The writer refuses to overwrite since P1-01, and it refuses only after the whole run.
- Step 2: `make corpus` in the foreground (about two minutes), then `git diff --exit-code -- testdata/MANIFEST.json` must exit 0. A difference blocks (quote `git diff --stat`, then `git checkout -- testdata/MANIFEST.json`).
- Step 3: `make conformance TASK=0.2.1-P2-01 CATEGORIES=all` in the foreground. It must print `conformance 0.2.1-P2-01: 2349 of 2349 passed` and exit 0. The file must show `total` 2349, `passed` 2349, `failed` 0 and all ten categories (`block`, `frame-independent`, `frame-linked`, `checksums`, `content-size`, `dictionary`, `skippable`, `legacy`, `concatenated`, `synthetic`).
- Step 4: `diff <(grep -v '"task"' testdata/results/conformance-P2-01.json) <(grep -v '"task"' testdata/results/conformance-0.2.1-P2-01.json)` must print nothing.
- Step 5: `make conformance-check` must print `conformance check: 2349 of 2349 passed` and exit 0. It writes no file; it is run here so that every data command of SPEC §7 has exited zero in this flight.
- If any entry fails, do not edit the decoder: block, quoting the `FAIL <id>: <reason>` lines.
- `docs/DESIGN.md`, `## Measurements`, new heading `### Full conformance run, 0.2.1 (0.2.1 P2-01)`: the per-category totals, copied from the file.
- `docs/EVIDENCE.md`: the file goes into the fenced list in byte order (right after `testdata/results/conformance-0.2.1-P0-03.json`) and gets a `0.2.1` row in the `## Results` table with its counts and `corpus_sha256`.

**Acceptance tests:** the existing `crates/oracle/tests/results.rs` tests `every_result_file_matches_its_schema`, `conformance_counts_are_consistent`, `evidence_index_lists_every_result_file` and `evidence_results_table_names_every_result_file` pass with the new file staged.

**Out of scope:** decoder changes; generator changes; `testdata/MANIFEST.json`.

**Verification:** `git add` the files; `cargo test -p oracle --test results`; `kukulu_verify` with the Files touched. The log entry quotes `passed`, `total` and `corpus_sha256`.

**Depends on:** P0-01

### P2-02: The full malformed run

**Goal:** Run the 144 malformed files through the 0.2.1 tree and commit the counts; the bar is 144 of 144 with 0 panics.

**Files touched:** `testdata/results/malformed-0.2.1-P2-02.json`, `docs/EVIDENCE.md`

**Design constraints:**

- SPEC §8 Phase 2 (second bullet), §5.4, §6.4, §3.6. Follow the results protocol in CLAUDE.md.
- The name is free: `git ls-files --error-unmatch testdata/results/malformed-0.2.1-P2-02.json` must fail. An untracked file of that name is this task's own interrupted attempt: `rm` it.
- `make malformed TASK=0.2.1-P2-02` in the foreground must print `malformed 0.2.1-P2-02: 144 of 144 matched, 0 panics` and exit 0.
- The malformed corpus is committed and is not regenerated: never pass `--write` to the tool, and `git status --short testdata/malformed/` prints nothing after the run.
- A wrong variant or a panic blocks, naming the files from the `MISMATCH` lines. Do not edit the decoder or `testdata/malformed/index.json`.
- `docs/EVIDENCE.md`: the file goes into the fenced list in byte order (after `testdata/results/malformed-0.2.1-P1-01.json` when P1-01 wrote it, and before `testdata/results/malformed-P2-02.json`) and gets a `0.2.1` row in the `## Results` table with its three counts.

**Acceptance tests:** the existing `crates/oracle/tests/results.rs` tests `every_result_file_matches_its_schema`, `evidence_index_lists_every_result_file` and `evidence_results_table_names_every_result_file` pass with the new file staged; `crates/oracle/tests/malformed.rs` passes unchanged.

**Out of scope:** decoder changes; any change under `testdata/malformed/`.

**Verification:** `git add` both files; `cargo test -p oracle --test results`; `kukulu_verify` with the Files touched. The log entry quotes `total`, `matched_expected_error` and `panics`.

**Depends on:** none

### P2-03: The fuzz smoke run

**Goal:** Run every fuzz target for `fuzz.smoke_seconds` on the 0.2.1 tree and show that none crashes.

**Files touched:** none

**Design constraints:**

- SPEC §8 Phase 2 (third bullet: "`make fuzz-smoke`. Every target must finish its `fuzz.smoke_seconds` with no crash. It writes no result file, so the task's log quotes each target's final line"; and the paragraph above it: no hour-long campaign), §5.1 (`fuzz.smoke_seconds` and `fuzz.seed`, read from the config by the runner and never typed). Follow the check-only protocol in CLAUDE.md.
- Step 1, the build: call `kukulu_verify` with `fuzz/Cargo.toml` as the one file; it runs `cargo +nightly fuzz build` offline under a 30-minute timeout. A build that fails blocks with its output.
- Step 2: `make fuzz-smoke > target/fuzz-smoke.log 2>&1; echo "exit=$?"; grep '^fuzz_run' target/fuzz-smoke.log` in the foreground with the shell timeout at ten minutes. It runs `no_panic_block`, `no_panic_frame`, `no_panic_stream`, `diff_roundtrip` and `diff_accept` one after another and writes its throw-away result files and divergence inputs into a temporary directory.
- The command exits zero even when a target crashes, so read the lines. There must be five, one for each target, of the form `fuzz_run <target> smoke: <runs> runs in <seconds>s (limit <limit>), crashes 0, divergences 0; <path>`, each with `<seconds>` at least `<limit>`.
- `git status --short testdata/regressions/ testdata/results/` must print nothing afterwards. A crash leaves a new file under `testdata/regressions/`.
- A crash, a divergence, a missing line or a non-zero exit blocks the task. Quote the line and the new file's name, change no code, and leave a new regression file where it is. This flight has no triage task, and the decoder is not edited.
- Never run `make fuzz-run` in this flight.

**Acceptance tests:** none new; the five lines are the evidence.

**Out of scope:** any file change; a result file; triage; `make fuzz-run`; `make bench`.

**Verification:** as above, then `kukulu_verify` with no files. The log entry quotes the five `fuzz_run <target> smoke:` lines in full and carries `Crashes: 0` and `Divergences: 0`.

**Depends on:** none

### P2-04: Phase 2 end: push and record the manual check

**Goal:** Push the branch and record Phase 2's manual check for a human.

**Files touched:** none

**Design constraints:** SPEC §8 Phase 2 (Manual check). Follow the phase-end protocol in CLAUDE.md. No code change.

**Acceptance tests:** none beyond `kukulu_verify` being green.

**Out of scope:** any change to code or docs.

**Verification:** `kukulu_verify` with no files. The log entry carries `Manual check: NOT VERIFIED (human): testdata/results/conformance-0.2.1-P2-01.json shows 2349 of 2349 across ten categories and testdata/results/malformed-0.2.1-P2-02.json shows 144 of 144 with 0 panics; P2-03's log entry quotes five fuzz_run smoke lines, each with crashes 0; no fuzz campaign and no benchmark were run, and 0.2.0's fuzz-*-P2-03 to P2-07 files and bench-P2-09.json stand because git diff --stat --exit-code v0.2.0 HEAD -- crates/cleanlz4/src/ is empty`.

**Depends on:** none

## Phase 3 — Evidence and release prep

### P3-01: The CHANGELOG entry for 0.2.1 and the crate versions

**Goal:** Give the release its numbered changelog entry and set both crates to `0.2.1`, so the release tool works unaided.

**Files touched:** `CHANGELOG.md`, `crates/cleanlz4/Cargo.toml`, `crates/oracle/Cargo.toml`, `Cargo.lock`, `fuzz/Cargo.lock`

**Design constraints:**

- SPEC §8 Phase 3 (first bullet), §1 (Done: "`CHANGELOG.md` has a numbered entry for the release, and the crate versions match it"), §8 preamble (a patch with no breaking change). The invariants apply.
- `version = "0.2.1"` in `crates/cleanlz4/Cargo.toml` and `crates/oracle/Cargo.toml`. Nothing else in a manifest changes: `crates/cleanlz4`'s `[dependencies]` stays empty, no crate is added (rule `no-new-dependencies`), and `fuzz/Cargo.toml` is not touched.
- Lockfiles: `cargo build --workspace` rewrites the `version` lines of `cleanlz4` and `oracle` in `Cargo.lock`, and `cargo +nightly fuzz build` does the same in `fuzz/Cargo.lock`. Cargo is offline. `git diff Cargo.lock fuzz/Cargo.lock` must show those four version lines and nothing else; any other change blocks.
- The manifests, the lockfiles and the changelog land in one commit: `crates/oracle/tests/release.rs` fails while the crate versions and the newest changelog entry disagree.
- `CHANGELOG.md`: a new entry headed `## [0.2.1] - <date>` above `## [0.2.0] - 2026-11-10`, where `<date>` is what `date -u +%F` prints on the day of this commit; and a link line `[0.2.1]: https://github.com/ericmann/cleanlz4/releases/tag/v0.2.1` above the `[0.2.0]:` line. Keep the file's format (Keep a Changelog). The earlier entries are not edited.
- The entry has no `### Breaking changes` heading: nothing breaks, and the release tooling reads that heading.
- The entry covers everything this flight changed. Read it off `git log --oneline main..HEAD` and the files, never from memory:
    - a first sentence: a patch release that changes no decoder code; `crates/cleanlz4/src/` is byte-identical to 0.2.0;
    - Added: the results-writer tests; the strict corpus check and its command, `cargo test -p oracle --test manifest -- --ignored`; the zero-offset test that fails by assertion (`crates/cleanlz4/tests/block.rs`); the docs tests;
    - Changed: the results writer refuses to overwrite a result file; result file names carry the release version (`conformance-0.2.1-P2-01.json`); the new config key `test.hang_seconds` with its value and P1-04's measurement; `README.md` and `docs/EVIDENCE.md` name attestation bundles at their archived paths;
    - Verified: the baseline and the full conformance run and the two malformed runs (P1-01's and P2-02's), each with its result file's name and the figures read from that file; the fuzz smoke run (five targets, the runs and crashes from P2-03's log entry in `docs/PROGRESS.md`); and that no fuzz campaign and no benchmark ran, so 0.2.0's `fuzz-*-P2-03` to `P2-07` files and `bench-P2-09.json` stand;
    - Notes: no change to the public API or the `Error` variants; the oracle library and `lz4` program versions are 0.1.0's; anything a blocked or skipped task left undone (from `docs/PROGRESS.md`), or that none was.

**Acceptance tests:** the existing `crates/oracle/tests/release.rs` tests `crate_versions_agree`, `changelog_newest_entry_is_the_crate_version` and `changelog_links_the_crate_version` pass with `0.2.1`. No new test.

**Out of scope:** tagging or publishing; `docs/EVIDENCE.md` and `README.md` (P3-02); `docs/SUMMARY.md`; any change under `crates/cleanlz4/src/`.

**Verification:** `kukulu_verify` with the Files touched (`fuzz/Cargo.lock` makes it run the fuzz build); `grep -n '^version' crates/cleanlz4/Cargo.toml crates/oracle/Cargo.toml` shows `0.2.1` twice.

**Depends on:** none

### P3-02: Refresh EVIDENCE.md and README.md

**Goal:** Make the evidence index state what the three flights produced and SPEC §1's Done items as they stand, and bring the README up to 0.2.1.

**Files touched:** `docs/EVIDENCE.md`, `README.md`

**Design constraints:**

- SPEC §8 Phase 3 (second bullet), §1 (Done means: six items), §5.4 ("`docs/DESIGN.md` and these files are the only places results live"), §3.6. `kukulu_similarity`, `kukulu_attest` and `SUMMARY.md` are the summarize stage's: do not call those tools and do not write `docs/SIMILARITY.md`, `docs/attestation/` or `docs/SUMMARY.md`.
- `## Evidence files`: the fenced list already names every result file (each task added its own). Check it against `git ls-files testdata/results`, keep it in byte order, and keep `docs/DESIGN.md`, both spikes, `testdata/MANIFEST.json` and `testdata/malformed/index.json` in it. This list is the evidence for the attestation.
- `## Results`: the paragraph above the table says which rows are which flight's. Rewrite it so that the 0.1.0 rows point to `docs/flights/cleanlz4/PLAN.md`, the 0.2.0 rows to `docs/flights/cleanlz4-0-2-0/PLAN.md`, and the 0.2.1 rows (the files with `0.2.1-` in their names) to this flight's `docs/PLAN.md`. The table must have one `0.2.1` row for each of `conformance-0.2.1-P0-03.json`, `malformed-0.2.1-P1-01.json`, `conformance-0.2.1-P2-01.json` and `malformed-0.2.1-P2-02.json`, and for any result file a review-fix task added; add a missing one with counts read from the file. Extend the paragraph under the table: this flight ran no fuzz campaign and no benchmark, and its smoke run is in P2-03's log entry.
- `## Done checklist`: rewrite it for SPEC 0.4 §1's six items, each "met", "not met" or "owed to the summarize stage", with the file or test that shows it:
    1. every §6 requirement has its tests: the decoder and its tests are 0.2.0's, plus this flight's `crates/cleanlz4/tests/block.rs`; evidence `conformance-0.2.1-P2-01.json` and `malformed-0.2.1-P2-02.json`;
    2. every §7 command exits zero: name the task of this flight that ran each one (`make check` and the fuzz build in P0-02, and its fmt, lint, test, guard and deps commands again on every task through `kukulu_verify`; `make corpus` and `make conformance` in P0-03 and P2-01; `make conformance-check` in P2-01; `make malformed` in P2-02; `make fuzz-smoke` in P2-03); say that `make fuzz-run` and `make bench` were not run in this flight by SPEC §8 Phase 2 and last exited zero in 0.2.0 (its P2-03 to P2-07 and P2-09);
    3. the fuzz campaign: 0.2.0's five one-hour runs stand (name the five `fuzz-*-P2-0[3-7].json` files and their zero crashes and divergences), because `git diff --stat --exit-code v0.2.0 HEAD -- crates/cleanlz4/src/` is empty; this flight added a smoke run with no crash;
    4. `kukulu_similarity` with the controls of SPEC §5.3 and `kukulu_attest`: owed to the summarize stage; write on one line that the bundle is written under `docs/attestation/` and archived to `docs/flights/cleanlz4-0-2-1/attestation/`, and keep the archived paths of 0.1.0's and 0.2.0's bundles that P1-05 added;
    5. `CHANGELOG.md` has the `0.2.1` entry and the crate versions match it (P3-01; `crates/oracle/tests/release.rs`);
    6. a draft PR is open and stays a draft until the owner's manual checks are done (`policies.finalize` is `draft`): owed to the end of the run.
- Name every blocked and skipped task of this flight under the checklist, from `docs/PROGRESS.md`, or say there are none.
- `README.md`: a new section `## 0.2.1` after `## 0.2.0`: a patch release that changes no decoder code; the results writer never overwrites and result files carry the release version; the strict corpus check; the zero-offset test that fails by assertion and its key `test.hang_seconds`; the re-verification (full conformance and malformed runs and a fuzz smoke run, with 0.2.0's hour-long fuzz runs and benchmark standing). Point to `CHANGELOG.md` and `docs/EVIDENCE.md`, and say that 0.2.0's plan, review and summary are under `docs/flights/cleanlz4-0-2-0/`.
- `README.md`, `## Commands`: add the strict corpus check, `cargo test -p oracle --test manifest -- --ignored`, and say that `TASK` is the release version, a hyphen and the task id (for example `0.2.1-P2-01`).
- `README.md`, `## Attestation`: add one sentence that the 0.2.1 flight's bundle is written by the summarize stage and archived at `docs/flights/cleanlz4-0-2-1/attestation/`. Keep the owner's fingerprint block, published-copy sentences and clone-and-verify command, and P1-05's paragraph, byte for byte. Do not describe the pipeline.
- The rule `no-unarchived-attestation-path` and P1-05's test `readme_and_evidence_give_the_archived_attestation_path` must stay green.

**Acceptance tests:** the existing `crates/oracle/tests/results.rs` tests `evidence_index_lists_every_result_file` and `evidence_results_table_names_every_result_file`, and `crates/oracle/tests/docs.rs`'s `readme_and_evidence_give_the_archived_attestation_path`, pass. No new test.

**Out of scope:** the similarity score, the attestation bundle, the summary; `CHANGELOG.md`; any code change.

**Verification:** `kukulu_verify` with the Files touched.

**Depends on:** none

### P3-03: Phase 3 end: push and record the manual check

**Goal:** Push the branch and record Phase 3's manual check and the summarize stage's inputs for a human.

**Files touched:** none

**Design constraints:** SPEC §8 Phase 3 (third bullet; Manual check), §5.3 (Reading the result), §9 Q4, §1 (the PR stays a draft). Follow the phase-end protocol in CLAUDE.md. No code change. `docs/HANDOFF.md`, written when the run finishes, must name `docs/EVIDENCE.md`'s fenced list as the evidence for the attestation, and must carry this note for the summarizer, word for word: `Similarity: docs/kukulu.json holds SPEC 5.3's six pairs in two groups. Group rust-vs-c: independent-vs-c (negative), derived-vs-c (positive), subject-vs-c (test). Group rust-vs-rust: rust-independent-vs-indep (negative), rust-derived-vs-indep (positive), subject-vs-indep (test). Each test pair is placed against its own group's controls, so the Rust-vs-C band applies to subject-vs-c and the Rust-vs-Rust band to subject-vs-indep. SUMMARY.md says which band applies to each test pair and repeats the tool's verdict verbatim, never reworded or overridden (SPEC 5.3). If kukulu_similarity refuses a pair's directory, SUMMARY.md says which pair was not scored and why; the planner could not check the prior-art trees. The PR stays a draft (policies.finalize is draft).`

**Acceptance tests:** none beyond `kukulu_verify` being green.

**Out of scope:** any change to code or docs; calling `kukulu_similarity` or `kukulu_attest`.

**Verification:** `kukulu_verify` with no files. The log entry carries the similarity note above and `Manual check: NOT VERIFIED (human): the owner reads docs/SIMILARITY.md (written by the summarize stage) as SPEC 5.3 directs, subject-vs-indep against the two Rust-vs-Rust controls and subject-vs-c against the two Rust-vs-C controls; the owner runs node docs/flights/cleanlz4-0-2-1/attestation/verify.mjs docs/flights/cleanlz4-0-2-1/attestation --key sha256:<owner's fingerprint> from a clean checkout on a second machine; the owner marks the draft PR ready and merges it`.

**Depends on:** none

## Spec issues

- **§5.3's block cannot be written "as given".** Kūkulu 0.9.1 accepts several control pairs only when each pair names a `group`, with one negative, one positive and at least one test per group; without `group` it still answers `cleanroom.similarity.pairs needs exactly one pair with role "negative" (found 2)`. Resolution: all six pairs are written with SPEC's ids, roles and paths, plus `group` (`rust-vs-c` or `rust-vs-rust`). Proposed SPEC edit: add the `group` key to the two blocks of §5.3, drop "When the tool takes one band", and bring §9 Q4's resolution up to date.
- **"The planner makes this a constraint rule" (§8) cannot be a `constraints` entry.** Those are line patterns over file contents and cannot see that a file changed. Resolution: a `verify` command, `git diff --stat --exit-code v0.2.0 HEAD -- crates/cleanlz4/src/`. It needs tag `v0.2.0` in the checkout, and it checks commits only: an uncommitted decoder edit is caught at the next commit, and by the reviewer reading `git diff main -- crates/cleanlz4/src/`.
- **Other zero-offset tests still hang under the mutant.** The unit test `zero_offset_is_rejected` in `crates/cleanlz4/src/block.rs`, `zero_offset_block_is_agree_through_its_named_normalization` in `crates/oracle/tests/diff.rs`, and the malformed and regression tests decode zero-offset input on the test thread. `cargo test --workspace` runs the unit tests first, so a whole-suite mutation run still ends at its timeout and never reaches the new test. The unit test cannot be fixed here, because this flight may not change `crates/cleanlz4/src/`. Resolution: the new test's name gives a filter that selects it alone, and CLAUDE.md tells the reviewer to mutate that check only with the targeted command. Proposed for a later flight: give the unit test and the oracle tests the same guard.
- **"Block format, Offset" is not a heading of the document.** `docs/spec/lz4_Block_format.md` has "Compressed block format", "End of block conditions" and "Implementation notes"; the offset paragraph is under the first. Resolution: the DESIGN entry carries SPEC's words `Block format, Offset` and names "Compressed block format" with the sentence it relies on.
- **`test.hang_seconds` has no row in §5.1**, and `testdata/config.json` cannot carry an ⚠️ ASSUMPTION mark. Resolution: the mark and P1-04's measurement are in `docs/DESIGN.md`. Proposed SPEC edit: add the row with P1-04's outcome.
- **A test under `crates/cleanlz4/tests/` must read `testdata/config.json`**, but that crate may have no dependency and may not use the oracle crate. Resolution: the test reads the one key with `std`, and a test on the oracle side holds that reading against the parsed config.
- **The writer refuses only when it writes**, which is after the run. A full conformance run is short, but an hour-long fuzz run with a taken name would lose its result. Resolution: the results protocol checks the name before a run. Proposed for a later flight: each runner checks the name before it starts work.
- **`make fuzz-smoke` exits zero when a target crashes** (`fuzz_run` returns success once it has recorded the crash). Resolution: P2-03 reads the five final lines and `git status` of `testdata/regressions/`.
- **§1's Done items and §8 Phase 2 pull apart.** "Every command in §7 exits zero" and "the fuzz campaign has run for its configured duration" stand beside "this flight runs no hour-long fuzz campaign" and "no benchmark". Resolution: `docs/EVIDENCE.md` says `make fuzz-run` and `make bench` stand on 0.2.0's runs, with the decoder-freeze command as the reason.
- **§8 Phase 1 says `CLAUDE.md`'s Commands "gain the strict form" without saying who writes it.** Resolution: the planner wrote the line, and P1-02 adds the test it names and confirms the line.
- **"Docs agree with the code" is partly met already, and partly overtaken.** The `xxh32.rs` row of CLAUDE.md already says `core`, `std`. `README.md`'s Attestation section was written by the owner after SPEC 0.4 and names a published copy, `attestation/cleanlz4-0-2-0/`, which SPEC does not mention. Resolution: that text is kept and the archived paths are added beside it; `docs/EVIDENCE.md` gains the archived paths too.
- **§7's "test one: `cargo test --workspace {filter}`"** is refused by Kūkulu 0.9.1 as a mutation command. Resolution: `cargo test --workspace -- {filter}`.
- **Phase 0 "has three tasks"**, and the planner's rules add a phase-end task. Resolution: P0-04 pushes and records the manual check; the lockdown task is still P0-03.
- **The prior-art trees of §5.3 were not checked.** The guard denies every path under them, to the planner as to everyone. `kukulu_similarity` refuses a missing or empty pair directory, so the owner confirms them before the flight (SPEC, Operator notes).
- **The archived 0.2.0 notes in `CLAUDE.md` speak in the present tense** ("Constraints of this flight", "`testdata/config.json` … do not change"). The planner may not edit another flight's section. Resolution: the 0.2.1 section opens by saying which section governs.

## Review fixes (round 1)

### R1-01: Pin the results writer's refusal message and its other-error branch

**Goal:** Tests in crates/oracle/tests/results.rs kill the two surviving mutants of crates/oracle/src/results.rs: the exact `<path>: result file already exists; not overwritten` text, and a non-AlreadyExists open failure reported as `<path>: <io error>` and never as 'already exists'.
**Files touched:** crates/oracle/tests/results.rs
**Design constraints:** SPEC §5.4 ("The results writer refuses to overwrite an existing file: it exits non-zero and names the path"); PLAN P1-01 ("When the open fails with AlreadyExists the error is `<path>: result file already exists; not overwritten`; any other failure is `<path>: <the io error>`"). Follow the mutant protocol in CLAUDE.md. Rule `results-writer-never-truncates` stays green. Scratch directories under std::env::temp_dir() named with the process id and a tag, removed at the end; no test writes into testdata/results/. Change crates/oracle/src/results.rs only if a new test exposes a real defect, and say so in the log. Nothing under crates/cleanlz4/ changes.
**Acceptance tests:** New in crates/oracle/tests/results.rs: (1) `results_writer_refusal_text_is_exact`: after a first write_result_in to `malformed-scratch.json`, the second call's Err equals `format!("{}: result file already exists; not overwritten", dir.join("malformed-scratch.json").display())` exactly. (2) `results_writer_reports_other_open_failures_as_io_errors`: create a regular file `plain` in the scratch dir, call `write_result_in(&dir, "plain/x.json", &value)`; the Err starts with `format!("{}: ", dir.join("plain/x.json").display())` and does not contain `already exists`. Both must fail under the review's mutants: A, replacing `"{}: result file already exists; not overwritten",` with `"result file already exists; not overwritten{}",`; B, replacing `if e.kind() == std::io::ErrorKind::AlreadyExists {` with `if e.kind() != std::io::ErrorKind::NotFound {`.
**Out of scope:** The four runners, the Makefile, result files, checking the name before a run starts, crates/cleanlz4/, docs/EVIDENCE.md.
**Verification:** Apply mutant A with the Edit tool, run `cargo test -p oracle --test results`, see test (1) fail, undo and prove with `git diff --exit-code -- crates/oracle/src/results.rs`; same for mutant B and test (2). Quote both failing assertions in the log. Then kukulu_verify with the Files touched.
**Depends on:** none
