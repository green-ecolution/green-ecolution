//! The core (`domain`, `module-kit`, `server`) and the shared test harness
//! (`testkit`) must not name a module. The forbidden terms come from the
//! registered modules, so a new module is covered without touching this file.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const SCANNED: &[&str] = &[
    "crates/domain/src",
    "crates/module-kit/src",
    "crates/server/src",
    "crates/server/tests",
    "crates/testkit/src",
    "crates/testkit/test_module",
    "crates/server/seeds",
];

/// (file suffix, term, reason); an empty suffix allows the term in every file.
const ALLOWED: &[(&str, &str, &str)] = &[
    (
        "",
        "distance",
        "core vocabulary: the `Distance` value object and a route's distance; waste merely reuses the word as its ability key",
    ),
    (
        "crates/domain/src/comment/mod.rs",
        "tree_cluster",
        "regression test: the subject kind stored before comments pointed at targets must stay refused",
    ),
    (
        "crates/domain/src/comment/mod.rs",
        "tree",
        "the same legacy subject kind `tree_cluster`",
    ),
    (
        "crates/server/src/http/mod.rs",
        "tree",
        "\"organization tree\" in OpenAPI tag descriptions, part of the served spec and the committed client",
    ),
    (
        "crates/server/src/http/v1/organization.rs",
        "tree",
        "\"organization tree\" in an OpenAPI operation description, part of the served spec and the committed client",
    ),
    (
        "crates/server/src/http/v1/user.rs",
        "tree",
        "\"organization tree\" in an OpenAPI operation description, part of the served spec and the committed client",
    ),
    (
        "crates/server/tests/api/users.rs",
        "watering_plan",
        "the former core field `watering_plan_selectable`, which the API must refuse",
    ),
    (
        "crates/server/tests/api/user_profiles.rs",
        "watering_plan",
        "the former core column `watering_plan_selectable`, written before its rename migration",
    ),
];

#[derive(Debug, Clone, PartialEq, Eq)]
struct Hit {
    line: usize,
    term: String,
}

fn module_terms() -> BTreeSet<String> {
    let mut terms = BTreeSet::new();
    for module in app::modules::registered() {
        terms.insert(module.key().as_str().to_string());
        terms.extend(module.resources().iter().map(|r| r.as_str().to_string()));
        terms.extend(
            module
                .capacity_kinds()
                .iter()
                .map(|spec| spec.kind.as_str().to_string()),
        );
        terms.extend(
            module
                .sensor_abilities()
                .iter()
                .map(|spec| spec.key.as_str().to_string()),
        );
    }
    terms
}

/// Splits on every non-alphanumeric character and on CamelCase humps:
/// `TreeCluster` and `tree_cluster` both become `[tree, cluster]`. A single
/// leading capital stays with its hump, so `BTreeSet` is `[btree, set]`.
fn words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    for run in text.split(|c: char| !c.is_alphanumeric()) {
        let chars: Vec<char> = run.chars().collect();
        let mut word = String::new();
        for (i, &c) in chars.iter().enumerate() {
            let hump = i > 0
                && c.is_uppercase()
                && (chars[i - 1].is_lowercase()
                    || chars[i - 1].is_numeric()
                    || (chars[i - 1].is_uppercase()
                        && word.chars().count() > 1
                        && chars.get(i + 1).is_some_and(|n| n.is_lowercase())));
            if hump && !word.is_empty() {
                words.push(std::mem::take(&mut word));
            }
            word.extend(c.to_lowercase());
        }
        if !word.is_empty() {
            words.push(word);
        }
    }
    words
}

/// Identifiers and string-literal lines of a Rust source, without comments.
fn rust_tokens(source: &str) -> Vec<(usize, String)> {
    let chars: Vec<char> = source.chars().collect();
    let at = |i: usize| chars.get(i).copied();
    let mut tokens = Vec::new();
    let mut line = 1;
    let mut i = 0;
    while let Some(c) = at(i) {
        match c {
            '\n' => {
                line += 1;
                i += 1;
            }
            '/' if at(i + 1) == Some('/') => {
                while at(i).is_some_and(|c| c != '\n') {
                    i += 1;
                }
            }
            '/' if at(i + 1) == Some('*') => {
                let mut depth = 0;
                while let Some(c) = at(i) {
                    if c == '/' && at(i + 1) == Some('*') {
                        depth += 1;
                        i += 2;
                    } else if c == '*' && at(i + 1) == Some('/') {
                        depth -= 1;
                        i += 2;
                        if depth == 0 {
                            break;
                        }
                    } else {
                        if c == '\n' {
                            line += 1;
                        }
                        i += 1;
                    }
                }
            }
            '"' => i = string_literal(&chars, i + 1, None, &mut line, &mut tokens),
            '\'' => i = skip_char_or_lifetime(&chars, i),
            c if c.is_alphabetic() || c == '_' => {
                let start = i;
                while at(i).is_some_and(|c| c.is_alphanumeric() || c == '_') {
                    i += 1;
                }
                let ident: String = chars[start..i].iter().collect();
                let raw_prefix = matches!(ident.as_str(), "r" | "br" | "cr");
                let hashes = chars[i..].iter().take_while(|&&c| c == '#').count();
                if raw_prefix && at(i + hashes) == Some('"') {
                    i = string_literal(
                        &chars,
                        i + hashes + 1,
                        Some(hashes),
                        &mut line,
                        &mut tokens,
                    );
                } else if matches!(ident.as_str(), "b" | "c") && at(i) == Some('"') {
                    i = string_literal(&chars, i + 1, None, &mut line, &mut tokens);
                } else if ident == "b" && at(i) == Some('\'') {
                    i = skip_char_or_lifetime(&chars, i);
                } else {
                    tokens.push((line, ident));
                }
            }
            _ => i += 1,
        }
    }
    tokens
}

