# Review: cleanlz4 0.2.1 flight
Round: 2

**Verdict: APPROVED**

Branch `build/2026-11-30` against base `f9536fc` (main). Round 1 reviewed all 17 plan tasks commit by commit and queued one fix task, R1-01. This round covers R1-01 (commit `0b45afa`), the only work since the last review commit `1c19dfa`. It changed `crates/oracle/tests/results.rs` (32 added lines) and the pipeline documents. All 18 tasks are done, and none is blocked or skipped.

## What I checked

- **R1-01 diff.** The commit adds two tests and changes no source file.
    - `results_writer_refusal_text_is_exact` asserts that the refused write's `Err` equals `"<path>: result file already exists; not overwritten"` exactly. This is the format PLAN P1-01 specifies.
    - `results_writer_reports_other_open_failures_as_io_errors` opens `plain/x.json` where `plain` is a regular file. The open fails with "Not a directory" and reaches the `else` branch of `write_result_in` (`crates/oracle/src/results.rs:130-132`). The test asserts that the error starts with `<path>: ` and does not contain `already exists`.

  Both tests match what round 1's finding asked for.
- **`kukulu_verify`.** All 24 constraint rules are green, with no fixture failures and no hits. All nine verify commands are green, including `cargo test --workspace` (13 tests in `results.rs`) and `git diff --stat --exit-code v0.2.0 HEAD -- crates/cleanlz4/src/` (empty).
- **Mutation (round 2: only files of the last fix round).** I mutated `crates/oracle/src/results.rs`, the file the new tests in `crates/oracle/tests/results.rs` hold. I used the targeted command with filter `results_writer write_result_refuses` and `confirmKill`.

  | Mutant | Result |
  |---|---|
  | Round 1's survivor A: format `"result file already exists; not overwritten{}"` | killed by `results_writer_refusal_text_is_exact` (results.rs:243), confirmed |
  | Round 1's survivor B: `e.kind() != std::io::ErrorKind::NotFound` | killed by `results_writer_reports_other_open_failures_as_io_errors` (results.rs:264), confirmed |
  | The `else` branch drops the path prefix (`format!("{e}")`) | killed by `results_writer_reports_other_open_failures_as_io_errors` (results.rs:260), confirmed |

  Nothing survived.
- **Whole-branch invariants re-checked.**
    - `git diff main --stat -- testdata/ Cargo.lock fuzz/Cargo.lock` shows the same seven files as in round 1:
        - the four new 0.2.1 result files;
        - the four lockfile `version` lines;
        - `testdata/config.json`'s one planned key, `test.hang_seconds`, from P1-03.
    - Neither `.gitignore` nor `.gitattributes` changed.
- **PR checks.** `kukulu_status` reports `prChecks` as `unknown: no checks reported on the 'build/2026-11-30' branch`. That is not a finding. The phase-end pushes failed in the sandbox, so no CI has run.
- **Clean-room log since `1c19dfa`.** `cleanroom.denied` is 0, and no entry is denied.
    - The implementer applied both mutants with the Edit tool, as the mutant protocol says.
    - It undid them with `git checkout -- crates/oracle/src/results.rs` and proved each undo with `git diff --exit-code`.
    - It read nothing under `~/.cargo/registry`, `~/.cargo/git` or `target/**/build/`, and used no network.

## Findings

None.

## Spec issues

None new. PLAN.md's `## Spec issues` stands as written. Two of its entries still apply:

- Other zero-offset tests still hang under the zero-offset mutant.
- `make fuzz-smoke` exits zero on a crash.

Known-gap candidates: none.

## Manual checks still owed

Copied from HANDOFF.md, all NOT VERIFIED (human):

- Phase 0: P0-03's conformance file matches 0.2.0's in `corpus_sha256` and every category. P0-01 checked the corpora, the tool versions and the decoder identity. P0-02 checked `make check` and the offline fuzz build.
- Phase 1: read `results_writer_refuses_an_existing_file_and_keeps_its_bytes`, `corpus_files_on_disk_match_manifest_strict` and `offset_zero_in_the_first_match_is_the_zero_offset_error`. Confirm from P1-03's log that the zero-offset test failed by assertion under the mutant. Confirm that P1-04's decision follows its table.
- Phase 2: the P2-01 and P2-02 result files, and P2-03's five smoke lines.
- Phase 3: the owner reads `docs/SIMILARITY.md` per SPEC §5.3, verifies the attestation bundle from a clean checkout on a second machine, and marks the draft PR ready.

## Notes

These notes are carried from round 1. They are advisory only.

- `docs/EVIDENCE.md:147` names the 0.1.0 plan path twice in a row. Readability only.
- `README.md` has two blank lines after the 0.2.1 attestation sentence, before `## Commands`.
- The phase-end tasks P0-04, P1-06, P2-04 and P3-03 skipped their `kukulu_verify` call, and so did P2-03's fuzz-build step. All are check-only tasks that changed no file, and `kukulu_verify` on HEAD is green.
- In P1-01 and P1-04 the implementer applied mutants and temporary config values with `sed` rather than the Edit tool. HANDOFF discloses this, and the log has the undo proofs.
- The scratch-directory tests in `results.rs` and `manifest.rs`, including R1-01's two new tests, leave their temp directory behind when an assertion fails before cleanup. The names carry the process id, so nothing collides.
- Every push in the flight failed in the sandbox (`cannot run ssh`). The branch reaches `origin` only through the pipeline's own push.
