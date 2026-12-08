//! A module's SQL writes only the tables it owns and reads only those plus the
//! core tables `module_kit::published` lists. The scan reads the string
//! literals of every non-harness crate of a registered module, so a
//! new module is covered without touching this file.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use module_kit::published::PUBLISHED_CORE_TABLES;

mod support;

#[derive(Default)]
struct TableRefs {
    writes: BTreeSet<String>,
    reads: BTreeSet<String>,
}

#[derive(Debug, PartialEq, Eq)]
enum Token {
    /// `call` marks a name directly followed by `(`.
    Word {
        text: String,
        call: bool,
    },
    Punct(char),
}

/// Contents of the string literals of a Rust source with the line each starts
/// on. Comments, char literals and attributes are skipped: SQL only appears in
/// expressions, attributes carry prose such as OpenAPI descriptions.
fn string_literals(source: &str) -> Vec<(usize, String)> {
    tagged_string_literals(source)
        .into_iter()
        .map(|(line, text, _)| (line, text))
        .collect()
}

/// Like `string_literals`; the flag marks a literal that is the first
/// argument of `ListSpec::new(`, a `FROM` clause written without the keyword.
fn tagged_string_literals(source: &str) -> Vec<(usize, String, bool)> {
    let chars: Vec<char> = source.chars().collect();
    let at = |i: usize| chars.get(i).copied();
    let mut literals = Vec::new();
    let mut line = 1;
    let mut attribute_depth = 0usize;
    let mut i = 0;
    while let Some(c) = at(i) {
        match c {
            '\n' => {
                line += 1;
                i += 1;
            }
            '#' if at(i + 1) == Some('[') => {
                attribute_depth += 1;
                i += 2;
            }
            '#' if at(i + 1) == Some('!') && at(i + 2) == Some('[') => {
                attribute_depth += 1;
                i += 3;
            }
            '[' if attribute_depth > 0 => {
                attribute_depth += 1;
                i += 1;
            }
            ']' if attribute_depth > 0 => {
                attribute_depth -= 1;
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
            '"' => {
                let start = line;
                let (text, end) = read_literal(&chars, i + 1, None, &mut line);
                if attribute_depth == 0 {
                    literals.push((start, text, follows_list_spec(&chars, i)));
                }
                i = end;
            }
            '\'' => i = skip_char_or_lifetime(&chars, i),
            c if c.is_alphabetic() || c == '_' => {
                let start = i;
                while at(i).is_some_and(|c| c.is_alphanumeric() || c == '_') {
                    i += 1;
                }
                let ident: String = chars[start..i].iter().collect();
                let hashes = chars[i..].iter().take_while(|&&c| c == '#').count();
                if matches!(ident.as_str(), "r" | "br" | "cr") && at(i + hashes) == Some('"') {
                    let start = line;
                    let (text, end) = read_literal(&chars, i + hashes + 1, Some(hashes), &mut line);
                    if attribute_depth == 0 {
                        literals.push((start, text, false));
                    }
                    i = end;
                } else if matches!(ident.as_str(), "b" | "c") && at(i) == Some('"') {
                    let start = line;
                    let (text, end) = read_literal(&chars, i + 1, None, &mut line);
                    if attribute_depth == 0 {
                        literals.push((start, text, false));
                    }
                    i = end;
                } else if ident == "b" && at(i) == Some('\'') {
                    i = skip_char_or_lifetime(&chars, i);
                }
            }
            _ => i += 1,
        }
    }
    literals
}

fn follows_list_spec(chars: &[char], quote: usize) -> bool {
    const CALL: [char; 14] = [
        'L', 'i', 's', 't', 'S', 'p', 'e', 'c', ':', ':', 'n', 'e', 'w', '(',
    ];
    let end = chars[..quote]
        .iter()
        .rposition(|c| !c.is_whitespace())
        .map_or(0, |last| last + 1);
    end >= CALL.len() && chars[end - CALL.len()..end] == CALL
}

/// Reads a literal starting after its opening quote; `raw` carries the number
/// of `#` of a raw string. Returns the contents and the index past the end.
fn read_literal(
    chars: &[char],
    mut i: usize,
    raw: Option<usize>,
    line: &mut usize,
) -> (String, usize) {
    let mut text = String::new();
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
                return (text, i + 1 + raw.unwrap_or(0));
            }
            '\\' if raw.is_none() => {
                if chars.get(i + 1) == Some(&'\n') {
                    *line += 1;
                }
                text.push(' ');
                i += 2;
            }
            c => {
                if c == '\n' {
                    *line += 1;
                }
                text.push(c);
                i += 1;
            }
        }
    }
    (text, i)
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