/// Reads a string literal starting after its opening quote and emits one
/// token per source line; `raw` carries the number of `#` of a raw string.
fn string_literal(
    chars: &[char],
    mut i: usize,
    raw: Option<usize>,
    line: &mut usize,
    tokens: &mut Vec<(usize, String)>,
) -> usize {
    let mut piece = String::new();
    while let Some(&c) = chars.get(i) {
        match c {
            '"' if raw.is_none_or(|hashes| {
                chars[i + 1..]
                    .iter()
                    .take(hashes)
                    .filter(|&&c| c == '#')
                    .count()
                    == hashes
            }) =>
            {
                tokens.push((*line, piece));
                return i + 1 + raw.unwrap_or(0);
            }
            '\\' if raw.is_none() => {
                if chars.get(i + 1) == Some(&'\n') {
                    tokens.push((*line, std::mem::take(&mut piece)));
                    *line += 1;
                }
                piece.push(' ');
                i += 2;
            }
            '\n' => {
                tokens.push((*line, std::mem::take(&mut piece)));
                *line += 1;
                i += 1;
            }
            c => {
                piece.push(c);
                i += 1;
            }
        }
    }
    tokens.push((*line, piece));
    i
}

fn skip_char_or_lifetime(chars: &[char], i: usize) -> usize {
    match (chars.get(i + 1), chars.get(i + 2)) {
        (Some('\\'), _) => {
            let close = chars[i + 3..].iter().position(|&c| c == '\'');
            close.map_or(chars.len(), |offset| i + 3 + offset + 1)
        }
        (Some(_), Some('\'')) => i + 3,
        _ => i + 1,
    }
}

/// Lines of a SQL file without `--` and `/* */` comments.
fn sql_tokens(source: &str) -> Vec<(usize, String)> {
    let mut tokens = Vec::new();
    let mut in_block = false;
    for (index, raw) in source.lines().enumerate() {
        let mut kept = String::new();
        let mut rest = raw;
        loop {
            if in_block {
                match rest.find("*/") {
                    Some(end) => {
                        in_block = false;
                        rest = &rest[end + 2..];
                    }
                    None => break,
                }
            } else {
                let block = rest.find("/*");
                let line_comment = rest.find("--");
                match (block, line_comment) {
                    (Some(b), l) if l.is_none_or(|l| b < l) => {
                        kept.push_str(&rest[..b]);
                        in_block = true;
                        rest = &rest[b + 2..];
                    }
                    (_, Some(l)) => {
                        kept.push_str(&rest[..l]);
                        break;
                    }
                    _ => {
                        kept.push_str(rest);
                        break;
                    }
                }
            }
        }
        tokens.push((index + 1, kept));
    }
    tokens
}

/// Word for word, except that the last word may carry a plural `s`/`es`,
/// so table names such as `trees` or `watering_plans` count.
fn names_term(window: &[String], term_words: &[String]) -> bool {
    let Some((last, init)) = term_words.split_last() else {
        return false;
    };
    let (window_last, window_init) = window.split_last().expect("window has the term's length");
    window_init == init
        && [String::new(), "s".to_string(), "es".to_string()]
            .iter()
            .any(|suffix| *window_last == format!("{last}{suffix}"))
}

fn hits(tokens: &[(usize, String)], terms: &BTreeSet<String>) -> Vec<Hit> {
    let terms: Vec<(&String, Vec<String>)> = terms.iter().map(|t| (t, words(t))).collect();
    let mut hits = Vec::new();
    for (line, text) in tokens {
        let token_words = words(text);
        for (term, term_words) in &terms {
            let found = token_words
                .windows(term_words.len())
                .any(|window| names_term(window, term_words));
            let hit = Hit {
                line: *line,
                term: term.to_string(),
            };
            if found && !hits.contains(&hit) {
                hits.push(hit);
            }
        }
    }
    hits
}

