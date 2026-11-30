use oracle::config::repo_root;

fn read(rel: &str) -> String {
    std::fs::read_to_string(repo_root().join(rel)).expect(rel)
}

#[test]
fn module_map_row_for_xxh32_says_core_and_std() {
    let claude = read("CLAUDE.md");
    let rows: Vec<&str> = claude
        .lines()
        .filter(|l| l.starts_with("| `crates/cleanlz4/src/xxh32.rs`"))
        .collect();
    assert_eq!(rows.len(), 1, "{rows:?}");
    let last = rows[0]
        .trim_end()
        .trim_end_matches('|')
        .rsplit('|')
        .next()
        .expect("cell")
        .trim();
    assert_eq!(last, "`core`, `std`");
    let src = read("crates/cleanlz4/src/xxh32.rs");
    for line in src.lines() {
        if line.trim() == "use super::*;" {
            continue;
        }
        assert!(
            !line.contains("crate::") && !line.contains("super::"),
            "{line}"
        );
    }
}

#[test]
fn readme_and_evidence_give_the_archived_attestation_path() {
    for file in ["README.md", "docs/EVIDENCE.md"] {
        let text = read(file);
        assert!(
            text.contains("docs/flights/cleanlz4-0-2-0/attestation/"),
            "{file}"
        );
        for line in text.lines() {
            assert!(
                !line.contains("docs/attestation") || line.contains("docs/flights/"),
                "{file}: {line}"
            );
        }
    }
}