/// Lower-cased names and punctuation of a SQL text; SQL strings and comments
/// are dropped.
fn sql_tokens(sql: &str) -> Vec<Token> {
    let chars: Vec<char> = sql.to_lowercase().chars().collect();
    let at = |i: usize| chars.get(i).copied();
    // A quoted identifier is one word; an unbalanced `"` in prose stays punctuation
    // instead of swallowing the rest of the literal.
    let quoted_end = |open: usize| {
        let len = chars[open + 1..]
            .iter()
            .take_while(|c| c.is_alphanumeric() || matches!(c, '_' | '$'))
            .count();
        (len > 0 && at(open + 1 + len) == Some('"')).then_some(open + 1 + len)
    };
    let mut tokens = Vec::new();
    let mut i = 0;
    while let Some(c) = at(i) {
        match c {
            '\'' => {
                i += 1;
                while at(i).is_some_and(|c| c != '\'') {
                    i += 1;
                }
                i += 1;
            }
            '-' if at(i + 1) == Some('-') => {
                while at(i).is_some_and(|c| c != '\n') {
                    i += 1;
                }
            }
            '/' if at(i + 1) == Some('*') => {
                while at(i).is_some() && !(at(i) == Some('*') && at(i + 1) == Some('/')) {
                    i += 1;
                }
                i += 2;
            }
            c if c.is_alphabetic() || c == '_' || (c == '"' && quoted_end(i).is_some()) => {
                let mut text = String::new();
                while let Some(c) = at(i) {
                    if let Some(close) = (c == '"').then(|| quoted_end(i)).flatten() {
                        text.extend(&chars[i + 1..close]);
                        i = close + 1;
                    } else if c.is_alphanumeric() || matches!(c, '_' | '$' | '.') {
                        text.push(c);
                        i += 1;
                    } else {
                        break;
                    }
                }
                tokens.push(Token::Word {
                    text,
                    call: at(i) == Some('('),
                });
            }
            c if c.is_numeric() || c == '$' => {
                while at(i).is_some_and(|c| c.is_alphanumeric() || matches!(c, '$' | '.')) {
                    i += 1;
                }
            }
            c if c.is_whitespace() => i += 1,
            c => {
                tokens.push(Token::Punct(c));
                i += 1;
            }
        }
    }
    tokens
}

/// `public.t` names table `t`; any other qualified name is `alias.column`.
fn table_name(word: &str) -> Option<String> {
    match word.split_once('.') {
        None => Some(word.to_owned()),
        Some(("public", table)) if !table.contains('.') => Some(table.to_owned()),
        Some(_) => None,
    }
}

const NOT_UPDATED: &[&str] = &["set", "of", "nowait", "skip"];

/// Keywords that end a `FROM` or `USING` list; commas past them separate
/// columns or assignments, not tables.
const FROM_LIST_END: &[&str] = &[
    "where",
    "group",
    "order",
    "limit",
    "offset",
    "having",
    "window",
    "fetch",
    "for",
    "union",
    "intersect",
    "except",
    "returning",
    "set",
    "values",
    "select",
    "conflict",
    "do",
];

