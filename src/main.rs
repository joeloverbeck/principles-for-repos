use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::process::{Command, ExitCode};

const CORE: &str = "docs/principles/principles-for-repos.md";
const BUDGET: usize = 32_000;
const BOOTSTRAP_CEILING: usize = 5_062;
const EVENTS: [(&str, &str); 3] = [
    ("accept", "- Before accepting or activating"),
    ("evidence", "- Before using a test"),
    ("merge", "- Before merge,"),
];

struct Constitution {
    rules: BTreeMap<String, usize>,
    events: BTreeMap<&'static str, BTreeSet<String>>,
    directly_named: BTreeSet<String>,
    definitions: usize,
    bootstrap: String,
    whole: usize,
}

struct Reading {
    expanded: BTreeSet<String>,
    direct: BTreeSet<String>,
}

impl Constitution {
    fn parse(text: &str, require_events: bool) -> Result<Self, String> {
        let headings = headings(text);
        let mut rules = BTreeMap::new();
        let mut definitions = None;
        for (index, (start, line)) in headings.iter().enumerate() {
            let end = headings.get(index + 1).map_or(text.len(), |h| h.0);
            if line.ends_with("Normative definitions") && definitions.replace(end - start).is_some()
            {
                return Err("multiple definitions sections".into());
            }
            let first = line
                .trim_start_matches('#')
                .split_whitespace()
                .next()
                .unwrap_or("");
            if rule_id(first) {
                if !line.starts_with(&format!("### {first} — ")) {
                    return Err(format!("malformed rule heading: {line}"));
                }
                if rules.insert(first.to_owned(), end - start).is_some() {
                    return Err(format!("duplicate rule {first}"));
                }
            }
        }
        if rules.is_empty() {
            return Err("no rule headings found".into());
        }
        let bootstrap = bootstrap(text)?;
        let mut directly_named = BTreeSet::new();
        for line in bootstrap
            .lines()
            .filter(|line| line.starts_with("- Before "))
        {
            if !line.ends_with(": read the complete constitution.") {
                directly_named.extend(references(line, &rules)?.direct);
            }
        }
        let mut events = BTreeMap::new();
        for (event, prefix) in EVENTS {
            let lines: Vec<_> = bootstrap
                .lines()
                .filter(|line| line.starts_with(prefix))
                .collect();
            if lines.is_empty() && !require_events {
                continue;
            }
            if lines.len() != 1 {
                return Err(format!(
                    "expected one {event} reading trigger, found {}",
                    lines.len()
                ));
            }
            events.insert(event, references(lines[0], &rules)?.expanded);
        }
        Ok(Self {
            rules,
            events,
            directly_named,
            definitions: definitions.ok_or("missing Normative definitions section")?,
            bootstrap,
            whole: text.len(),
        })
    }

    fn reading(&self, ids: &BTreeSet<String>) -> usize {
        ids.iter().map(|id| self.rules[id]).sum()
    }

    fn reference(&self) -> usize {
        let ids = self.events.values().flatten().cloned().collect();
        self.reading(&ids) + self.definitions
    }
}

fn headings(text: &str) -> Vec<(usize, &str)> {
    let mut headings = Vec::new();
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if line.starts_with('#') {
            headings.push((offset, line.trim_end()));
        }
        offset += line.len();
    }
    headings
}

fn include_module(text: &str, namespace: &str, rules: &mut BTreeSet<String>) -> Result<(), String> {
    let mut found = false;
    for (_, line) in headings(text) {
        let id = line
            .trim_start_matches('#')
            .split_whitespace()
            .next()
            .unwrap_or("");
        if !rule_id(id) {
            continue;
        }
        if !line.starts_with(&format!("### {id} — ")) {
            return Err(format!("malformed rule heading: {line}"));
        }
        if !id.starts_with(&format!("{namespace}-")) {
            return Err(format!("module namespace {namespace} contains rule {id}"));
        }
        if !rules.insert(id.to_owned()) {
            return Err(format!("duplicate rule {id}"));
        }
        found = true;
    }
    if !found {
        return Err(format!("module namespace {namespace} has no rules"));
    }
    Ok(())
}

fn rule_id(id: &str) -> bool {
    let Some((namespace, number)) = id.split_once('-') else {
        return false;
    };
    !namespace.is_empty()
        && namespace.bytes().all(|b| b.is_ascii_uppercase())
        && !number.is_empty()
        && number.bytes().all(|b| b.is_ascii_digit())
}

