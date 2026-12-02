//! `rule <ID>...`: the calling repository's constitution revision line, a
//! `**Rules:**` header naming the requested IDs, the text of each named rule
//! exactly as its file holds it so that a reading or a brief can quote it, and
//! an `**End of rules:**` trailer naming the printed IDs. It reads the core and
//! every module file in the caller's `docs/principles/`, never this
//! repository's copy, and fails naming each ID that no file holds.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const PRINCIPLES: &str = "docs/principles";
const CORE: &str = "principles-for-repos.md";
const REVISION: &str = "**Constitution revision:**";

/// A rule's text without the blank lines at its end.
fn quoted(rule: &str) -> &str {
    let mut rule = rule;
    while let Some(rest) = rule.strip_suffix('\n') {
        let start = rest.rfind('\n').map_or(0, |index| index + 1);
        if !rest[start..].trim().is_empty() {
            return rest;
        }
        rule = &rest[..start];
    }
    rule
}

/// The core's text, then every other Markdown file's, sorted by name.
fn documents(folder: &Path) -> Result<Vec<String>, String> {
    let list_error = |error| format!("cannot list {PRINCIPLES}: {error}");
    let mut names = Vec::new();
    for entry in fs::read_dir(folder).map_err(list_error)? {
        let name = entry.map_err(list_error)?.file_name();
        let name = name
            .to_str()
            .ok_or_else(|| format!("non-UTF-8 file name in {PRINCIPLES}"))?
            .to_owned();
        if name.ends_with(".md") && name != CORE {
            names.push(name);
        }
    }
    names.sort();
    names.insert(0, CORE.to_owned());
    names
        .iter()
        .map(|name| {
            fs::read_to_string(folder.join(name))
                .map_err(|error| format!("cannot read {PRINCIPLES}/{name}: {error}"))
        })
        .collect()
}

/// The caller's `docs/principles/`: in the working directory or the nearest
/// parent that holds the core, looking no further than the root of the
/// repository it is in (a directory holding `.git`).
fn principles() -> Result<PathBuf, String> {
    let here = std::env::current_dir()
        .map_err(|error| format!("cannot read the working directory: {error}"))?;
    for directory in here.ancestors() {
        let folder = directory.join(PRINCIPLES);
        if folder.join(CORE).is_file() {
            return Ok(folder);
        }
        if directory.join(".git").exists() {
            break;
        }
    }
    Err(format!(
        "no {PRINCIPLES}/{CORE} in {} or a parent directory within its repository",
        here.display()
    ))
}

fn run() -> Result<ExitCode, String> {
    let ids: Vec<_> = std::env::args().skip(1).collect();
    if ids.is_empty() {
        return Err("usage: rule <ID>... (such as WORK-1 INT-1)".into());
    }
    let documents = documents(&principles()?)?;
    let revision = documents[0]
        .lines()
        .find(|line| line.starts_with(REVISION))
        .ok_or_else(|| format!("no {REVISION} line in {PRINCIPLES}/{CORE}"))?;
    let mut rules = BTreeMap::new();
    for document in &documents {
        for (id, span) in constitution::rules(document)? {
            if rules.insert(id, quoted(&document[span])).is_some() {
                return Err(format!("duplicate rule {id} in {PRINCIPLES}"));
            }
        }
    }
    let mut text = format!("{revision}\n**Rules:** {}\n", ids.join(" "));
    let mut printed = Vec::new();
    let mut missing = Vec::new();
    for id in &ids {
        match rules.get(id.as_str()) {
            Some(rule) => {
                text.push('\n');
                text.push_str(rule);
                text.push('\n');
                printed.push(id.as_str());
            }
            None => missing.push(id),
        }
    }
    text.push_str("\n**End of rules:** ");
    if printed.is_empty() {
        text.push_str("(none)");
    } else {
        text.push_str(&printed.join(" "));
    }
    text.push('\n');
    print!("{text}");
    for id in &missing {
        eprintln!("rule: no rule {id} in {PRINCIPLES}");
    }
    Ok(ExitCode::from(u8::from(!missing.is_empty())))
}

fn main() -> ExitCode {
    match run() {
        Ok(status) => status,
        Err(error) => {
            eprintln!("rule: {error}");
            ExitCode::from(2)
        }
    }
}