fn table_refs(sql: &str) -> TableRefs {
    let tokens = sql_tokens(sql);
    let word = |i: usize| match tokens.get(i) {
        Some(Token::Word { text, .. }) => Some(text.as_str()),
        _ => None,
    };
    let name = |i: usize| match tokens.get(i) {
        Some(Token::Word { text, call: false }) => table_name(text),
        _ => None,
    };
    let from_item = |i: usize| match word(i) {
        Some("only" | "lateral") => name(i + 1),
        _ => name(i),
    };
    // Items after a comma at the list's own paren depth, up to the end of
    // the list; a `(` right after `USING` is a column list and holds none.
    let listed_after = |start: usize| {
        let mut items = Vec::new();
        let mut depth = 0usize;
        for (k, token) in tokens.iter().enumerate().skip(start) {
            match token {
                Token::Punct('(') => depth += 1,
                Token::Punct(')') if depth == 0 => break,
                Token::Punct(')') => depth -= 1,
                Token::Punct(';') if depth == 0 => break,
                Token::Punct(',') if depth == 0 => items.extend(from_item(k + 1)),
                Token::Word { text, .. }
                    if depth == 0 && FROM_LIST_END.contains(&text.as_str()) =>
                {
                    break;
                }
                _ => {}
            }
        }
        items
    };

    let mut ctes = BTreeSet::new();
    let mut refs = TableRefs::default();
    for i in 0..tokens.len() {
        match word(i) {
            Some("into") if i > 0 && matches!(word(i - 1), Some("insert" | "merge")) => {
                if let Some(Token::Word { text, .. }) = tokens.get(i + 1) {
                    refs.writes.extend(table_name(text));
                }
            }
            Some("copy") => {
                if let Some(Token::Word { text, .. }) = tokens.get(i + 1) {
                    let mut next = i + 2;
                    if tokens.get(next) == Some(&Token::Punct('(')) {
                        next += tokens[next..]
                            .iter()
                            .position(|t| *t == Token::Punct(')'))
                            .map_or(0, |close| close + 1);
                    }
                    match word(next) {
                        Some("from") => refs.writes.extend(table_name(text)),
                        Some("to") => refs.reads.extend(table_name(text)),
                        _ => {}
                    }
                }
            }
            Some("from") if i > 0 && word(i - 1) == Some("distinct") => {}
            Some("truncate") => {
                let first = match word(i + 1) {
                    Some("table") => i + 2,
                    _ => i + 1,
                };
                refs.writes.extend(from_item(first));
                refs.writes.extend(listed_after(first));
            }
            Some("update") => {
                if let Some(table) = from_item(i + 1).filter(|t| !NOT_UPDATED.contains(&t.as_str()))
                {
                    refs.writes.insert(table);
                }
            }
            Some(keyword @ ("from" | "using" | "join")) => {
                if let Some(table) = from_item(i + 1) {
                    if keyword == "from" && i > 0 && word(i - 1) == Some("delete") {
                        refs.writes.insert(table.clone());
                    }
                    refs.reads.insert(table);
                }
                if keyword != "join" {
                    refs.reads.extend(listed_after(i + 1));
                }
            }
            Some(cte) => {
                let mut next = i + 1;
                if word(next) != Some("as") {
                    continue;
                }
                next += 1;
                if word(next) == Some("not") {
                    next += 1;
                }
                if word(next) == Some("materialized") {
                    next += 1;
                }
                let opens = tokens.get(next) == Some(&Token::Punct('('));
                let after_with_or_comma = i > 0
                    && (matches!(word(i - 1), Some("with" | "recursive"))
                        || tokens[i - 1] == Token::Punct(','));
                if opens && after_with_or_comma {
                    ctes.extend(table_name(cte));
                }
            }
            None => {}
        }
    }
    refs.writes.retain(|t| !ctes.contains(t));
    refs.reads.retain(|t| !ctes.contains(t));
    refs
}

/// First words of a literal that holds SQL or a fragment of it; prose such as a
/// log message ending in "update" starts otherwise.
const SQL_STARTERS: &[&str] = &[
    "select", "insert", "update", "delete", "with", "merge", "truncate", "copy", "from", "join",
    "inner", "left", "right", "full", "cross",
];

const TABLE_POSITIONS: &[&str] = &[
    "from", "join", "into", "update", "using", "truncate", "table",
];

/// Whether a SQL literal names a table the scan cannot read: a `format!`
/// placeholder in a table position, or a table keyword ending the literal so
/// the name is appended at runtime.
fn hides_a_table(sql: &str) -> bool {
    let tokens = sql_tokens(sql);
    let word = |i: usize| match tokens.get(i) {
        Some(Token::Word { text, .. }) => Some(text.as_str()),
        _ => None,
    };
    if !word(0).is_some_and(|first| SQL_STARTERS.contains(&first)) {
        return false;
    }
    let unreadable = |i: usize| matches!(tokens.get(i), None | Some(Token::Punct('{')));
    (0..tokens.len()).any(|i| match word(i) {
        Some("from") if i > 0 && word(i - 1) == Some("distinct") => false,
        Some("update") if i > 0 && matches!(word(i - 1), Some("for" | "do")) => false,
        Some(keyword) if TABLE_POSITIONS.contains(&keyword) => match word(i + 1) {
            Some("only" | "lateral" | "table") => unreadable(i + 2),
            _ => unreadable(i + 1),
        },
        _ => false,
    })
}

/// Tables and views a migration text creates or renames into place.
fn tables_created_by(sql: &str) -> BTreeSet<String> {
    let tokens = sql_tokens(sql);
    let word = |i: usize| match tokens.get(i) {
        Some(Token::Word { text, .. }) => Some(text.as_str()),
        _ => None,
    };
    let skip = |i: usize, optional: &[&str]| {
        if optional
            .iter()
            .enumerate()
            .all(|(n, w)| word(i + n) == Some(w))
        {
            i + optional.len()
        } else {
            i
        }
    };
    let mut tables = BTreeSet::new();
    for i in 0..tokens.len() {
        match (word(i), word(i + 1)) {
            (Some("create"), _) => {
                let at = skip(i + 1, &["or", "replace"]);
                let at = skip(skip(skip(at, &["unlogged"]), &["temporary"]), &["temp"]);
                let at = skip(at, &["materialized"]);
                if matches!(word(at), Some("table" | "view")) {
                    let at = skip(at + 1, &["if", "not", "exists"]);
                    tables.extend(word(at).and_then(table_name));
                }
            }
            (Some("alter"), Some("table")) => {
                let at = skip(skip(i + 2, &["if", "exists"]), &["only"]);
                if word(at + 1) == Some("rename") && word(at + 2) == Some("to") {
                    tables.extend(word(at + 3).and_then(table_name));
                }
            }
            _ => {}
        }
    }
    tables
}