fn bootstrap(text: &str) -> Result<String, String> {
    let mut starts = Vec::new();
    let mut ends = Vec::new();
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if line.starts_with("<!-- BEGIN PRINCIPLES-FOR-REPOS BOOTSTRAP ") {
            starts.push(offset);
        }
        if line.starts_with("<!-- END PRINCIPLES-FOR-REPOS BOOTSTRAP ") {
            ends.push(offset + line.len());
        }
        offset += line.len();
    }
    match (&starts[..], &ends[..]) {
        ([start], [end]) if start < end => Ok(text[*start..*end].to_owned()),
        _ => Err("expected exactly one ordered bootstrap marker pair".into()),
    }
}

fn references(line: &str, rules: &BTreeMap<String, usize>) -> Result<Reading, String> {
    let (_, reading) = line
        .split_once(": read ")
        .ok_or_else(|| format!("missing ': read ' in trigger: {line}"))?;
    if reading.bytes().filter(|byte| *byte == b'`').count() % 2 != 0 {
        return Err(format!("unclosed backtick in reading trigger: {line}"));
    }
    let mut ids = BTreeSet::new();
    let mut direct = BTreeSet::new();
    for reference in reading.split('`').skip(1).step_by(2) {
        if rules.contains_key(reference) {
            ids.insert(reference.to_owned());
            direct.insert(reference.to_owned());
        } else {
            let prefix = format!("{reference}-");
            let matches: Vec<_> = rules
                .keys()
                .filter(|id| id.starts_with(&prefix))
                .cloned()
                .collect();
            if matches.is_empty() {
                return Err(format!("unknown reading reference {reference}"));
            }
            ids.extend(matches);
        }
    }
    if ids.is_empty() {
        return Err(format!("no rule references in trigger: {line}"));
    }
    Ok(Reading {
        expanded: ids,
        direct,
    })
}

