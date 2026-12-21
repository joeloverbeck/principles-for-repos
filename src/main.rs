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

type Rules = BTreeMap<String, String>;

struct Constitution {
    rules: Rules,
    events: BTreeMap<&'static str, BTreeSet<String>>,
    unnamed_core_rules: Vec<String>,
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
        let headings = constitution::headings(text);
        let mut definitions = None;
        for (index, (start, line)) in headings.iter().enumerate() {
            let end = headings.get(index + 1).map_or(text.len(), |h| h.0);
            if line.ends_with("Normative definitions") && definitions.replace(end - start).is_some()
            {
                return Err("multiple definitions sections".into());
            }
        }
        let mut rules = Rules::new();
        include_rules(text, None, &mut rules)?;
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
        // Only core rules need direct reading triggers. Modules are loaded later.
        let unnamed_core_rules = rules
            .keys()
            .filter(|id| !directly_named.contains(*id))
            .cloned()
            .collect();
        Ok(Self {
            rules,
            events,
            unnamed_core_rules,
            definitions: definitions.ok_or("missing Normative definitions section")?,
            bootstrap,
            whole: text.len(),
        })
    }

    fn reading(&self, ids: &BTreeSet<String>) -> usize {
        ids.iter().map(|id| self.rules[id].len()).sum()
    }

    fn reference(&self) -> usize {
        let ids = self.events.values().flatten().cloned().collect();
        self.reading(&ids) + self.definitions
    }
}

fn include_rules(text: &str, namespace: Option<&str>, rules: &mut Rules) -> Result<(), String> {
    let found = constitution::rules(text)?;
    if found.is_empty() {
        return Err(match namespace {
            Some(ns) => format!("module namespace {ns} has no rules"),
            None => "no rule headings found".into(),
        });
    }
    for (id, span) in found {
        if let Some(ns) = namespace
            && !id.starts_with(&format!("{ns}-"))
        {
            return Err(format!("module namespace {ns} contains rule {id}"));
        }
        if rules.insert(id.to_owned(), text[span].to_owned()).is_some() {
            return Err(format!("duplicate rule {id}"));
        }
    }
    Ok(())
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

fn references(line: &str, rules: &Rules) -> Result<Reading, String> {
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

fn report_rules<'a>(label: &str, ids: impl Iterator<Item = &'a String>) {
    let list = ids.map(String::as_str).collect::<Vec<_>>().join(", ");
    println!(
        "{label} rules: {}",
        if list.is_empty() { "(none)" } else { &list }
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
    let mut current = Constitution::parse(&current_text, true)?;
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
    for (filename, namespace) in &declared_modules {
        let text = fs::read_to_string(format!("docs/principles/{filename}"))
            .map_err(|error| format!("cannot read module {filename}: {error}"))?;
        include_rules(&text, Some(namespace), &mut current.rules)?;
        current.whole += text.len();
    }
    let old_text = previous(tag, CORE)?;
    let mut old = Constitution::parse(&old_text, false)?;
    for (filename, namespace) in modules(&old_text)? {
        let text = previous(tag, &format!("docs/principles/{filename}"))?;
        include_rules(&text, Some(&namespace), &mut old.rules)?;
        old.whole += text.len();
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
    measure("whole text", current.whole, old.whole);
    report_rules(
        "added",
        current
            .rules
            .keys()
            .filter(|id| !old.rules.contains_key(*id)),
    );
    report_rules(
        "removed",
        old.rules
            .keys()
            .filter(|id| !current.rules.contains_key(*id)),
    );
    report_rules(
        "modified",
        current
            .rules
            .iter()
            .filter_map(|(id, text)| (old.rules.get(id)? != text).then_some(id)),
    );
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
    if !current.unnamed_core_rules.is_empty() {
        eprintln!(
            "FAIL: no reading trigger directly names: {}",
            current.unnamed_core_rules.join(", ")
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
