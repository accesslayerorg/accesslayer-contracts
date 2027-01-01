//! Build-time authorization matrix completeness check (issue #1306).
//!
//! Fails compilation if any public entrypoint inside a `#[contractimpl] impl CreatorKeysContract`
//! block in `src/*.rs` is missing from `tests/auth_matrix.rs`.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

fn extract_contract_pub_fns(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    let bytes = source.as_bytes();
    let mut pos = 0usize;
    let marker = "#[contractimpl]";
    while let Some(idx) = source[pos..].find(marker) {
        let after_attr = pos + idx + marker.len();
        let rest = &source[after_attr..];
        let trimmed = rest.trim_start();
        let trim_offset = rest.len() - trimmed.len();
        let impl_start = after_attr + trim_offset;
        let impl_rest = &source[impl_start..];
        let is_creator_keys = impl_rest.starts_with("impl CreatorKeysContract")
            || impl_rest.starts_with("pub impl CreatorKeysContract");
        if !is_creator_keys {
            pos = after_attr;
            continue;
        }
        let Some(open_rel) = impl_rest.find('{') else {
            break;
        };
        let block_start = impl_start + open_rel + 1;
        let mut depth = 1usize;
        let mut i = block_start;
        while i < bytes.len() && depth > 0 {
            match bytes[i] {
                b'{' => depth += 1,
                b'}' => depth -= 1,
                _ => {}
            }
            i += 1;
        }
        let block = &source[block_start..i.saturating_sub(1)];
        let mut bpos = 0usize;
        while let Some(fn_idx) = block[bpos..].find("pub fn ") {
            let name_start = bpos + fn_idx + "pub fn ".len();
            let tail = &block[name_start..];
            let name_len = tail
                .bytes()
                .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
                .count();
            if name_len > 0 {
                found.push(tail[..name_len].to_string());
            }
            bpos = name_start + name_len;
        }
        pos = i;
    }
    found
}

fn extract_matrix_names(matrix_source: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();

    // Extract `name: "<ident>"` entries from AUTH_MATRIX
    let mut pos = 0usize;
    while let Some(idx) = matrix_source[pos..].find("name: \"") {
        let start = pos + idx + "name: \"".len();
        if let Some(end_rel) = matrix_source[start..].find('"') {
            names.insert(matrix_source[start..start + end_rel].to_string());
            pos = start + end_rel + 1;
        } else {
            break;
        }
    }

    // Extract `"<ident>",` entries from READ_ONLY_ENTRYPOINTS
    if let Some(ro_start) = matrix_source.find("const READ_ONLY_ENTRYPOINTS") {
        if let Some(open_rel) = matrix_source[ro_start..].find('[') {
            let arr_start = ro_start + open_rel + 1;
            if let Some(close_rel) = matrix_source[arr_start..].find("];") {
                let slice = &matrix_source[arr_start..arr_start + close_rel];
                let mut rpos = 0usize;
                while let Some(q1) = slice[rpos..].find('"') {
                    let s = rpos + q1 + 1;
                    if let Some(q2) = slice[s..].find('"') {
                        names.insert(slice[s..s + q2].to_string());
                        rpos = s + q2 + 1;
                    } else {
                        break;
                    }
                }
            }
        }
    }

    names
}

fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");
    let root = Path::new(&manifest_dir);
    let src_dir = root.join("src");
    let matrix_path = root.join("tests").join("auth_matrix.rs");

    println!("cargo:rerun-if-changed=tests/auth_matrix.rs");
    println!("cargo:rerun-if-changed=src");

    if !matrix_path.exists() {
        return;
    }

    let mut discovered = BTreeSet::new();
    let entries = fs::read_dir(&src_dir).expect("failed to read creator-keys/src");
    for entry in entries {
        let path = entry.expect("dir entry").path();
        if path.extension().and_then(|s| s.to_str()) != Some("rs") {
            continue;
        }
        let fname = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if fname.starts_with("test") {
            continue;
        }
        println!("cargo:rerun-if-changed=src/{fname}");
        let source = fs::read_to_string(&path).expect("failed to read source file");
        for fn_name in extract_contract_pub_fns(&source) {
            discovered.insert(fn_name);
        }
    }

    let matrix_source =
        fs::read_to_string(&matrix_path).expect("failed to read tests/auth_matrix.rs");
    let registered = extract_matrix_names(&matrix_source);

    let missing: Vec<&String> = discovered
        .iter()
        .filter(|name| !registered.contains(*name))
        .collect();

    if !missing.is_empty() {
        panic!(
            "Authorization matrix check failed: the following public CreatorKeysContract \
             entrypoints are missing from creator-keys/tests/auth_matrix.rs:\n  {}\n\
             See docs/security.md for instructions on adding new entrypoints to the matrix.",
            missing
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join("\n  ")
        );
    }
}