fn migration_tables() -> BTreeSet<String> {
    let root = support::backend_root();
    let mut files = Vec::new();
    files_with_extension(&root.join("migrations"), "sql", &mut files);
    for module in fs::read_dir(root.join("crates/modules")).expect("crates/modules is readable") {
        let migrations = module
            .expect("directory entry is readable")
            .path()
            .join("migrations");
        if migrations.is_dir() {
            files_with_extension(&migrations, "sql", &mut files);
        }
    }
    files
        .iter()
        .flat_map(|path| tables_created_by(&fs::read_to_string(path).expect("migration is UTF-8")))
        .collect()
}

fn files_with_extension(dir: &Path, extension: &str, files: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    for entry in entries {
        let path = entry.expect("directory entry is readable").path();
        if path.is_dir() {
            files_with_extension(&path, extension, files);
        } else if path.extension().is_some_and(|ext| ext == extension) {
            files.push(path);
        }
    }
}

struct Reference {
    location: String,
    table: String,
    write: bool,
}

/// Directories of the workspace crates `crate_boundary` treats as harness crates.
fn harness_crate_dirs() -> &'static BTreeSet<PathBuf> {
    static DIRS: OnceLock<BTreeSet<PathBuf>> = OnceLock::new();
    DIRS.get_or_init(|| {
        support::cargo_metadata(&["--no-deps"])["packages"]
            .as_array()
            .expect("metadata lists the packages")
            .iter()
            .filter(|package| support::is_harness(package))
            .map(|package| {
                Path::new(
                    package["manifest_path"]
                        .as_str()
                        .expect("package has a manifest path"),
                )
                .parent()
                .expect("a manifest lies in its crate directory")
                .to_path_buf()
            })
            .collect()
    })
}

/// Crate directories below a module directory that ship with the module.
fn non_harness_crates(module_dir: &Path) -> Vec<PathBuf> {
    let harness = harness_crate_dirs();
    let mut crates: Vec<PathBuf> = fs::read_dir(module_dir)
        .unwrap_or_else(|e| panic!("{}: {e}", module_dir.display()))
        .map(|entry| entry.expect("directory entry is readable").path())
        .filter(|dir| dir.join("Cargo.toml").is_file())
        .filter(|dir| {
            let dir = fs::canonicalize(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
            !harness.contains(&dir)
        })
        .collect();
    crates.sort();
    crates
}

/// Sources of the crates that ship with module `key`.
fn module_source_files(key: &str) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for krate in non_harness_crates(&support::backend_root().join("crates/modules").join(key)) {
        files_with_extension(&krate.join("src"), "rs", &mut files);
    }
    files.sort();
    files
}

/// Every table reference in a module's sources, keyed by module. Only names a
/// migration creates count: anything else is a column, a CTE or prose such as
/// an OpenAPI description, never a table.
fn module_references() -> BTreeMap<String, (BTreeSet<&'static str>, Vec<Reference>)> {
    let root = support::backend_root();
    let known = migration_tables();
    let mut modules = BTreeMap::new();
    for module in app::modules::registered() {
        let key = module.key().as_str().to_owned();
        let files = module_source_files(&key);
        assert!(!files.is_empty(), "module {key} has no sources");

        let mut references = Vec::new();
        for path in files {
            let source = fs::read_to_string(&path).expect("source file is UTF-8");
            let file = path
                .strip_prefix(&root)
                .expect("module source lies below the backend root")
                .to_string_lossy()
                .replace('\\', "/");
            for (line, literal, from_clause) in tagged_string_literals(&source) {
                let refs = if from_clause {
                    table_refs(&format!("FROM {literal}"))
                } else {
                    table_refs(&literal)
                };
                for (tables, write) in [(refs.writes, true), (refs.reads, false)] {
                    references.extend(
                        tables
                            .into_iter()
                            .filter(|table| known.contains(table))
                            .map(|table| Reference {
                                location: format!("{file}:{line}"),
                                table,
                                write,
                            }),
                    );
                }
            }
        }
        let owned = module.owned_tables().iter().copied().collect();
        modules.insert(key, (owned, references));
    }
    modules
}

/// What a module may read besides the core's published tables: its own, and
/// for a task the tables its inventory owns.
fn readable_tables(
    key: &str,
    kinds: &BTreeMap<String, Option<String>>,
    owned: &BTreeMap<String, BTreeSet<String>>,
) -> BTreeSet<String> {
    let mut readable = owned.get(key).cloned().unwrap_or_default();
    if let Some(Some(inventory)) = kinds.get(key) {
        readable.extend(owned.get(inventory).cloned().unwrap_or_default());
    }
    readable
}

