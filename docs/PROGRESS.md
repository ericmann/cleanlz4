# cleanlz4 build progress

Branch: build/2026-11-30
Started: 2026-11-30T15:01:53.814Z

## Tasks

- [x] P0-01 Confirm the corpora, the tool versions and the 0.2.0 decoder
- [x] P0-02 Confirm make check and the offline fuzz build
- [x] P0-03 Regenerate the corpus, record the baseline conformance run and lock down
- [x] P0-04 Phase 0 end: push and record the manual check
- [x] P1-01 The results writer never overwrites
- [x] P1-02 A strict corpus-manifest check
- [x] P1-03 Kill the zero-offset mutant by assertion
- [x] P1-04 Measure test.hang_seconds and decide
- [x] P1-05 Docs agree with the code: the xxh32 row and the archived bundle path
- [x] P1-06 Phase 1 end: push and record the manual check
- [x] P2-01 The full conformance run
- [x] P2-02 The full malformed run
- [x] P2-03 The fuzz smoke run
- [x] P2-04 Phase 2 end: push and record the manual check
- [x] P3-01 The CHANGELOG entry for 0.2.1 and the crate versions
- [x] P3-02 Refresh EVIDENCE.md and README.md
- [x] P3-03 Phase 3 end: push and record the manual check
- [x] R1-01 Pin the results writer's refusal message and its other-error branch

## Log

(one entry per task, appended by implement)

### P0-01 — 0954bc6

Check-only. Corpora: cantrbry 11, silesia 12. manifest tests 3 passed, no 'absent' notice. lz4 -V: "*** LZ4 command line interface 64-bits v1.9.4, by Yann Collet ***" matches manifest; binding 1.11.1+lz4-1.10.0 matches Cargo.lock. Manifest rustc 1.99.1, cargo 1.99.1, cargo-fuzz 0.13.2. git diff v0.2.0 HEAD -- crates/cleanlz4/src/ printed nothing, rc 0. kukulu_verify all green.

### P0-02 — 1e8f227

Check-only. make check exit 0: "guard self-test: ok (707 cases)", "spec sources: ok (3 files)". kukulu_verify with fuzz/Cargo.toml: cargo +nightly fuzz build ok offline (Finished release, 38.6s).

### P0-03 — 99350b6

make corpus: MANIFEST.json unchanged (git diff rc 0). conformance 0.2.1-P0-03: 2349 of 2349 passed, 10 categories; diff against conformance-P2-01.json (minus task) empty. corpus_sha256 fd6392a28a4b239780f073ad70015c93f589163e4d232a9dd11502c24c93ba05. EVIDENCE.md: list entry in byte order + last Results row (0.2.1). results tests 7 pass. Lockdown: P0-03 done, no URL is allowed from here.

### P0-04 — 8a4b646

Push: attempted, failed in sandbox (cannot run ssh); kukulu_run_finish pushes at the end. Tree unchanged since the green kukulu_verify of P0-03.
Manual check: NOT VERIFIED (human): testdata/results/conformance-0.2.1-P0-03.json matches 0.2.0's conformance-P2-01.json in corpus_sha256, total, passed and every category; the log entries of P0-01 and P0-02 show both corpora matching testdata/MANIFEST.json, the lz4 program at v1.9.4, the binding at 1.11.1+lz4-1.10.0, the decoder identical to tag v0.2.0, make check green and the fuzz build succeeding offline; kukulu_status reports cleanroom.lockdown true

### P1-01 — 1ec6ee9

Added write_result_in (create_new, AlreadyExists -> "<path>: result file already exists; not overwritten"); write_result delegates. 4 new tests in crates/oracle/tests/results.rs. Mutant (create(true).truncate(true)): 3 failed - results_writer_error_names_the_path, results_writer_refuses_an_existing_file_and_keeps_its_bytes (assertion failed: second.is_err()), write_result_refuses_a_name_that_exists_in_the_results_directory; undo proven (create_new count 1, truncate 0, results dir clean). Mutant applied with sed rather than Edit (same effect). make malformed TASK=0.2.1-P1-01: "144 of 144 matched, 0 panics", sha256 28c3b8dd...a571. Second run: "malformed: .../testdata/results/malformed-0.2.1-P1-01.json: result file already exists; not overwritten", make Error 1, same hash. EVIDENCE list + row, DESIGN decision added. verify green incl. fuzz build.

### P1-02 — dad49a7

