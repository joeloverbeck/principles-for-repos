use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

// mudsong's fixtures (`crates/xtask/src/rules.rs`, `0946240`), as files.
const CORE: &str = "# Principles\n\n**Constitution revision:** 2026-11-15.1\n\n\
    ### WORK-1 — Governed work selection\n\n**Rule:** Name the outcome.\n\n\
    ### WORK-10 — Another\n\nText.\n\n## Modules\n";
const MODULE: &str = "# Integration\n\n### INT-1 — Handoff\n\n**Rule:** Prove it.\n";

/// A temporary calling repository holding `docs/principles/`.
struct Caller(PathBuf);

impl Caller {
    fn new(files: &[(&str, &str)]) -> Self {
        let root = std::env::temp_dir().join(format!(
            "principles-rule-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(root.join("docs/principles")).unwrap();
        for (name, text) in files {
            fs::write(root.join("docs/principles").join(name), text).unwrap();
        }
        Self(root)
    }

    fn fixture() -> Self {
        Self::new(&[
            ("principles-for-repos.md", CORE),
            ("integration.md", MODULE),
        ])
    }

    fn rule(&self, ids: &[&str]) -> Output {
        rule_in(&self.0, ids)
    }
}

impl Drop for Caller {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn rule_in(directory: &Path, ids: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rule"))
        .current_dir(directory)
        .args(ids)
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

#[test]
fn a_rule_runs_from_its_heading_to_the_next_heading_without_trailing_blank_lines() {
    let output = Caller::fixture().rule(&["WORK-1"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "**Constitution revision:** 2026-11-15.1\n\
         **Rules:** WORK-1\n\n\
         ### WORK-1 — Governed work selection\n\n**Rule:** Name the outcome.\n\n\
         **End of rules:** WORK-1\n"
    );
}

#[test]
fn an_id_is_not_taken_for_a_longer_one_it_begins() {
    let caller = Caller::fixture();
    let output = caller.rule(&["WORK-10"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "**Constitution revision:** 2026-11-15.1\n\
         **Rules:** WORK-10\n\n\
         ### WORK-10 — Another\n\nText.\n\n\
         **End of rules:** WORK-10\n"
    );
    let output = caller.rule(&["INT-"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        "**Constitution revision:** 2026-11-15.1\n\
         **Rules:** INT-\n\n\
         **End of rules:** (none)\n"
    );
    assert_eq!(stderr(&output), "rule: no rule INT- in docs/principles\n");
}

#[test]
fn the_revision_comes_first_and_modules_are_searched_too() {
    let output = Caller::fixture().rule(&["INT-1", "WORK-1"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "**Constitution revision:** 2026-11-15.1\n\
         **Rules:** INT-1 WORK-1\n\n\
         ### INT-1 — Handoff\n\n**Rule:** Prove it.\n\n\
         ### WORK-1 — Governed work selection\n\n**Rule:** Name the outcome.\n\n\
         **End of rules:** INT-1 WORK-1\n"
    );
}

#[test]
fn an_id_no_file_holds_is_named_after_the_others_print_and_fails() {
    let output = Caller::fixture().rule(&["WORK-1", "NOPE-9", "INT-1"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        "**Constitution revision:** 2026-11-15.1\n\
         **Rules:** WORK-1 NOPE-9 INT-1\n\n\
         ### WORK-1 — Governed work selection\n\n**Rule:** Name the outcome.\n\n\
         ### INT-1 — Handoff\n\n**Rule:** Prove it.\n\n\
         **End of rules:** WORK-1 INT-1\n"
    );
    assert_eq!(stderr(&output), "rule: no rule NOPE-9 in docs/principles\n");
}

#[test]
fn it_finds_the_callers_principles_from_a_subdirectory() {
    let caller = Caller::fixture();
    let nested = caller.0.join("src/deep");
    fs::create_dir_all(&nested).unwrap();
    let output = rule_in(&nested, &["INT-1"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "**Constitution revision:** 2026-11-15.1\n\
         **Rules:** INT-1\n\n\
         ### INT-1 — Handoff\n\n**Rule:** Prove it.\n\n\
         **End of rules:** INT-1\n"
    );
}

#[test]
fn all_missing_ids_print_none_trailer_and_fail() {
    let output = Caller::fixture().rule(&["NOPE-1", "NOPE-2"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        "**Constitution revision:** 2026-11-15.1\n\
         **Rules:** NOPE-1 NOPE-2\n\n\
         **End of rules:** (none)\n"
    );
    assert_eq!(
        stderr(&output),
        "rule: no rule NOPE-1 in docs/principles\n\
         rule: no rule NOPE-2 in docs/principles\n"
    );
}

#[test]
fn duplicate_requested_ids_print_in_requested_order_without_deduplication() {
    let output = Caller::fixture().rule(&["WORK-1", "INT-1", "WORK-1"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "**Constitution revision:** 2026-11-15.1\n\
         **Rules:** WORK-1 INT-1 WORK-1\n\n\
         ### WORK-1 — Governed work selection\n\n**Rule:** Name the outcome.\n\n\
         ### INT-1 — Handoff\n\n**Rule:** Prove it.\n\n\
         ### WORK-1 — Governed work selection\n\n**Rule:** Name the outcome.\n\n\
         **End of rules:** WORK-1 INT-1 WORK-1\n"
    );
}

#[test]
fn no_ids_no_core_or_a_rule_held_twice_fail_closed() {
    let output = Caller::fixture().rule(&[]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(stderr(&output).contains("usage: rule <ID>..."));

    let output = Caller::new(&[("integration.md", MODULE)]).rule(&["INT-1"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(stderr(&output).contains("no docs/principles/principles-for-repos.md in "));

    let output = Caller::new(&[
        ("principles-for-repos.md", CORE),
        ("integration.md", MODULE),
        ("copy.md", MODULE),
    ])
    .rule(&["WORK-1"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert_eq!(
        stderr(&output),
        "rule: duplicate rule INT-1 in docs/principles\n"
    );
}

/// Each rule in `text` as its ID and its text, found line by line,
/// independently of the parser the command uses: from a `### ID — ` line to
/// the line before the next heading, without trailing blank lines.
fn census(text: &str) -> Vec<(String, String)> {
    let mut rules: Vec<(String, Vec<&str>)> = Vec::new();
    let mut open = false;
    for line in text.lines() {
        if line.starts_with('#') {
            let mut words = line.split(' ');
            let id = match (words.next(), words.next(), words.next()) {
                (Some("###"), Some(id), Some("—")) => id,
                _ => "",
            };
            open = id.contains('-')
                && id
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-');
            if open {
                rules.push((id.to_owned(), vec![line]));
            }
        } else if open {
            rules.last_mut().unwrap().1.push(line);
        }
    }
    rules
        .into_iter()
        .map(|(id, mut lines)| {
            while lines.last().is_some_and(|line| line.trim().is_empty()) {
                lines.pop();
            }
            (id, lines.join("\n"))
        })
        .collect()
}

#[test]
fn every_rule_of_this_repositorys_principles_prints_byte_for_byte() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let core = fs::read_to_string(root.join("docs/principles/principles-for-repos.md")).unwrap();
    let mut rules = census(&core);
    let mut names: Vec<_> = fs::read_dir(root.join("docs/principles"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name != "principles-for-repos.md")
        .collect();
    names.sort();
    assert_eq!(names.len(), 6, "{names:?}");
    for name in names {
        rules.extend(census(
            &fs::read_to_string(root.join("docs/principles").join(name)).unwrap(),
        ));
    }
    let revision = core
        .lines()
        .find(|line| line.starts_with("**Constitution revision:** "))
        .unwrap();
    let ids: Vec<_> = rules.iter().map(|(id, _)| id.as_str()).collect();
    let list = ids.join(" ");
    let mut expected = format!("{revision}\n**Rules:** {list}\n");
    for (_, text) in &rules {
        expected.push('\n');
        expected.push_str(text);
        expected.push('\n');
    }
    expected.push_str(&format!("\n**End of rules:** {list}\n"));
    let output = rule_in(&root.join("src"), &ids);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(stdout(&output) == expected, "output differs from the files");
}

#[test]
fn it_reads_the_callers_revision_not_this_repositorys() {
    let tagged = Command::new("git")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "show",
            "2026-09-30.1:docs/principles/principles-for-repos.md",
        ])
        .output()
        .unwrap();
    assert!(
        tagged.status.success(),
        "{}",
        String::from_utf8_lossy(&tagged.stderr)
    );
    let core = String::from_utf8(tagged.stdout).unwrap();
    let rules = census(&core);
    // The tagged heading census that `tests/checker.rs` pins for this revision.
    let mut namespaces: Vec<(&str, usize)> = Vec::new();
    for (id, _) in &rules {
        let namespace = id.split('-').next().unwrap();
        match namespaces.iter_mut().find(|(name, _)| *name == namespace) {
            Some((_, count)) => *count += 1,
            None => namespaces.push((namespace, 1)),
        }
    }
    namespaces.sort();
    let mut pinned = [
        ("AUTH", 3),
        ("PURP", 6),
        ("WORK", 6),
        ("EVID", 10),
        ("SEM", 2),
        ("REP", 3),
        ("BOUND", 5),
        ("INT", 4),
        ("AGENT", 5),
        ("OPS", 7),
        ("PUB", 1),
        ("GOV", 3),
        ("ADOPT", 4),
    ];
    pinned.sort();
    assert_eq!(namespaces, pinned);

    let caller = Caller::new(&[("principles-for-repos.md", &core)]);
    let ids: Vec<_> = rules.iter().map(|(id, _)| id.as_str()).collect();
    let output = caller.rule(&ids);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    // The tagged line ends in a Markdown line break of two spaces.
    let list = ids.join(" ");
    let mut expected = format!("**Constitution revision:** 2026-09-30.1  \n**Rules:** {list}\n");
    for (_, text) in &rules {
        expected.push('\n');
        expected.push_str(text);
        expected.push('\n');
    }
    expected.push_str(&format!("\n**End of rules:** {list}\n"));
    assert!(
        stdout(&output) == expected,
        "output differs from the tagged file"
    );
}

#[test]
fn no_revision_line_a_malformed_heading_or_an_unreadable_file_fail_closed() {
    let output = Caller::new(&[(
        "principles-for-repos.md",
        &CORE.replace("**Constitution revision:** 2026-11-15.1\n", ""),
    )])
    .rule(&["WORK-1"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(stderr(&output).contains("no **Constitution revision:** line"));

    let output = Caller::new(&[
        ("principles-for-repos.md", CORE),
        (
            "integration.md",
            &MODULE.replace("### INT-1 —", "### INT-1 -"),
        ),
    ])
    .rule(&["WORK-1"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(stderr(&output).contains("malformed rule heading: ### INT-1 - Handoff"));

    let caller = Caller::fixture();
    fs::write(caller.0.join("docs/principles/binary.md"), [0xff, 0xfe]).unwrap();
    let output = caller.rule(&["WORK-1"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(stderr(&output).contains("cannot read docs/principles/binary.md"));
}

#[test]
fn it_does_not_look_past_the_root_of_the_calling_repository() {
    let caller = Caller::fixture();
    let nested = caller.0.join("vendor/other");
    fs::create_dir_all(nested.join(".git")).unwrap();
    let output = rule_in(&nested, &["WORK-1"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(stderr(&output).contains("no docs/principles/principles-for-repos.md in "));
}