fn published() -> BTreeSet<&'static str> {
    PUBLISHED_CORE_TABLES
        .iter()
        .map(|(table, _)| *table)
        .collect()
}

/// Module migration applied before role templates were declared. Declarations
/// replaced it; the file leaves with the migration re-cut.
const ROLE_WRITING_MIGRATIONS: [&str; 1] = ["20261028100300_add_waste_role_templates.sql"];

#[test]
fn module_migrations_do_not_write_roles() {
    let root = support::backend_root();
    let mut files = Vec::new();
    for module in fs::read_dir(root.join("crates/modules")).expect("crates/modules is readable") {
        let migrations = module
            .expect("directory entry is readable")
            .path()
            .join("migrations");
        if migrations.is_dir() {
            files_with_extension(&migrations, "sql", &mut files);
        }
    }
    let violations: Vec<String> = files
        .iter()
        .filter(|path| {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default();
            !ROLE_WRITING_MIGRATIONS.contains(&name)
        })
        .filter(|path| {
            let writes = table_refs(&fs::read_to_string(path).expect("migration is UTF-8")).writes;
            writes.contains("roles") || writes.contains("role_assignments")
        })
        .map(|path| path.display().to_string())
        .collect();
    assert!(
        violations.is_empty(),
        "a module migration writes roles; declare a role template instead:\n{}",
        violations.join("\n")
    );
}