fn previous(tag: &str, path: &str) -> Result<String, String> {
    let output = Command::new("git")
        .args(["show", &format!("refs/tags/{tag}:{path}")])
        .output()
        .map_err(|error| format!("cannot run git: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "cannot read tag {tag} path {path}: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    String::from_utf8(output.stdout).map_err(|error| format!("tagged text is not UTF-8: {error}"))
}

fn modules(text: &str) -> Result<BTreeMap<String, String>, String> {
    let mut modules = BTreeMap::new();
    let mut in_table = false;
    for line in text.lines() {
        if line == "## Modules" {
            in_table = true;
            continue;
        }
        if in_table && line.starts_with('#') {
            break;
        }
        if !in_table || !line.starts_with("| `") {
            continue;
        }
        let cells: Vec<_> = line.trim_matches('|').split('|').map(str::trim).collect();
        if cells.len() != 3 || cells[2].is_empty() {
            return Err(format!("missing or malformed module trigger: {line}"));
        }
        let quoted = |cell: &str| cell.starts_with('`') && cell.ends_with('`') && cell.len() >= 2;
        if !quoted(cells[0]) || !quoted(cells[1]) {
            return Err(format!("invalid module declaration: {line}"));
        }
        let filename = &cells[0][1..cells[0].len() - 1];
        let namespace = &cells[1][1..cells[1].len() - 1];
        if !filename.ends_with(".md")
            || filename.contains('/')
            || filename.contains('\\')
            || namespace.is_empty()
            || !namespace.bytes().all(|b| b.is_ascii_uppercase())
        {
            return Err(format!("invalid module declaration: {line}"));
        }
        if modules
            .insert(filename.to_owned(), namespace.to_owned())
            .is_some()
        {
            return Err(format!("duplicate module declaration: {filename}"));
        }
    }
    Ok(modules)
}

fn check_master_adoption(
    bootstrap: &str,
    modules: &BTreeMap<String, String>,
) -> Result<(), String> {
    let lines: Vec<_> = bootstrap
        .lines()
        .filter_map(|line| line.strip_prefix("Adopted modules: "))
        .collect();
    if modules.is_empty() && lines.is_empty() {
        return Ok(());
    }
    let [line] = lines[..] else {
        return Err("expected one Adopted modules: line in master bootstrap".into());
    };
    let mut adopted = BTreeSet::new();
    if line != "none." {
        for item in line.strip_suffix('.').unwrap_or(line).split(", ") {
            let filename = item
                .strip_prefix('`')
                .and_then(|s| s.strip_suffix('`'))
                .ok_or("malformed Adopted modules: line")?;
            if !adopted.insert(filename.to_owned()) {
                return Err(format!("duplicate adopted module {filename}"));
            }
        }
    }
    if adopted != modules.keys().cloned().collect() {
        return Err("master bootstrap adopted modules differ from core module supply".into());
    }
    Ok(())
}

fn measure(name: &str, current: usize, previous: usize) {
    println!(
        "{name}: {current} bytes (~{} tokens), previous {previous}, delta {:+}",
        current.div_ceil(4),
        current as i128 - previous as i128
    );
}

fn run() -> Result<ExitCode, String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["--help"] {
        println!(
            "Usage: reading-checker --previous TAG\nRun in the repository root; compares the working tree with a local Git tag."
        );
        return Ok(ExitCode::SUCCESS);
    }
    let [option, tag] = &args[..] else {
        return Err("usage: reading-checker --previous TAG".into());
    };
    if option != "--previous" {
        return Err("usage: reading-checker --previous TAG".into());
    }
    let current_text =
        fs::read_to_string(CORE).map_err(|error| format!("cannot read {CORE}: {error}"))?;
    let current = Constitution::parse(&current_text, true)?;
    let declared_modules = modules(&current_text)?;
    for entry in
        fs::read_dir("docs/principles").map_err(|error| format!("cannot list modules: {error}"))?
    {
        let entry = entry.map_err(|error| format!("cannot list module: {error}"))?;
        let filename = entry
            .file_name()
            .into_string()
            .map_err(|_| "non-UTF-8 module filename")?;
        if filename.ends_with(".md")
            && filename != "principles-for-repos.md"
            && !declared_modules.contains_key(&filename)
        {
            return Err(format!("module {filename} has no core trigger"));
        }
    }
    check_master_adoption(&current.bootstrap, &declared_modules)?;
    let mut current_rules: BTreeSet<_> = current.rules.keys().cloned().collect();
    let mut current_whole = current.whole;
    for (filename, namespace) in &declared_modules {
        let text = fs::read_to_string(format!("docs/principles/{filename}"))
            .map_err(|error| format!("cannot read module {filename}: {error}"))?;
        include_module(&text, namespace, &mut current_rules)?;
        current_whole += text.len();
    }
    let old_text = previous(tag, CORE)?;
    let old = Constitution::parse(&old_text, false)?;
    let mut old_rules: BTreeSet<_> = old.rules.keys().cloned().collect();
    let mut old_whole = old.whole;
    for (filename, namespace) in modules(&old_text)? {
        let text = previous(tag, &format!("docs/principles/{filename}"))?;
        include_module(&text, &namespace, &mut old_rules)?;
        old_whole += text.len();
    }
    let instructions = fs::read_to_string("CLAUDE.md")
        .map_err(|error| format!("cannot read CLAUDE.md: {error}"))?;
    let instruction_bootstrap = bootstrap(&instructions)?;
    println!("Working tree compared with {tag}; approximate tokens = bytes / 4, rounded up.");
    for (event, _) in EVENTS {
        let bytes = current.reading(&current.events[event]);
        if let Some(ids) = old.events.get(event) {
            measure(event, bytes, old.reading(ids));
        } else {
            println!(
                "{event}: {bytes} bytes (~{} tokens), previous unavailable (no reference-event trigger)",
                bytes.div_ceil(4)
            );
        }
    }
    measure("definitions", current.definitions, old.definitions);
    if old.events.len() == EVENTS.len() {
        measure("reference", current.reference(), old.reference());
    } else {
        println!(
            "reference: {} bytes (~{} tokens), previous unavailable (missing reference-event trigger)",
            current.reference(),
            current.reference().div_ceil(4)
        );
    }
    measure("bootstrap", current.bootstrap.len(), old.bootstrap.len());
    measure("whole text", current_whole, old_whole);
    for (label, from, to) in [
        ("added", &current_rules, &old_rules),
        ("removed", &old_rules, &current_rules),
    ] {
        let ids: Vec<_> = from.difference(to).map(String::as_str).collect();
        println!(
            "{label} rules: {}",
            if ids.is_empty() {
                "(none)".to_owned()
            } else {
                ids.join(", ")
            }
        );
    }
    let mut failed = false;
    if current.reference() > BUDGET {
        eprintln!(
            "FAIL: reference reading {} exceeds {BUDGET} bytes",
            current.reference()
        );
        failed = true;
    }
    if current.bootstrap.len() > BOOTSTRAP_CEILING {
        eprintln!(
            "FAIL: bootstrap {} exceeds {BOOTSTRAP_CEILING} bytes",
            current.bootstrap.len()
        );
        failed = true;
    }
    let unnamed: Vec<_> = current
        .rules
        .keys()
        .filter(|id| !current.directly_named.contains(*id))
        .map(String::as_str)
        .collect();
    if !unnamed.is_empty() {
        eprintln!(
            "FAIL: no reading trigger directly names: {}",
            unnamed.join(", ")
        );
        failed = true;
    }
    if current.bootstrap != instruction_bootstrap {
        eprintln!("FAIL: CLAUDE.md bootstrap differs from the core");
        failed = true;
    }
    Ok(ExitCode::from(u8::from(failed)))
}

fn main() -> ExitCode {
    match run() {
        Ok(status) => status,
        Err(error) => {
            eprintln!("ERROR: {error}");
            ExitCode::from(2)
        }
    }
}
