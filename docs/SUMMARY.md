# Summary: cleanlz4 0.2.1 flight (`cleanlz4-0-2-1`)

**Merge:** `build/2026-11-30`, base `f9536fc` (main) → head `3417d7c`, 48 commits, 2 reviews, final verdict **APPROVED** (review 2).

## What was built

This patch release changes no decoder code. `crates/cleanlz4/src/` is byte-identical to tag `v0.2.0`, and a `verify` command enforces that.

- **Phase 0, baseline and lockdown (P0-01 to P0-04).** Confirmed the corpora, the tool versions (`lz4` v1.9.4, binding `1.11.1+lz4-1.10.0`) and that the decoder is identical to 0.2.0. Confirmed that `make check` and the offline fuzz build pass. Regenerated the corpus and recorded the baseline conformance run (`conformance-0.2.1-P0-03.json`, 2349 of 2349, `corpus_sha256` equal to 0.2.0's). Locked the network down at P0-03.
- **Phase 1, closing 0.2.0's notes (P1-01 to P1-06).**
  - The results writer now opens files with `create_new` and refuses to overwrite an existing result file, naming the path in the error.
  - Result file names carry the release version.
  - A strict, `#[ignore]` corpus-manifest check fails when the corpora are missing.
  - A new threaded test, `offset_zero_in_the_first_match_is_the_zero_offset_error`, fails by assertion instead of hanging when the zero-offset check is deleted. Its timeout is the new config key `test.hang_seconds`, which P1-04 measured and kept at 10.
  - New docs tests hold CLAUDE.md's `xxh32.rs` row and the archived attestation paths in `README.md` and `docs/EVIDENCE.md`.
- **Phase 2, re-verification (P2-01 to P2-04).**
  - Full conformance run: 2349 of 2349 in ten categories.
  - Full malformed run: 144 of 144, 0 panics.
  - Fuzz smoke run over five targets: 0 crashes, 0 divergences.
  - There was no fuzz campaign and no benchmark. 0.2.0's runs stand because the decoder is frozen.
- **Phase 3, evidence and release prep (P3-01 to P3-03).** Added the CHANGELOG 0.2.1 entry and bumped the crate versions (only four lockfile `version` lines changed). Refreshed `docs/EVIDENCE.md` and `README.md`.
- **Review fix (R1-01).** Two tests in `crates/oracle/tests/results.rs` now hold the writer's exact refusal text and its other-I/O-error branch.

## Decisions that shaped it

- (Plan) The phases are SPEC §8's four phases, in order and none merged. Nothing from 0.1.0 or 0.2.0 is rebuilt.
- (Plan) No parallel streams: the plan is fully serial, because the corpora are untracked and a worktree could not verify.
- (Plan) Flight slug `cleanlz4-0-2-1`; `baseBranch` `main`; `branchPrefix` `build/`. Task ids restart at P0-01.
- (Plan) Every result file's `TASK` is `0.2.1-<task id>`. Exactly four result files are written, and none of the names existed before.
- (P1-01) Refusal is shown by running the malformed runner twice with `TASK=0.2.1-P1-01`: the first run's file is committed as evidence and the second run must be refused.
- (P0-03) P0-03 is the lockdown task. Phase 0 gained a fourth, phase-end task, P0-04.
- (Plan) The decoder freeze is a `verify` command, `git diff --stat --exit-code v0.2.0 HEAD -- crates/cleanlz4/src/`, not a constraint rule. It checks commits only, not the working tree.
- (Plan) §5.3 similarity uses all six pairs in two groups, `rust-vs-c` and `rust-vs-rust`. Each test pair is placed against its own group's controls, which resolves §9 Q4.
- (Plan) `policies` is `{ "finalize": "draft" }` only.
- (P1-03) One new tunable, `test.hang_seconds`, default 10, marked ⚠️ ASSUMPTION in `docs/DESIGN.md` because the JSON file cannot carry the mark.
- (P1-03) `crates/cleanlz4/tests/block.rs` reads `test.hang_seconds` with `std` only. An oracle-side test in `crates/oracle/tests/config.rs` holds that reading against the parsed config.
- (P1-04) Tuning criterion: keep 10 when the slowest healthy decode takes at most a tenth of the limit and the mutant fails by assertion; raise to 30 otherwise; never lower.
- (P1-03) The zero-offset test's name gives a filter that selects it alone. Every other zero-offset test still spins forever under the mutant.
- (Plan) The mutation command is `cargo test --workspace -- {filter}` with a 15-minute timeout, because Kūkulu 0.9.1 refuses `{filter}` placed before `--`.
- (P1-01) Writer design: `write_result_in(dir, name, value)` uses `create_new`, and `write_result` wraps it for `testdata/results/`. The runners are unchanged. The real-directory wrapper is tested through the name `divergences`, which exists as a directory there, so the test cannot damage a result.
- (P1-02) The strict corpus check is one helper in `manifest.rs`, shared by the lenient test, the `#[ignore]` strict test and five scratch-directory failure-path tests. The real corpora are never moved.
- (P1-02) The planner wrote CLAUDE.md's Commands line for the strict check; P1-02 confirms it.
- (P1-05) The new rule `xxh32-imports-no-crate-module` and a test hold the `xxh32.rs` row. README's owner-written Attestation text is kept, and the archived paths are added beside it.
- (P2-03) A smoke crash or divergence would block P2-03; there is no triage task. Because `make fuzz-smoke` exits zero on a crash, the task reads the five final lines.
- (P3-02) `docs/EVIDENCE.md` says `make fuzz-run` and `make bench` stand on 0.2.0's runs, with the decoder freeze as the reason.
- (P3-01) The CHANGELOG date is the UTC date of P3-01's commit.
- (Plan) Review rounds use the defaults: 3 non-converging, 6 hard.
- (Plan) New rules: `xxh32-imports-no-crate-module`, `results-writer-never-truncates`, `no-hardcoded-hang-seconds`, `no-literal-durations-in-decoder-tests` and `no-unarchived-attestation-path`. `single-magic-classifier` loses its `from`. 24 rules in all.
- (Interpretation, P1-03) `testdata/config.json` gained `test.hang_seconds` as the task specifies, although the flight notes say the config does not change.
- (Interpretation, P1-01 and P1-04) Mutant edits and temporary config values were applied with `sed` where the protocol names the Edit tool. The effect and the undo proofs are the same.
- (Interpretation, P3-02) The commit also carried `docs/PROGRESS.md`, swept in by `git add docs`. This is harmless.
- (Interpretation, push) Every phase-end push failed in the sandbox (`cannot run ssh`). The pipeline's own push carries the branch.

## Assumptions still in play

- `test.hang_seconds` = 10. It was **tuned and kept** in P1-04: the slowest healthy decode took 36 us over 14,446 runs, and the mutant failed by assertion at 2, 10 and 30 s. It is no longer a guess. The measurement is in `docs/DESIGN.md` Measurements.

## Spec issues

These come from PLAN.md. Neither review round added a new one. Proposed SPEC.md edits:

- §5.3's similarity block cannot be written "as given". Kūkulu 0.9.1 needs a `group` on each pair. Add `group` to both blocks, drop "When the tool takes one band", and update §9 Q4's resolution.
- §8's "the planner makes this a constraint rule" (the decoder freeze) cannot be a line-pattern constraint. It is a `verify` command that needs tag `v0.2.0` and checks commits only.
- Other zero-offset tests still hang under the zero-offset mutant: `zero_offset_is_rejected` in `block.rs`, `zero_offset_block_is_agree_through_its_named_normalization` in `diff.rs`, and the malformed and regression tests. Proposed for a later flight: give them the same thread guard. Both reviews said this still applies.
- "Block format, Offset" is not a heading of `docs/spec/lz4_Block_format.md`; the offset text is under "Compressed block format".
- `test.hang_seconds` has no row in §5.1. Add the row with P1-04's outcome.
- A test under `crates/cleanlz4/tests/` must read `testdata/config.json` without dependencies. It is resolved with a `std`-only reader plus an oracle-side cross-check.
- The writer refuses only when it writes, which is after the run, so a long fuzz run with a taken name loses its result. Proposed: each runner checks the name before starting.
- `make fuzz-smoke` exits zero when a target crashes. Both reviews said this still applies.
- §1's Done items ("every §7 command exits zero", "the fuzz campaign has run") conflict with §8 Phase 2's "no campaign, no benchmark".
- §8 Phase 1 does not say who writes CLAUDE.md's strict-check command line.
- "Docs agree with the code" was partly met already, and README names a published copy, `attestation/cleanlz4-0-2-0/`, that SPEC does not mention.
- §7's mutation command form `cargo test --workspace {filter}` is refused by Kūkulu 0.9.1. Use `cargo test --workspace -- {filter}`.
- Phase 0 "has three tasks", but the planner's rules add a phase-end task (P0-04).
- The prior-art trees of §5.3 were not checked by the planner, because the guard denies them. The owner confirms them.
- The archived 0.2.0 notes in CLAUDE.md speak in the present tense, and the planner may not edit them.

Known-gap candidates: none.

## Manual checks owed

All are NOT VERIFIED (human).

- **Phase 0:**
  - P0-03's conformance file matches 0.2.0's in `corpus_sha256` and in every category.
  - P0-01 checked the corpora, the tool versions and the decoder identity.
  - P0-02 checked `make check` and the offline fuzz build.
- **Phase 1:**
  - Read `results_writer_refuses_an_existing_file_and_keeps_its_bytes`, `corpus_files_on_disk_match_manifest_strict` and `offset_zero_in_the_first_match_is_the_zero_offset_error`.
  - Confirm from P1-03's log that the zero-offset test failed by assertion under the mutant.
  - Confirm that P1-04's decision follows its table.
- **Phase 2:** the P2-01 and P2-02 result files (2349/2349, and 144/144 with 0 panics), and P2-03's five smoke lines (0 crashes, 0 divergences).
- **Phase 3:**
  - Read `docs/SIMILARITY.md` per SPEC §5.3.
  - Verify the attestation bundle from a clean checkout on a second machine.
  - Mark the draft PR ready.

## Review history

- **Round 1: CHANGES REQUESTED.** 1 finding (two surviving mutants in the results writer, P1-01) and 1 fix task, R1-01 (sources: review 0, mutation 1, blocked 0). No recurrence.
- **Round 2: APPROVED.** 0 findings and 0 fix tasks. No recurrence: P1-01's finding did not reappear, and R1-01's tests killed both survivors plus a third mutant.
- **Notes-only approval:** round 2 approved with a `## Notes` section carried from round 1. The items flagged but not queued as work:
  - a duplicated plan path at `docs/EVIDENCE.md:147`;
  - two blank lines in `README.md` before `## Commands`;
  - the check-only phase-end tasks (and P2-03's build step) skipped `kukulu_verify`;
  - `sed` was used for mutants and temporary config values in P1-01 and P1-04;
  - scratch test dirs are left behind when an assertion fails;
  - every in-sandbox push failed (`cannot run ssh`).

## Pipeline friction

There are 7 entries in `.kukulu/feedback.jsonl`. The first six were logged on 2026-11-11, after the 0.2.0 flight; the last one is from this flight. They are listed in the order logged.

- controller / release: `kukulu_release` could not fast-forward main because the clean-room hooks append to `.kukulu/cleanroom/log.jsonl` on every tool call, and the guard forbids stashing it. It resolved the stale local PR #1 merge (aa84841) and refused with "no numbered entry". The operator had to stash the log and fast-forward by hand twice before v0.2.0 was released.
- controller / release: After a flight, `kukulu_release` needs the base branch checked out, but the hook-modified `.kukulu/cleanroom/log.jsonl` blocked leaving the build branch, and the guard refuses to stash it. The operator had to stash by hand twice. Because archiving removes that log from the base branch, the two stashes can never be popped back (modify/delete), so those entries are stranded.
- controller / misleading-refusal: With local main 76 commits behind origin, `kukulu_release` refused with "CHANGELOG.md at aa84841 has no numbered entry" (aa84841 is the previous flight's PR #1 merge). It should have said that the local base lacks the flight's merge commit, or that its own fast-forward failed. Finding the real cause took two extra round trips.
- controller / policy-default: The run policy said pr=draft, yet the default `policies.finalize` "auto" marked the PR ready and tried auto-merge on a repo that disallows it. The owner did not expect this for a headless run. Policies can only be set in `docs/kukulu.json`, which the planner must leave policies out of and the guard then protects, so an owner cannot set finalize durably except through SPEC text or a global or profile default, and none exists.
- controller / attestation: `verify-attestation` printed "implementer: the endpoint reported claude-sonnet-5-5; routing declared sonnet" as a note. But sonnet is an alias that resolves to claude-sonnet-5-5, which the owner confirms is intended. The verifier should resolve alias families and report a mismatch only when the reported model is outside the declared alias's family.
- controller / controller-instructions: The go-flight skill lists `subagent_type`, `prompt` and `model` for the Agent call but not the required `description` parameter, so the first stage spawn failed with InputValidationError. Also, archiving moves `.kukulu/feedback.jsonl` to `docs/flights/<slug>/feedback.jsonl`, so pull-feedback must read the archived files as well as the live one, or it misses a flight's stage-logged friction.
- plan / ambiguous-prompt: In clean-room mode the guard protects `docs/kukulu.json` once `docs/PLAN.md` exists, but the skill puts the dry run after all four files. A constraint or config problem the dry run finds could then no longer be fixed without deleting PLAN.md. The planner had to call `kukulu_plan_commit({dryRun:true})` with only kukulu.json on disk (it still loads the config and self-tests the rules) and write its own fixture checker. The skill could say to do that.

## Suggested CLAUDE.md additions

- `kukulu_verify` and `cargo test --workspace` must never run while the zero-offset mutant is applied, because the unit test `zero_offset_is_rejected` and others never return under it. Only `cargo test -p cleanlz4 --test block` is safe.
- The results writer refuses an existing name only after the whole run has finished, so a repeated `TASK` wastes the run. Check that the name is free first.
- Line-based tests over docs (`readme_and_evidence_give_the_archived_attestation_path`) work per line: a path and its `docs/flights/` archive path must share a line, so rewrapping Markdown can break them.
- `python3` is not installed; use `sed` or Node for scripted edits.
- `git add docs` sweeps `docs/PROGRESS.md` into a task commit; stage named files.

## Advisory mutation survivors

None. Round 2's three mutants were all killed, and round 1's two survivors were fixed by R1-01.

## Breaking call

Breaking: no — CHANGELOG.md's newest entry, `## [0.2.1]`, has no `### Breaking changes` section. The public API, the `Error` variants and the decoder source are unchanged.

## Contamination score

Verdict: independence supported on every separable metric

All six pairs were scored: 97 files, 6 skipped. `subject-vs-c` is read against the Rust-vs-C band (group `rust-vs-c`), and `subject-vs-indep` against the Rust-vs-Rust band (group `rust-vs-rust`).

| Pair | Metric | Score | c | Band |
|---|---|---|---|---|
| subject-vs-c | ngram_jaccard@5 | 0.034923664122137404 | -0.41023059298014286 | below negative |
| subject-vs-c | ngram_containment@5 | 0.11251152782047341 | 0.18688437858873258 | at or near negative |
| subject-vs-c | ngram_jaccard@10 | 0.0005568492457223854 | -0.22265326638346433 | below negative |
| subject-vs-c | ngram_containment@10 | 0.0027180627625401532 | -0.33369957726118804 | below negative |
| subject-vs-c | ident_jaccard | 0.01277139208173691 | 0.007085591004829785 | at or near negative |
| subject-vs-c | ident_match_rate_left | 0.0684931506849315 | 0.04740718711282272 | at or near negative |
| subject-vs-c | comment_jaccard | 0.0000701877522372346 | null | not separated |
| subject-vs-indep | ngram_jaccard@5 | 0.22453073506232984 | -0.0009634872201620449 | below negative |
| subject-vs-indep | ngram_containment@5 | 0.4817091915155241 | -0.020565410567334658 | below negative |
| subject-vs-indep | ngram_jaccard@10 | 0.052916564115185825 | 0.001611602178309473 | at or near negative |
| subject-vs-indep | ngram_containment@10 | 0.13281443044230293 | -0.0356162097880585 | below negative |
| subject-vs-indep | ident_jaccard | 0.07920792079207921 | 0.05056822623192597 | at or near negative |
| subject-vs-indep | ident_match_rate_left | 0.1917808219178082 | 0.12875455573708683 | at or near negative |
| subject-vs-indep | comment_jaccard | 0.0006782726656115759 | null | not separated |

The full rows for the control pairs are in `docs/SIMILARITY.md`.

## Attestation

- Directory: `docs/attestation/` (moves to `docs/flights/cleanlz4-0-2-1/attestation/` on archive).
- Manifest: `861c9e69d97c3fa5c87754eea1d750abca3b3ea3ee355fbf6cad65643dec162d`
- Signer fingerprint: `sha256:29eb2de703efe67ab50bf992d6c66c1e75d824010c727b1a76b0b336a5ed9f75`
- Result: `verify-attestation: PASS` (clean-room, container+proxy). All 12 checks passed. Commit `7bf17db`.
- Notes: 34 coverage gaps. The 17 plan-task commits P0-01 to P3-03 each have no trailer (`untrailed-commit`) and no signature (`unsigned-commit`). The verifier also printed a note that unsigned commits are expected under container+proxy.
- Evidence included: the four 0.2.1 result files under `testdata/results/`.