#[test]
fn modules_write_only_their_own_tables() {
    let mut violations = Vec::new();
    for (key, (owned, references)) in module_references() {
        for r in references {
            if r.write && !owned.contains(r.table.as_str()) {
                violations.push(format!("{}: {key} writes {}", r.location, r.table));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "a module writes a table it does not own:\n{}",
        violations.join("\n")
    );
}

#[test]
fn modules_read_only_own_or_published_tables() {
    let published = published();
    let references_by_module = module_references();
    let kinds: BTreeMap<String, Option<String>> = app::modules::registered()
        .iter()
        .map(|module| {
            (
                module.key().as_str().to_owned(),
                module.kind().builds_on().map(|key| key.as_str().to_owned()),
            )
        })
        .collect();
    let owned_by_module: BTreeMap<String, BTreeSet<String>> = references_by_module
        .iter()
        .map(|(key, (owned, _))| {
            (
                key.clone(),
                owned.iter().map(|table| (*table).to_owned()).collect(),
            )
        })
        .collect();
    let mut violations = Vec::new();
    for (key, (_, references)) in references_by_module {
        let readable = readable_tables(&key, &kinds, &owned_by_module);
        for r in references {
            let table = r.table.as_str();
            if !r.write && !readable.contains(table) && !published.contains(table) {
                violations.push(format!("{}: {key} reads {table}", r.location));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "a module reads a table it neither owns nor the core publishes:\n{}",
        violations.join("\n")
    );
}

#[test]
fn every_owned_table_is_referenced() {
    let mut unused = Vec::new();
    for (key, (owned, references)) in module_references() {
        unused.extend(
            owned
                .into_iter()
                .filter(|table| !references.iter().any(|r| r.table == *table))
                .map(|table| format!("{key}: {table}")),
        );
    }
    assert!(
        unused.is_empty(),
        "owned tables the scan never sees (scan broken or owned_tables stale):\n{}",
        unused.join("\n")
    );
}

#[test]
fn no_table_is_owned_twice() {
    let mut owners: BTreeMap<&str, Vec<String>> = published()
        .into_iter()
        .map(|table| (table, vec!["core (published)".to_owned()]))
        .collect();
    for module in app::modules::registered() {
        for table in module.owned_tables() {
            owners
                .entry(table)
                .or_default()
                .push(module.key().as_str().to_owned());
        }
    }
    let twice: Vec<String> = owners
        .into_iter()
        .filter(|(_, owners)| owners.len() > 1)
        .map(|(table, owners)| format!("{table}: {}", owners.join(", ")))
        .collect();
    assert!(
        twice.is_empty(),
        "tables with more than one owner:\n{}",
        twice.join("\n")
    );
}

#[test]
fn every_owned_table_exists_in_a_migration() {
    let tables = migration_tables();
    let mut missing: Vec<String> = published()
        .into_iter()
        .filter(|table| !tables.contains(*table))
        .map(|table| format!("core (published): {table}"))
        .collect();
    for module in app::modules::registered() {
        missing.extend(
            module
                .owned_tables()
                .iter()
                .filter(|table| !tables.contains(**table))
                .map(|table| format!("{}: {table}", module.key().as_str())),
        );
    }
    assert!(
        missing.is_empty(),
        "tables no migration creates:\n{}",
        missing.join("\n")
    );
}

#[test]
fn do_update_set_is_not_a_write_target() {
    let refs = table_refs(
        "INSERT INTO bins (id, n) VALUES ($1, $2) ON CONFLICT (id) DO UPDATE SET n = EXCLUDED.n",
    );
    assert_eq!(refs.writes, BTreeSet::from(["bins".to_owned()]));
}

#[test]
fn for_update_is_not_a_write_target() {
    for sql in [
        "SELECT id FROM bins WHERE id = $1 FOR UPDATE",
        "SELECT id FROM bins b WHERE id = $1 FOR UPDATE OF b",
        "SELECT id FROM bins WHERE id = $1 FOR UPDATE NOWAIT",
        "SELECT id FROM bins WHERE id = $1 FOR UPDATE SKIP LOCKED",
    ] {
        let refs = table_refs(sql);
        assert!(refs.writes.is_empty(), "{sql}: {:?}", refs.writes);
        assert_eq!(refs.reads, BTreeSet::from(["bins".to_owned()]), "{sql}");
    }
}

#[test]
fn function_calls_are_not_tables() {
    let refs = table_refs(
        "UPDATE bins b SET n = u.n FROM unnest($1::uuid[], $2::int[]) AS u(id, n) \
         JOIN generate_series(1, 3) g ON true WHERE b.id = u.id",
    );
    assert_eq!(refs.writes, BTreeSet::from(["bins".to_owned()]));
    assert!(refs.reads.is_empty(), "{:?}", refs.reads);
}

#[test]
fn cte_names_are_not_tables() {
    let refs = table_refs(
        "WITH fresh AS (SELECT id FROM bins), stale AS MATERIALIZED (SELECT id FROM fresh) \
         DELETE FROM stale_bins WHERE id IN (SELECT id FROM stale)",
    );
    assert_eq!(refs.writes, BTreeSet::from(["stale_bins".to_owned()]));
    assert_eq!(
        refs.reads,
        BTreeSet::from(["bins".to_owned(), "stale_bins".to_owned()])
    );
}

#[test]
fn literals_comments_and_qualified_names_are_handled() {
    let literals = string_literals(
        "// \"FROM a\"\nlet q = r#\"SELECT \"x\" FROM public.bins\"#;\n/* \"FROM b\" */ let c = '\"';\n\
         #[doc(alias = \"from c\")]\n#[utoipa::path(responses((description = \"from [d]\")))]\nlet z = \"after\";",
    );
    assert_eq!(
        literals,
        [
            (2, "SELECT \"x\" FROM public.bins".to_owned()),
            (6, "after".to_owned())
        ]
    );
    let refs = table_refs("SELECT EXTRACT(YEAR FROM b.created_at), 'from x' FROM bins b -- FROM y");
    assert_eq!(refs.reads, BTreeSet::from(["bins".to_owned()]));
}

#[test]
fn migrations_create_and_rename_tables() {
    let tables = tables_created_by(
        "CREATE TABLE bins (id uuid); CREATE TABLE IF NOT EXISTS public.lids(id uuid);\n\
         CREATE TEMP TABLE map_bins ON COMMIT DROP AS SELECT 1;\n\
         ALTER TABLE IF EXISTS ONLY old_bins RENAME TO new_bins;\n\
         ALTER TABLE bins RENAME COLUMN id TO bin_id; -- CREATE TABLE commented\n\
         INSERT INTO notes VALUES ('CREATE TABLE quoted');\n\
         CREATE OR REPLACE VIEW full_bins AS SELECT 1;\n\
         CREATE MATERIALIZED VIEW IF NOT EXISTS bin_stats AS SELECT 1;",
    );
    assert_eq!(
        tables,
        BTreeSet::from(
            [
                "bins",
                "lids",
                "map_bins",
                "new_bins",
                "full_bins",
                "bin_stats"
            ]
            .map(str::to_owned)
        )
    );
}

#[test]
fn comma_joins_are_read_targets() {
    let refs = table_refs(
        "SELECT b.id FROM bins b, lids AS l, (SELECT 1, 2) s, public.notes n \
         WHERE b.id = l.bin_id ORDER BY b.id, l.id",
    );
    assert_eq!(
        refs.reads,
        BTreeSet::from(["bins", "lids", "notes"].map(str::to_owned))
    );
}

#[test]
fn update_from_lists_every_table() {
    let refs = table_refs(
        "UPDATE bins b SET n = l.n, m = 1 FROM lids l, notes o WHERE b.id = l.bin_id \
         RETURNING b.id, b.n",
    );
    assert_eq!(refs.writes, BTreeSet::from(["bins".to_owned()]));
    assert_eq!(
        refs.reads,
        BTreeSet::from(["lids", "notes"].map(str::to_owned))
    );
}

#[test]
fn delete_using_tables_are_read_targets() {
    let refs = table_refs("DELETE FROM bins b USING lids l, notes o WHERE b.id = l.bin_id");
    assert_eq!(refs.writes, BTreeSet::from(["bins".to_owned()]));
    assert_eq!(
        refs.reads,
        BTreeSet::from(["bins", "lids", "notes"].map(str::to_owned))
    );
}

#[test]
fn join_using_columns_are_not_tables() {
    let refs = table_refs(
        "SELECT b.id, l.n FROM bins b JOIN lids l USING (bin_id, kind) \
         LEFT JOIN notes n USING (id) WHERE b.id IN (1, 2)",
    );
    assert_eq!(
        refs.reads,
        BTreeSet::from(["bins", "lids", "notes"].map(str::to_owned))
    );
}

#[test]
fn list_spec_base_is_a_read_target() {
    let source = "let page = ListSpec::new(\n    \"organizations o\",\n    \"o.id\")\n    .join(\"INNER JOIN users u ON u.id = o.id\");\nlet other = \"vehicles v\";";
    let tagged = tagged_string_literals(source);
    let bases: Vec<&str> = tagged
        .iter()
        .filter(|(_, _, from_clause)| *from_clause)
        .map(|(_, text, _)| text.as_str())
        .collect();
    assert_eq!(bases, ["organizations o"]);
    let refs = table_refs(&format!("FROM {}", bases[0]));
    assert_eq!(refs.reads, BTreeSet::from(["organizations".to_owned()]));
}

#[test]
fn module_list_specs_are_seen() {
    let root = support::backend_root();
    let mut files = Vec::new();
    files_with_extension(&root.join("crates/modules"), "rs", &mut files);
    let bases = files
        .iter()
        .flat_map(|path| {
            tagged_string_literals(&fs::read_to_string(path).expect("source is UTF-8"))
        })
        .filter(|(_, _, from_clause)| *from_clause)
        .count();
    assert!(bases >= 2, "found {bases} ListSpec::new calls in modules");
}

#[test]
fn truncate_and_merge_are_writes() {
    let refs = table_refs("TRUNCATE TABLE ONLY bins, lids RESTART IDENTITY");
    assert_eq!(
        refs.writes,
        BTreeSet::from(["bins", "lids"].map(str::to_owned))
    );
    let refs = table_refs("TRUNCATE bins");
    assert_eq!(refs.writes, BTreeSet::from(["bins".to_owned()]));
    let refs = table_refs(
        "MERGE INTO bins b USING lids l ON b.id = l.bin_id WHEN MATCHED THEN UPDATE SET n = l.n",
    );
    assert_eq!(refs.writes, BTreeSet::from(["bins".to_owned()]));
    assert_eq!(refs.reads, BTreeSet::from(["lids".to_owned()]));
}

#[test]
fn update_only_writes_the_table() {
    let refs = table_refs("UPDATE ONLY bins SET n = 1");
    assert_eq!(refs.writes, BTreeSet::from(["bins".to_owned()]));
}

#[test]
fn quoted_identifiers_resolve_to_the_table() {
    let refs = table_refs(
        "SELECT 1 FROM \"sensor_data\" d JOIN \"public\".\"lids\" l ON true \
         WHERE d.id = 1",
    );
    assert_eq!(
        refs.reads,
        BTreeSet::from(["sensor_data", "lids"].map(str::to_owned))
    );
    let refs = table_refs("DELETE FROM \"public\".\"bins\"");
    assert_eq!(refs.writes, BTreeSet::from(["bins".to_owned()]));
}

#[test]
fn copy_from_writes_and_copy_to_reads() {
    let refs = table_refs("COPY bins (id, n) FROM STDIN WITH (FORMAT csv)");
    assert_eq!(refs.writes, BTreeSet::from(["bins".to_owned()]));
    assert!(!refs.reads.contains("bins"), "{:?}", refs.reads);
    let refs = table_refs("COPY public.lids TO STDOUT");
    assert!(refs.writes.is_empty(), "{:?}", refs.writes);
    assert_eq!(refs.reads, BTreeSet::from(["lids".to_owned()]));
    let refs = table_refs("COPY (SELECT id FROM bins) TO STDOUT");
    assert!(refs.writes.is_empty(), "{:?}", refs.writes);
    assert_eq!(refs.reads, BTreeSet::from(["bins".to_owned()]));
}

#[test]
fn is_distinct_from_is_an_operator() {
    let refs = table_refs(
        "SELECT a.n IS DISTINCT FROM b.n, a.m IS NOT DISTINCT FROM lids FROM bins a WHERE true",
    );
    assert_eq!(refs.reads, BTreeSet::from(["bins".to_owned()]));
}

#[test]
fn unbalanced_quote_in_prose_does_not_hide_later_sql() {
    let refs = table_refs("it said \"hello and then FROM sensor_data");
    assert_eq!(refs.reads, BTreeSet::from(["sensor_data".to_owned()]));
}

#[test]
fn list_spec_base_lookback_ignores_whitespace_only() {
    let literals =
        tagged_string_literals("ListSpec::new(\n  \"a x\", \"b\")\nListSpec::newer(\"c\")");
    let flags: Vec<bool> = literals.iter().map(|(_, _, flag)| *flag).collect();
    assert_eq!(flags, [true, false, false]);
}

/// Lines of `ListSpec::new(` calls whose base is not a plain string literal.
fn non_literal_list_spec_bases(source: &str) -> Vec<usize> {
    source
        .match_indices("ListSpec::new(")
        .filter(|(at, call)| !source[at + call.len()..].trim_start().starts_with('"'))
        .map(|(at, _)| source[..at].matches('\n').count() + 1)
        .collect()
}

#[test]
fn list_spec_base_from_a_const_is_flagged() {
    let source = "const BASE: &str = \"organizations o\";\nListSpec::new(BASE, cols)\nListSpec::new(\n  \"trees t\", cols)";
    assert_eq!(non_literal_list_spec_bases(source), [2]);
}

#[test]
fn every_list_spec_base_is_a_literal() {
    let files = app::modules::registered()
        .iter()
        .flat_map(|module| module_source_files(module.key().as_str()))
        .collect::<Vec<_>>();
    let mut offenders = Vec::new();
    for path in files {
        let source = fs::read_to_string(&path).expect("source file is UTF-8");
        for line in non_literal_list_spec_bases(&source) {
            offenders.push(format!("{}:{line}", path.display()));
        }
    }
    assert!(
        offenders.is_empty(),
        "ListSpec::new needs a string literal base, the scan cannot see anything else:\n{}",
        offenders.join("\n")
    );
}

#[test]
fn interpolated_table_names_are_flagged() {
    for sql in [
        "DELETE FROM {T} WHERE id = $1",
        "SELECT id FROM bins b JOIN {} l ON true",
        "INSERT INTO {table} (id) VALUES ($1)",
        "UPDATE ONLY {T} SET n = 1",
        "TRUNCATE TABLE {T}",
        "SELECT id FROM ",
        "LEFT JOIN ",
    ] {
        assert!(hides_a_table(sql), "{sql}");
    }
    for sql in [
        "SELECT id FROM bins WHERE n = {n}",
        "INSERT INTO bins (id) VALUES ($1) ON CONFLICT (id) DO UPDATE SET n = EXCLUDED.n",
        "SELECT a.n IS DISTINCT FROM {x} FROM bins a",
        "SELECT n FROM bins WHERE id = $1 FOR UPDATE",
        "skipping emptied update",
        "failed to read from {path}",
    ] {
        assert!(!hides_a_table(sql), "{sql}");
    }
}

#[test]
fn no_module_interpolates_a_table_name() {
    let root = support::backend_root();
    let mut offenders = Vec::new();
    for module in app::modules::registered() {
        for path in module_source_files(module.key().as_str()) {
            let source = fs::read_to_string(&path).expect("source file is UTF-8");
            for (line, literal, from_clause) in tagged_string_literals(&source) {
                let sql = if from_clause {
                    format!("FROM {literal}")
                } else {
                    literal
                };
                if hides_a_table(&sql) {
                    let file = path.strip_prefix(&root).unwrap_or(&path);
                    offenders.push(format!("{}:{line}", file.display()));
                }
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "a module builds a table name at runtime, the scan cannot see which table:\n{}",
        offenders.join("\n")
    );
}

fn synthetic() -> (
    BTreeMap<String, Option<String>>,
    BTreeMap<String, BTreeSet<String>>,
) {
    let kinds = BTreeMap::from([
        ("bins".to_owned(), None),
        ("waste".to_owned(), Some("bins".to_owned())),
    ]);
    let owned = BTreeMap::from([
        ("bins".to_owned(), BTreeSet::from(["bin_rows".to_owned()])),
        ("waste".to_owned(), BTreeSet::from(["tours".to_owned()])),
    ]);
    (kinds, owned)
}

#[test]
fn a_task_reads_its_inventorys_owned_tables() {
    let (kinds, owned) = synthetic();
    let readable = readable_tables("waste", &kinds, &owned);
    assert_eq!(
        readable,
        BTreeSet::from(["bin_rows".to_owned(), "tours".to_owned()])
    );
}

#[test]
fn an_inventory_reads_no_task_table() {
    let (kinds, owned) = synthetic();
    let readable = readable_tables("bins", &kinds, &owned);
    assert_eq!(readable, BTreeSet::from(["bin_rows".to_owned()]));
}