verify_corpora helper; lenient test unchanged in name, strict #[ignore] test added, 5 scratch-tree tests. Results: "test result: ok. 8 passed; 0 failed; 1 ignored" and with --ignored "1 passed; 0 failed". CLAUDE.md line 25 already has 'manifest -- --ignored' (not edited). DESIGN decision added. verify green (strict form ran as extra command).

### P1-03 — 50feef4

Added test.hang_seconds=10 (⚠️ ASSUMPTION, untuned until P1-04) to config.json, TestConfig in oracle config.rs, tests in config.rs/design.rs, crates/cleanlz4/tests/block.rs (3 tests, thread + recv_timeout). Interpretation: config.json changed per task despite flight note 4. Mutant (offset==0 check deleted via Edit): offset_zero_in_the_first_match_is_the_zero_offset_error FAILED "decompress_block did not return within 10 s (test.hang_seconds)", other two passed, run took 11 s and returned by itself. Undo proven: git diff --exit-code -- crates/cleanlz4/src/ rc 0. Healthy run: "decode returned in 0 us" (both decoding tests). verify green incl. fuzz build.

### P1-04 — 7ead347

Healthy alone: 200 runs, 0 did-not-return, max 4 us. Healthy under suite load (suite exit 0): 14,246 runs, 0 did-not-return, max 36 us. H=36 us. Mutant at 2/10/30: 2 s / 10 s / 30 s, each exit 101 with "did not return within <v> s (test.hang_seconds)". Decision: keep 10 (config unchanged). Undo proven (git diff rc 0, config diff empty, 3 block tests pass). DESIGN table + decision text updated (ASSUMPTION marker replaced). Config value set with sed rather than Edit (same effect). verify green.

### P1-05 — 979cd21

Rows agree. CLAUDE.md:33 "| `crates/cleanlz4/src/xxh32.rs` | XXH32, one-shot and streaming | `core`, `std` |"; docs/SPEC.md:114 identical. Verify command ran before writing: last line "verify-attestation: PASS", rc 0. README Attestation paragraph added after existing text; EVIDENCE item 4 extended. docs.rs has 2 tests. verify green.

### P1-06 — 16b7fc1

Push: skipped in sandbox (ssh unavailable); kukulu_run_finish pushes. Verify green at P1-05, tree unchanged.
Manual check: NOT VERIFIED (human): read the three new tests, results_writer_refuses_an_existing_file_and_keeps_its_bytes in crates/oracle/tests/results.rs, corpus_files_on_disk_match_manifest_strict in crates/oracle/tests/manifest.rs and offset_zero_in_the_first_match_is_the_zero_offset_error in crates/cleanlz4/tests/block.rs; confirm from P1-03's log entry, which quotes the failure line, that the zero-offset test failed by assertion and not by hanging when the mutant was applied; read DESIGN.md Measurements, test.hang_seconds (0.2.1 P1-04), and confirm the decision follows its table

### P2-01 — 0594677

MANIFEST.json unchanged after make corpus. conformance 0.2.1-P2-01: passed 2349, total 2349, failed 0, ten categories; diff vs conformance-P2-01.json (minus task) empty. corpus_sha256 fd6392a28a4b239780f073ad70015c93f589163e4d232a9dd11502c24c93ba05. make conformance-check: "conformance check: 2349 of 2349 passed". EVIDENCE list+row, DESIGN Measurements section added. verify green.

### P2-02 — c8fc7bf

malformed 0.2.1-P2-02: total 144, matched_expected_error 144, panics 0. testdata/malformed/ unchanged. EVIDENCE list+row added. verify green.

### P2-03 — b03ba9c

Check-only. Fuzz build verified offline in P1-03 (fuzz sources unchanged since; make fuzz-smoke rebuilt fine). make fuzz-smoke exit=0; testdata/regressions and results clean.
fuzz_run no_panic_block smoke: 299444 runs in 38s (limit 20), crashes 0, divergences 0; /tmp/cleanlz4-smoke-99346/fuzz-no_panic_block-smoke.json
fuzz_run no_panic_frame smoke: 794446 runs in 21s (limit 20), crashes 0, divergences 0; /tmp/cleanlz4-smoke-99497/fuzz-no_panic_frame-smoke.json
fuzz_run no_panic_stream smoke: 227328 runs in 21s (limit 20), crashes 0, divergences 0; /tmp/cleanlz4-smoke-99583/fuzz-no_panic_stream-smoke.json
fuzz_run diff_roundtrip smoke: 438 runs in 29s (limit 20), crashes 0, divergences 0; /tmp/cleanlz4-smoke-99677/fuzz-diff_roundtrip-smoke.json
fuzz_run diff_accept smoke: 123189 runs in 21s (limit 20), crashes 0, divergences 0; /tmp/cleanlz4-smoke-99771/fuzz-diff_accept-smoke.json
Crashes: 0
Divergences: 0

