# Review: cleanlz4 0.2.1 flight
Round: 1

**Verdict: CHANGES REQUESTED**

Branch `build/2026-11-30` against base `f9536fc` (main). This review covers 17 tasks, all done, with none blocked or skipped. I read every task commit with `git show`, checked it against its PLAN task and the SPEC sections it cites, and ran `kukulu_verify` myself. It was green on all 24 constraint rules, with no fixture failures, and on all nine verify commands, including `git diff --stat --exit-code v0.2.0 HEAD -- crates/cleanlz4/src/`. I also ran `cargo test -p oracle --test manifest -- --ignored` (1 passed) and the archived 0.2.0 bundle's verify command (`verify-attestation: PASS`).

## Findings

### 1. Category 3 (tests): two surviving mutants in the results writer. Task P1-01.

`crates/oracle/src/results.rs:125-127`. I ran seven mutants against this file with the targeted command and the filter `results_writer write_result_refuses`. Five were killed and two survived:

- **Survivor A**, the message format. Replacing `"{}: result file already exists; not overwritten"` with `"result file already exists; not overwritten{}"` survives. Both message tests only check `contains(path)` and `contains("already exists")`. Nothing holds the format PLAN P1-01 specifies, `<path>: result file already exists; not overwritten`, which is the line the runner prints on stderr and the line P1-01's log quotes.
- **Survivor B**, the error-kind branch. Replacing `if e.kind() == std::io::ErrorKind::AlreadyExists {` with `if e.kind() != std::io::ErrorKind::NotFound {` survives. No test opens a path that fails for a reason other than an existing name. A writer that reports every I/O failure (permission denied, a parent that is not a directory, and so on) as "already exists; not overwritten" passes the suite. That misreport would send an operator chasing a name collision that is not there. PLAN P1-01 says any other failure is `<path>: <the io error>`.
- **Killed:** `create_new` replaced by `create(true).truncate(true)`; the trailing newline dropped; `create_dir_all` deleted; the written text trimmed.

What breaks: a later edit to the message or to the branch keeps CI green while breaking the stderr contract that SPEC §5.4 ("exits non-zero and names the path") and P1-01 rely on.

Minimal fix: two tests in `crates/oracle/tests/results.rs`.

1. Assert that the refused write's `Err` equals `format!("{}: result file already exists; not overwritten", dir.join(name).display())` exactly.
2. Write into a scratch directory where `file_name` goes through a regular file (for example, create `plain` as a file, then `write_result_in(&dir, "plain/x.json", …)`). The `Err` must start with the path's `display()` text and a colon, and must not contain `already exists`.

No change to `results.rs` is expected unless a test shows a defect. Fix task R1-01.

## Spec issues

None new. PLAN.md's `## Spec issues` stands as written. Two of its entries matter here. Other zero-offset tests still hang under the mutant (I confirmed the new test fails by assertion in 10.00 s under the targeted mutant). And `make fuzz-smoke` exits zero on a crash.

Known-gap candidates: none. `kukulu_status` reported `cleanroom.denied` 0. The log since the flight start has no denial and no workaround. The implementer used `sed` only on unprotected paths, and `python3` once, which failed. I found no read under `~/.cargo/registry`, `~/.cargo/git` or `target/**/build/`, no network, no `git clean -x`, no `make fuzz-run`, no `make bench` and no `make manifest-corpora`.

## Manual checks still owed

Copied from HANDOFF.md, all NOT VERIFIED (human):

- Phase 0: P0-03's conformance file matches 0.2.0's in `corpus_sha256` and every category. P0-01 checked the corpora, the tool versions and the decoder identity. P0-02 checked `make check` and the offline fuzz build. (I confirmed both 0.2.1 conformance files equal `conformance-P2-01.json` apart from `task`.)
- Phase 1: read `results_writer_refuses_an_existing_file_and_keeps_its_bytes`, `corpus_files_on_disk_match_manifest_strict` and `offset_zero_in_the_first_match_is_the_zero_offset_error`. Confirm from P1-03's log that the zero-offset test failed by assertion under the mutant. Confirm that P1-04's decision follows its table.
- Phase 2: the P2-01 and P2-02 result files, and P2-03's five smoke lines.
- Phase 3: the owner reads `docs/SIMILARITY.md` per SPEC §5.3, verifies the attestation bundle from a clean checkout on a second machine, and marks the draft PR ready.

## Notes

- `docs/EVIDENCE.md:147` names the 0.1.0 plan path twice in a row ("its plan is `docs/flights/cleanlz4/PLAN.md` … The 0.1.0 rows' plan is `docs/flights/cleanlz4/PLAN.md`"). Readability only.
- `README.md` has two blank lines after the 0.2.1 attestation sentence (line 84 onward), before `## Commands`.
- Several tasks skipped the `kukulu_verify` call their Verification line names:
    - the phase-end tasks P0-04, P1-06, P2-04 and P3-03;
    - P2-03's step 1 fuzz build, where the implementer relied on P1-03's build and `make fuzz-smoke`'s own rebuild.

  Every one of these is a check-only task that changed no file, and my own `kukulu_verify` on HEAD is green, so nothing is lost.
- In P1-01 and P1-04 the implementer applied mutants and the temporary config values with `sed` rather than the Edit tool. HANDOFF discloses this, and the undo proofs are in the log. In P1-03 the implementer used the Edit tool as the protocol says.
- The new scratch-directory tests in `results.rs` and `manifest.rs` leave their directory in the temp dir when an assertion fails before cleanup. The names carry the process id, so nothing collides.
- Clean-room log timings are consistent with the work claimed. The P1-04 load loop ran about 86 s alongside `cargo test --workspace`, the mutant runs took about 45 s in total, and the fuzz smoke took about 137 s.