fn scan_rust(source: &str, terms: &BTreeSet<String>) -> Vec<Hit> {
    hits(&rust_tokens(source), terms)
}

fn scan_sql(source: &str, terms: &BTreeSet<String>) -> Vec<Hit> {
    hits(&sql_tokens(source), terms)
}

fn backend_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn source_files(dir: &Path, files: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    for entry in entries {
        let path = entry.expect("directory entry is readable").path();
        if path.is_dir() {
            source_files(&path, files);
        } else if path
            .extension()
            .is_some_and(|ext| ext == "rs" || ext == "sql")
        {
            files.push(path);
        }
    }
}

#[test]
fn module_terms_come_from_the_registered_modules() {
    let terms = module_terms();
    for expected in ["irrigation", "waste", "tree", "tree_cluster", "waste_bin"] {
        assert!(
            terms.contains(expected),
            "{expected} missing from {terms:?}"
        );
    }
}

#[test]
fn the_scanner_finds_identifiers_and_literals_but_not_comments() {
    let terms = BTreeSet::from(["tree".to_string(), "watering_plan".to_string()]);
    let found = scan_rust(
        "// a tree\nlet x = \"tree\";\nfn org_tree() {}\nlet t = \"trees\";\nfn watering_plans() {}\nfn treeless() {}",
        &terms,
    );
    let lines: Vec<(usize, &str)> = found
        .iter()
        .map(|hit| (hit.line, hit.term.as_str()))
        .collect();
    assert_eq!(
        lines,
        [(2, "tree"), (3, "tree"), (4, "tree"), (5, "watering_plan")]
    );
}

#[test]
fn the_lexer_handles_the_rust_edge_cases() {
    let terms = BTreeSet::from(["tree".to_string()]);
    let cases: &[(&str, &str, bool)] = &[
        ("raw string", "let s = r#\"a \"tree\" b\"#;", true),
        (
            "code after a raw string",
            "let s = r#\"\"#; fn tree() {}",
            true,
        ),
        (
            "nested block comment",
            "/* a /* tree */ tree */ fn x() {}",
            false,
        ),
        (
            "code after a nested block comment",
            "/* a /* b */ c */ fn tree() {}",
            true,
        ),
        ("doc comment", "/// a tree\n//! a tree\nfn x() {}", false),
        ("quote char literal", "let q = '\"'; fn tree() {}", true),
        (
            "escaped quote char literal",
            "let q = '\\''; let s = \"tree\";",
            true,
        ),
        (
            "char literal does not open a string",
            "let q = '\"'; // tree",
            false,
        ),
        ("lifetime", "fn f<'a>(x: &'a str) {}", false),
        ("BTreeSet", "let s: BTreeSet<u8> = BTreeSet::new();", false),
        ("plural", "let t = \"trees\";", true),
        ("CamelCase", "struct TreeView;", true),
    ];
    for (case, source, expected) in cases {
        assert_eq!(
            !scan_rust(source, &terms).is_empty(),
            *expected,
            "{case}: {source}"
        );
    }
}

#[test]
fn the_core_names_no_module() {
    let root = backend_root();
    let terms = module_terms();
    let mut files = Vec::new();
    for dir in SCANNED {
        let before = files.len();
        source_files(&root.join(dir), &mut files);
        assert!(files.len() > before, "{dir} holds no .rs or .sql file");
    }
    files.sort();

    let mut violations = Vec::new();
    let mut used = BTreeSet::new();
    for path in &files {
        let source = fs::read_to_string(path).expect("source file is UTF-8");
        let file = path
            .strip_prefix(&root)
            .expect("scanned file lies below the backend root")
            .to_string_lossy()
            .replace('\\', "/");
        let found = if file.ends_with(".sql") {
            scan_sql(&source, &terms)
        } else {
            scan_rust(&source, &terms)
        };
        for hit in found {
            match ALLOWED
                .iter()
                .position(|(suffix, term, _)| *term == hit.term && file.ends_with(suffix))
            {
                Some(entry) => {
                    used.insert(entry);
                }
                None => violations.push(format!("{file}:{}: {}", hit.line, hit.term)),
            }
        }
    }

    let stale: Vec<String> = ALLOWED
        .iter()
        .enumerate()
        .filter(|(index, _)| !used.contains(index))
        .map(|(_, (suffix, term, _))| format!("{suffix:?} / {term}"))
        .collect();
    assert!(
        violations.is_empty() && stale.is_empty(),
        "the core names a module:\n{}\nunused allowlist entries:\n{}",
        violations.join("\n"),
        stale.join("\n"),
    );
}