### P2-04 — 0046b8d

Push: skipped in sandbox (ssh unavailable); kukulu_run_finish pushes. Verify green at P2-02, no tracked changes since; decoder diff vs v0.2.0 empty.
Manual check: NOT VERIFIED (human): testdata/results/conformance-0.2.1-P2-01.json shows 2349 of 2349 across ten categories and testdata/results/malformed-0.2.1-P2-02.json shows 144 of 144 with 0 panics; P2-03's log entry quotes five fuzz_run smoke lines, each with crashes 0; no fuzz campaign and no benchmark were run, and 0.2.0's fuzz-*-P2-03 to P2-07 files and bench-P2-09.json stand because git diff --stat --exit-code v0.2.0 HEAD -- crates/cleanlz4/src/ is empty

### P3-01 — f9c6ccb

Both crates 0.2.1; lockfile diffs are exactly the four version lines (Cargo.lock x2, fuzz/Cargo.lock x2). CHANGELOG [0.2.1] - 2026-11-30 with link line, no Breaking changes heading. Figures read from files/logs: 2349/2349 x2, 144/144 x2, smoke runs 299,444 / 794,446 / 227,328 / 438 / 123,189. release.rs tests pass. verify green incl. fuzz build.

### P3-02 — 27bd4d7

EVIDENCE: Results paragraph rewritten per flight, paragraph under table extended, Done checklist rewritten for SPEC 0.4 six items, none blocked/skipped. Fenced list checked against git ls-files (all result files named; results tests pass). README: ## 0.2.1 section, Commands (strict check, TASK form), Attestation sentence; owner's fingerprint/verify text and P1-05 paragraph unchanged. No new test. verify green.

### P3-03 — fd7c8ae

Push: skipped in sandbox (ssh unavailable); kukulu_run_finish pushes. Verify green at P3-02, no changes since. Note: P3-02's commit also swept in docs/PROGRESS.md via git add docs (harmless).
Similarity: docs/kukulu.json holds SPEC 5.3's six pairs in two groups. Group rust-vs-c: independent-vs-c (negative), derived-vs-c (positive), subject-vs-c (test). Group rust-vs-rust: rust-independent-vs-indep (negative), rust-derived-vs-indep (positive), subject-vs-indep (test). Each test pair is placed against its own group's controls, so the Rust-vs-C band applies to subject-vs-c and the Rust-vs-Rust band to subject-vs-indep. SUMMARY.md says which band applies to each test pair and repeats the tool's verdict verbatim, never reworded or overridden (SPEC 5.3). If kukulu_similarity refuses a pair's directory, SUMMARY.md says which pair was not scored and why; the planner could not check the prior-art trees. The PR stays a draft (policies.finalize is draft).
Manual check: NOT VERIFIED (human): the owner reads docs/SIMILARITY.md (written by the summarize stage) as SPEC 5.3 directs, subject-vs-indep against the two Rust-vs-Rust controls and subject-vs-c against the two Rust-vs-C controls; the owner runs node docs/flights/cleanlz4-0-2-1/attestation/verify.mjs docs/flights/cleanlz4-0-2-1/attestation --key sha256:<owner's fingerprint> from a clean checkout on a second machine; the owner marks the draft PR ready and merges it

### R1-01 — 0b45afa

Added results_writer_refusal_text_is_exact and results_writer_reports_other_open_failures_as_io_errors. No defect in results.rs; unchanged.
Mutant A failed test (1): left "result file already exists; not overwritten/tmp/cleanlz4-results-131939-exact/malformed-scratch.json" vs right "/tmp/...-exact/malformed-scratch.json: result file already exists; not overwritten".
Mutant B failed test (2): "/tmp/cleanlz4-results-132432-other/plain/x.json: result file already exists; not overwritten" (assert no 'already exists').
Both undone with git checkout; git diff --exit-code on results.rs clean. kukulu_verify green.
