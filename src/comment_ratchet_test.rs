use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const BASELINE_REL_PATH: &str = "docs/comment-ratchet.tsv";
const EXCLUDED_FILES: &[&str] = &[
    "src/comment_ratchet_test.rs",
    "src/dungeon/rooms_data.rs",
    "src/features/dungeon/rooms_data.rs",
    "src/features/skyblock/accessories_data.rs",
    "src/features/skyblock/item_catalog_data.rs",
];

fn count_rust_comments(source: &str) -> usize {
    let bytes = source.as_bytes();
    let n = bytes.len();
    let mut i = 0;
    let mut count = 0;
    let mut in_string = false;
    let mut in_char = false;
    let mut raw_hashes: Option<usize> = None;
    let mut block_depth: usize = 0;

    while i < n {
        let c = bytes[i];
        let nxt = bytes.get(i + 1).copied().unwrap_or(0);

        if block_depth > 0 {
            if c == b'/' && nxt == b'*' {
                block_depth += 1;
                i += 2;
                continue;
            }
            if c == b'*' && nxt == b'/' {
                block_depth -= 1;
                i += 2;
                continue;
            }
            i += 1;
            continue;
        }

        if let Some(hashes) = raw_hashes {
            if c == b'"'
                && i + 1 + hashes <= n
                && bytes[i + 1..i + 1 + hashes].iter().all(|&b| b == b'#')
            {
                i += 1 + hashes;
                raw_hashes = None;
                continue;
            }
            i += 1;
            continue;
        }

        if in_string {
            if c == b'\\' {
                i += 2;
                continue;
            }
            if c == b'"' {
                in_string = false;
            }
            i += 1;
            continue;
        }

        if in_char {
            if c == b'\\' {
                i += 2;
                continue;
            }
            if c == b'\'' {
                in_char = false;
            }
            i += 1;
            continue;
        }

        if c == b'r' || (c == b'b' && nxt == b'r') {
            let prev_ok = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
            if prev_ok {
                let mut j = i + if c == b'b' { 2 } else { 1 };
                let mut hashes = 0;
                while j < n && bytes[j] == b'#' {
                    hashes += 1;
                    j += 1;
                }
                if j < n && bytes[j] == b'"' {
                    raw_hashes = Some(hashes);
                    i = j + 1;
                    continue;
                }
            }
        }

        if c == b'"' {
            in_string = true;
            i += 1;
            continue;
        }

        if c == b'\'' {
            if i + 2 < n && bytes[i + 1] == b'\\' {
                in_char = true;
                i += 1;
                continue;
            }
            let ch_end = source[i + 1..].chars().next().map(|ch| i + 1 + ch.len_utf8());
            if let Some(end) = ch_end
                && bytes.get(end) == Some(&b'\'')
            {
                i = end + 1;
                continue;
            }
            i += 1;
            continue;
        }

        if c == b'/' && nxt == b'/' {
            count += 1;
            i += 2;
            while i < n && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }

        if c == b'/' && nxt == b'*' {
            count += 1;
            block_depth = 1;
            i += 2;
            continue;
        }

        i += 1;
    }

    count
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(dir).expect("read_dir on src failed");
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rs_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

fn load_baseline(path: &Path) -> BTreeMap<String, usize> {
    let text = fs::read_to_string(path).unwrap_or_default();
    let mut map = BTreeMap::new();
    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let (rel, cap_str) = trimmed
            .split_once('\t')
            .unwrap_or_else(|| panic!("invalid baseline line {}: {trimmed}", idx + 1));
        let cap: usize = cap_str
            .parse()
            .unwrap_or_else(|_| panic!("invalid cap on baseline line {}: {cap_str}", idx + 1));
        map.insert(rel.to_owned(), cap);
    }
    map
}

#[test]
fn comment_ratchet_holds() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let baseline = load_baseline(&manifest_dir.join(BASELINE_REL_PATH));
    let mut files = Vec::new();
    collect_rs_files(&manifest_dir.join("src"), &mut files);
    files.sort();

    let mut actuals = BTreeMap::new();
    let mut failures = Vec::new();

    for path in files {
        let rel = path
            .strip_prefix(&manifest_dir)
            .expect("strip_prefix failed")
            .to_string_lossy()
            .replace('\\', "/");
        if EXCLUDED_FILES.contains(&rel.as_str()) {
            continue;
        }
        let source = fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("failed to read {rel}: {e}"));
        let actual = count_rust_comments(&source);
        let allowed = baseline.get(&rel).copied().unwrap_or(0);
        if actual > allowed {
            failures.push(format!("{rel}: {actual} comment(s) exceeds ratchet cap {allowed}"));
        }
        actuals.insert(rel, actual);
    }

    for (rel, allowed) in &baseline {
        match actuals.get(rel) {
            None => failures.push(format!(
                "{rel}: listed in {BASELINE_REL_PATH} but missing or excluded; remove it"
            )),
            Some(&actual) if actual < *allowed => failures.push(format!(
                "{rel}: {actual} comment(s) is below ratchet cap {allowed}; tighten {BASELINE_REL_PATH}"
            )),
            Some(_) => {}
        }
    }

    assert!(
        failures.is_empty(),
        "comment ratchet failed:\n{}",
        failures.join("\n")
    );
}

#[test]
fn counter_ignores_strings_raw_strings_chars_and_lifetimes() {
    let sample = r###"
fn f<'a>(s: &'a str) -> char {
    let _url = "https://example.com//not-a-comment";
    let _raw = r#"// also not a comment /* nope */"#;
    let _braw = br#"/* nope */"#;
    let _ch = '/';
    let _escaped = '\'';
    let _ok = "quoted \"// still string\"";
    let _uni = '§';
    'a'
}
"###;
    assert_eq!(count_rust_comments(sample), 0);
}

#[test]
fn counter_counts_line_doc_trailing_and_nested_block_comments() {
    let sample = concat!(
        "//! mod doc\n",
        "/// item doc\n",
        "// line\n",
        "let x = 1; // trailing\n",
        "/* outer /* inner */ still outer */\n",
        "let y = 2;\n",
    );
    assert_eq!(count_rust_comments(sample), 5);
}
