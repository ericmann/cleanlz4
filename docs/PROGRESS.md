# cleanlz4 build progress

Branch: build/2026-11-30
Started: 2026-11-30T15:01:53.814Z

## Tasks

- [x] P0-01 Confirm the corpora, the tool versions and the 0.2.0 decoder
- [x] P0-02 Confirm make check and the offline fuzz build
- [x] P0-03 Regenerate the corpus, record the baseline conformance run and lock down
- [ ] P0-04 Phase 0 end: push and record the manual check
- [ ] P1-01 The results writer never overwrites
- [ ] P1-02 A strict corpus-manifest check
- [ ] P1-03 Kill the zero-offset mutant by assertion
- [ ] P1-04 Measure test.hang_seconds and decide
- [ ] P1-05 Docs agree with the code: the xxh32 row and the archived bundle path
- [ ] P1-06 Phase 1 end: push and record the manual check
- [ ] P2-01 The full conformance run
- [ ] P2-02 The full malformed run
- [ ] P2-03 The fuzz smoke run
- [ ] P2-04 Phase 2 end: push and record the manual check
- [ ] P3-01 The CHANGELOG entry for 0.2.1 and the crate versions
- [ ] P3-02 Refresh EVIDENCE.md and README.md
- [ ] P3-03 Phase 3 end: push and record the manual check

## Log

(one entry per task, appended by implement)

### P0-01 — 0954bc6

Check-only. Corpora: cantrbry 11, silesia 12. manifest tests 3 passed, no 'absent' notice. lz4 -V: "*** LZ4 command line interface 64-bits v1.9.4, by Yann Collet ***" matches manifest; binding 1.11.1+lz4-1.10.0 matches Cargo.lock. Manifest rustc 1.99.1, cargo 1.99.1, cargo-fuzz 0.13.2. git diff v0.2.0 HEAD -- crates/cleanlz4/src/ printed nothing, rc 0. kukulu_verify all green.

### P0-02 — 1e8f227

Check-only. make check exit 0: "guard self-test: ok (707 cases)", "spec sources: ok (3 files)". kukulu_verify with fuzz/Cargo.toml: cargo +nightly fuzz build ok offline (Finished release, 38.6s).

### P0-03 — 99350b6

make corpus: MANIFEST.json unchanged (git diff rc 0). conformance 0.2.1-P0-03: 2349 of 2349 passed, 10 categories; diff against conformance-P2-01.json (minus task) empty. corpus_sha256 fd6392a28a4b239780f073ad70015c93f589163e4d232a9dd11502c24c93ba05. EVIDENCE.md: list entry in byte order + last Results row (0.2.1). results tests 7 pass. Lockdown: P0-03 done, no URL is allowed from here.
