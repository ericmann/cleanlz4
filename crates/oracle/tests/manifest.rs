use oracle::config::repo_root;
use oracle::manifest::{sha256_hex, Manifest};

fn is_hex64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

#[test]
fn manifest_lists_both_corpora_with_hashes() {
    let m = Manifest::load().expect("manifest");
    assert_eq!(m.corpora.len(), 2);
    let urls: Vec<&str> = m.corpora.iter().map(|c| c.url.as_str()).collect();
    assert!(urls.contains(&"https://corpus.canterbury.ac.nz/resources/cantrbry.tar.gz"));
    assert!(urls.contains(&"https://sun.aei.polsl.pl/~sdeor/corpus/silesia.zip"));
    for c in &m.corpora {
        assert!(is_hex64(&c.sha256));
        assert!(c.bytes > 0);
        assert!(!c.files.is_empty());
        for f in &c.files {
            assert!(is_hex64(&f.sha256));
            assert!(f.bytes > 0);
        }
    }
}

#[test]
fn manifest_records_tool_versions() {
    let m = Manifest::load().expect("manifest");
    assert_eq!(m.version, 1);
    assert!(!m.tools.oracle_binding.crate_name.is_empty());
    assert!(!m.tools.oracle_binding.version.is_empty());
    assert!(!m.tools.lz4_cli.is_empty());
    assert!(m.tools.rustc.starts_with("rustc"));
    assert!(m.tools.cargo.starts_with("cargo"));
    assert!(!m.tools.cargo_fuzz.is_empty());
}

/// Check every file of `manifest` under `base`; the number of files, or the first problem.
fn verify_corpora(base: &std::path::Path, manifest: &Manifest) -> Result<usize, String> {
    if !base.is_dir() {
        return Err(format!("{}: not a directory", base.display()));
    }
    let mut checked = 0;
    for c in &manifest.corpora {
        let dir = base.join(if c.name == "canterbury" {
            "cantrbry"
        } else {
            "silesia"
        });
        if !dir.is_dir() {
            return Err(format!("{}: not a directory", dir.display()));
        }
        for f in &c.files {
            let path = dir.join(&f.name);
            let data = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            if data.len() as u64 != f.bytes {
                return Err(format!(
                    "{}: {} bytes, manifest says {}",
                    path.display(),
                    data.len(),
                    f.bytes
                ));
            }
            if sha256_hex(&data) != f.sha256 {
                return Err(format!(
                    "{}: SHA-256 differs from the manifest",
                    path.display()
                ));
            }
            checked += 1;
        }
    }
    Ok(checked)
}

#[test]
fn corpus_files_on_disk_match_manifest() {
    let base = repo_root().join("testdata").join("corpora");
    if !base.exists() {
        println!("testdata/corpora/ absent: nothing to check");
        return;
    }
    let m = Manifest::load().expect("manifest");
    verify_corpora(&base, &m).expect("corpora match the manifest");
}

#[test]
#[ignore = "needs testdata/corpora/; run with -- --ignored"]
fn corpus_files_on_disk_match_manifest_strict() {
    let base = repo_root().join("testdata").join("corpora");
    let m = Manifest::load().expect("manifest");
    let n = verify_corpora(&base, &m).expect("corpora match the manifest");
    let listed: usize = m.corpora.iter().map(|c| c.files.len()).sum();
    assert!(n > 0);
    assert_eq!(n, listed);
}

fn file_entry(name: &str, data: &[u8]) -> oracle::manifest::FileEntry {
    oracle::manifest::FileEntry {
        name: name.into(),
        sha256: sha256_hex(data),
        bytes: data.len() as u64,
    }
}

fn corpus(name: &str, files: Vec<oracle::manifest::FileEntry>) -> oracle::manifest::Corpus {
    oracle::manifest::Corpus {
        name: name.into(),
        url: String::new(),
        sha256: String::new(),
        bytes: 0,
        fetched_at: String::new(),
        files,
    }
}

fn small_manifest() -> Manifest {
    let mut m = Manifest::load().expect("manifest");
    m.corpora = vec![
        corpus(
            "canterbury",
            vec![file_entry("a.txt", b"alpha"), file_entry("b.txt", b"beta")],
        ),
        corpus("silesia", vec![file_entry("c.bin", b"gamma")]),
    ];
    m
}

/// A scratch tree that matches `small_manifest`, with the tag in its name.
fn scratch_tree(tag: &str) -> std::path::PathBuf {
    let base = std::env::temp_dir().join(format!("cleanlz4-corpora-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(base.join("cantrbry")).expect("mkdir");
    std::fs::create_dir_all(base.join("silesia")).expect("mkdir");
    std::fs::write(base.join("cantrbry").join("a.txt"), b"alpha").expect("write");
    std::fs::write(base.join("cantrbry").join("b.txt"), b"beta").expect("write");
    std::fs::write(base.join("silesia").join("c.bin"), b"gamma").expect("write");
    base
}

#[test]
fn strict_corpus_check_passes_on_a_matching_tree() {
    let base = scratch_tree("ok");
    assert_eq!(verify_corpora(&base, &small_manifest()), Ok(3));
    std::fs::remove_dir_all(&base).expect("cleanup");
}

#[test]
fn strict_corpus_check_fails_when_the_corpora_directory_is_absent() {
    let base = std::env::temp_dir().join(format!("cleanlz4-corpora-{}-absent", std::process::id()));
    let err = verify_corpora(&base, &small_manifest()).expect_err("absent");
    assert!(err.contains(&base.display().to_string()), "{err}");
}

#[test]
fn strict_corpus_check_fails_when_one_corpus_directory_is_absent() {
    let base = scratch_tree("onedir");
    std::fs::remove_dir_all(base.join("silesia")).expect("rm");
    let err = verify_corpora(&base, &small_manifest()).expect_err("absent");
    assert!(err.contains("silesia"), "{err}");
    std::fs::remove_dir_all(&base).expect("cleanup");
}

#[test]
fn strict_corpus_check_fails_on_a_missing_file() {
    let base = scratch_tree("missing");
    std::fs::remove_file(base.join("cantrbry").join("b.txt")).expect("rm");
    let err = verify_corpora(&base, &small_manifest()).expect_err("missing");
    assert!(err.contains("b.txt"), "{err}");
    std::fs::remove_dir_all(&base).expect("cleanup");
}

#[test]
fn strict_corpus_check_fails_on_a_changed_file() {
    let base = scratch_tree("changed");
    let path = base.join("silesia").join("c.bin");
    std::fs::write(&path, b"gammA").expect("write");
    let err = verify_corpora(&base, &small_manifest()).expect_err("same length");
    assert!(err.contains("c.bin"), "{err}");
    std::fs::write(&path, b"gamma!").expect("write");
    let err = verify_corpora(&base, &small_manifest()).expect_err("other length");
    assert!(err.contains("c.bin"), "{err}");
    std::fs::remove_dir_all(&base).expect("cleanup");
}
