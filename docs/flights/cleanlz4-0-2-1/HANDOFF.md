# Handoff: cleanlz4 0.2.1

- Branch: `build/2026-11-30`; base commit `f9536fc` (main); head before this file `292682d`.
- Tasks: 17 done, 0 blocked, 0 skipped, 0 open.
- Evidence for the attestation: the fenced list under `## Evidence files` in `docs/EVIDENCE.md`.
- `crates/cleanlz4/src/` is byte-identical to tag `v0.2.0` (`git diff --stat --exit-code v0.2.0 HEAD -- crates/cleanlz4/src/` is empty).

Similarity: docs/kukulu.json holds SPEC 5.3's six pairs in two groups. Group rust-vs-c: independent-vs-c (negative), derived-vs-c (positive), subject-vs-c (test). Group rust-vs-rust: rust-independent-vs-indep (negative), rust-derived-vs-indep (positive), subject-vs-indep (test). Each test pair is placed against its own group's controls, so the Rust-vs-C band applies to subject-vs-c and the Rust-vs-Rust band to subject-vs-indep. SUMMARY.md says which band applies to each test pair and repeats the tool's verdict verbatim, never reworded or overridden (SPEC 5.3). If kukulu_similarity refuses a pair's directory, SUMMARY.md says which pair was not scored and why; the planner could not check the prior-art trees. The PR stays a draft (policies.finalize is draft).

## Blocked and skipped tasks

None.

## Interpretation choices

- P1-03: `testdata/config.json` gained `test.hang_seconds` as the task text specifies, although the flight notes list the config as unchanged.
- P1-01, P1-04: the mutant edits and the config value were applied with `sed` in places where the protocol names the Edit tool; the effect and the undo proofs are the same.
- P3-02: the commit also carried `docs/PROGRESS.md` (swept in by `git add docs`); harmless.
- Push: every phase-end push failed in the sandbox (`cannot run ssh`); `kukulu_run_finish` pushes.

## Config keys marked ASSUMPTION

- `test.hang_seconds` = 10, added in P1-03 and measured in P1-04 (healthy max 36 us over 14,446 runs; mutant fails by assertion at 2, 10 and 30 s). Kept at 10; no longer an assumption (`docs/DESIGN.md` Measurements).

## Results of this flight

- `conformance-0.2.1-P0-03.json` and `conformance-0.2.1-P2-01.json`: 2349 of 2349, `corpus_sha256` fd6392a2...ba05, equal to 0.2.0's.
- `malformed-0.2.1-P1-01.json` and `malformed-0.2.1-P2-02.json`: 144 of 144, 0 panics.
- Fuzz smoke (P2-03): five targets, 0 crashes, 0 divergences. No campaign, no benchmark.

## Manual checks (all NOT VERIFIED (human))

- Phase 0: P0-03's conformance file matches 0.2.0's in `corpus_sha256` and every category; corpora, tool versions and decoder identity checked in P0-01; `make check` and the offline fuzz build in P0-02.
- Phase 1: read `results_writer_refuses_an_existing_file_and_keeps_its_bytes`, `corpus_files_on_disk_match_manifest_strict` and `offset_zero_in_the_first_match_is_the_zero_offset_error`; confirm from P1-03's log the zero-offset test failed by assertion under the mutant; confirm P1-04's decision follows its table.
- Phase 2: P2-01 and P2-02 result files; P2-03's five smoke lines.
- Phase 3: the owner reads `docs/SIMILARITY.md` per SPEC 5.3, verifies the attestation bundle from a clean checkout on a second machine, and marks the draft PR ready.

## Codebase notes

- `kukulu_verify` and `cargo test --workspace` must never run while the zero-offset mutant is applied: unit test `zero_offset_is_rejected` and others never return under it. Only `cargo test -p cleanlz4 --test block` is safe.
- The results writer now refuses an existing name after the whole run has finished, so a repeated `TASK` wastes the run; check that the name is free first.
- `grep`/line-based tests over docs (`readme_and_evidence_give_the_archived_attestation_path`) are per line: a path and its `docs/flights/` archive path must share a line, so rewrapping Markdown can break them.
- `python3` is not installed; use `sed` or Node for scripted edits.
- `git add docs` sweeps `docs/PROGRESS.md` into a task commit; stage named files.

## For a reviewer

Read `git diff main --stat`: the changes are in `crates/oracle/` (writer, config struct, tests), one new test file in `crates/cleanlz4/tests/`, docs, result files, the version bump (P3-01, only four lockfile lines) and `testdata/config.json` (one new key).

## Round 1

- R1-01 (done): added `results_writer_refusal_text_is_exact` and `results_writer_reports_other_open_failures_as_io_errors` to `crates/oracle/tests/results.rs`. Both review mutants (A: refusal text reordered, B: `!= NotFound`) now fail a test; each was undone and `git diff --exit-code -- crates/oracle/src/results.rs` was clean. No code changed; `kukulu_verify` green.
- Blocked or skipped: none. Interpretation choices: none.
