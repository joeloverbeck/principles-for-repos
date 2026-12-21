use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

const CORE: &str = "docs/principles/principles-for-repos.md";
const CURRENT: &str = "2026-09-30.1";
static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Repository(PathBuf);

impl Repository {
    fn candidate() -> Self {
        let repo = Self::current();
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        for entry in fs::read_dir(root.join("docs/principles")).unwrap() {
            let entry = entry.unwrap();
            fs::copy(
                entry.path(),
                repo.0.join("docs/principles").join(entry.file_name()),
            )
            .unwrap();
        }
        fs::copy(root.join("CLAUDE.md"), repo.0.join("CLAUDE.md")).unwrap();
        repo
    }

    fn current() -> Self {
        let path = std::env::temp_dir().join(format!(
            "principles-checker-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let cloned = Command::new("git")
            .args(["clone", "--quiet", "--shared", "--no-checkout"])
            .arg(env!("CARGO_MANIFEST_DIR"))
            .arg(&path)
            .output()
            .unwrap();
        assert!(
            cloned.status.success(),
            "{}",
            String::from_utf8_lossy(&cloned.stderr)
        );
        let source = Command::new("git")
            .current_dir(&path)
            .args(["show", &format!("{CURRENT}:{CORE}")])
            .output()
            .unwrap();
        assert!(source.status.success());
        fs::create_dir_all(path.join("docs/principles")).unwrap();
        fs::write(path.join(CORE), &source.stdout).unwrap();
        // The historical tag predates CLAUDE.md; use its exact canonical block
        // inside the instruction file as an adopter would.
        fs::write(path.join("CLAUDE.md"), &source.stdout).unwrap();
        Self(path)
    }

    // Only the disposable clone gets these comparison tags.
    fn tag(&self, name: &str) {
        for args in [
            vec!["add", "docs/principles", "CLAUDE.md"],
            vec![
                "-c",
                "user.name=Checker test",
                "-c",
                "user.email=checker@example.invalid",
                "commit",
                "--quiet",
                "-m",
                "Actual candidate comparison fixture",
            ],
            vec!["tag", name],
        ] {
            let output = Command::new("git")
                .current_dir(&self.0)
                .args(args)
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }

    fn check(&self, previous: &str) -> Output {
        Command::new(env!("CARGO_BIN_EXE_reading-checker"))
            .current_dir(&self.0)
            .args(["--previous", previous])
            .output()
            .unwrap()
    }

    fn replace(&self, old: &str, new: &str) {
        let source = fs::read_to_string(self.0.join(CORE)).unwrap();
        assert!(source.contains(old));
        let changed = source.replace(old, new);
        fs::write(self.0.join(CORE), &changed).unwrap();
        fs::write(self.0.join("CLAUDE.md"), &changed).unwrap();
    }

    fn compact_test_routes(&self) {
        let source = fs::read_to_string(self.0.join(CORE)).unwrap();
        let begin = "<!-- BEGIN PRINCIPLES-FOR-REPOS BOOTSTRAP 2026-09-30.1 -->";
        let end = "<!-- END PRINCIPLES-FOR-REPOS BOOTSTRAP 2026-09-30.1 -->";
        let start = source.find(begin).unwrap();
        let finish = source.find(end).unwrap() + end.len();
        // These counts are the independently inspected tagged heading census.
        // Only routing is artificial; every measured rule and definition byte
        // remains the real input. This is not an amendment candidate.
        let ids = [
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
        ]
        .into_iter()
        .flat_map(|(namespace, count)| {
            (1..=count).map(move |number| format!("`{namespace}-{number}`"))
        })
        .collect::<Vec<_>>()
        .join(", ");
        self.replace(&source[start..finish], &format!("{begin}\n### Mandatory reading\n\n- Before founding: read the complete constitution.\n- Before accepting or activating: read `PUB-1`.\n- Before using a test: read `PUB-1`.\n- Before merge, release: read `AUTH-1`, `AUTH-2`, `AUTH-3`, `PUB-1`.\n- Before other work: read {ids}.\n{end}"));
    }
}

#[test]
fn a_listed_module_must_exist() {
    let repo = Repository::candidate();
    fs::remove_file(repo.0.join("docs/principles/integration.md")).unwrap();
    let output = repo.check(CURRENT);
    assert_eq!(output.status.code(), Some(2));
    let errors = String::from_utf8(output.stderr).unwrap();
    assert!(
        errors.contains("cannot read module integration.md"),
        "{errors}"
    );
}

#[test]
fn an_available_module_needs_a_core_trigger() {
    let repo = Repository::candidate();
    let source = fs::read_to_string(repo.0.join(CORE)).unwrap();
    let row = source
        .lines()
        .find(|line| line.starts_with("| `integration.md`"))
        .unwrap();
    repo.replace(&format!("{row}\n"), "");
    let output = repo.check(CURRENT);
    assert_eq!(output.status.code(), Some(2));
    let errors = String::from_utf8(output.stderr).unwrap();
    assert!(
        errors.contains("module integration.md has no core trigger"),
        "{errors}"
    );
}

#[test]
fn complete_candidate_counts_all_modules_but_keeps_reference_core_only() {
    let repo = Repository::candidate();
    let output = repo.check(CURRENT);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        stdout.contains("reference: 31997 bytes (~8000 tokens), previous 94528, delta -62531"),
        "{stdout}"
    );
    assert!(stdout.contains("added rules: EVAL-1, EVAL-2, FID-1, FID-2, FID-3, FID-4, LONG-1, SEARCH-1, SEARCH-2, SEARCH-3, SEARCH-4, SEARCH-5, SIM-1, SIM-2, SIM-3, SIM-4\n"), "{stdout}");
    assert!(stdout.contains("removed rules: EVID-10\n"), "{stdout}");
    // Sum the complete files directly, independently of rule/table parsing.
    let bytes: u64 = fs::read_dir(repo.0.join("docs/principles"))
        .unwrap()
        .map(|entry| entry.unwrap().metadata().unwrap().len())
        .sum();
    assert!(
        stdout.contains(&format!("whole text: {bytes} bytes")),
        "{stdout}"
    );
}

#[test]
fn the_master_bootstrap_adopts_its_complete_module_supply() {
    let repo = Repository::candidate();
    repo.replace(
        ", `integration.md`, `longitudinal.md`.",
        ", `longitudinal.md`.",
    );
    let output = repo.check(CURRENT);
    assert_eq!(output.status.code(), Some(2));
    let errors = String::from_utf8(output.stderr).unwrap();
    assert!(
        errors.contains("master bootstrap adopted modules differ from core module supply"),
        "{errors}"
    );
}

#[test]
fn an_empty_supply_cannot_leave_modules_adopted() {
    let repo = Repository::candidate();
    let source = fs::read_to_string(repo.0.join(CORE)).unwrap();
    for row in source
        .lines()
        .filter(|line| line.starts_with("| `") && line.contains(".md` |"))
    {
        let filename = row.split('`').nth(1).unwrap();
        fs::remove_file(repo.0.join("docs/principles").join(filename)).unwrap();
        repo.replace(&format!("{row}\n"), "");
    }
    let output = repo.check(CURRENT);
    assert_eq!(output.status.code(), Some(2));
    let errors = String::from_utf8(output.stderr).unwrap();
    assert!(
        errors.contains("master bootstrap adopted modules differ from core module supply"),
        "{errors}"
    );
    let adoption = source
        .lines()
        .find(|line| line.starts_with("Adopted modules: "))
        .unwrap();
    repo.replace(adoption, "Adopted modules: none.");
    let output = repo.check(CURRENT);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn rejects_empty_module_trigger_wrong_namespace_and_duplicate_ids() {
    let repo = Repository::candidate();
    let source = fs::read_to_string(repo.0.join(CORE)).unwrap();
    let row = source
        .lines()
        .find(|line| line.starts_with("| `integration.md`"))
        .unwrap();
    repo.replace(row, "| `integration.md` | `INT` | |");
    let output = repo.check(CURRENT);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("missing or malformed module trigger")
    );

    let repo = Repository::candidate();
    repo.replace(
        "| `integration.md` | `INT` |",
        "| `integration.md` | `OTHER` |",
    );
    let output = repo.check(CURRENT);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("module namespace OTHER contains rule INT-1")
    );

    let repo = Repository::candidate();
    let path = repo.0.join("docs/principles/integration.md");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(path, text.replace("### INT-2 —", "### INT-1 —")).unwrap();
    let output = repo.check(CURRENT);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("duplicate rule INT-1"));
}

#[test]
fn module_table_cells_require_the_documented_backticks() {
    let repo = Repository::candidate();
    repo.replace("| `integration.md` | `INT` |", "| `integration.md` | INT |");
    let output = repo.check(CURRENT);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("invalid module declaration"));
}

#[test]
fn a_previous_modular_revision_includes_its_module_bytes_and_ids() {
    let repo = Repository::candidate();
    repo.tag("candidate-comparison");
    let output = repo.check("candidate-comparison");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        stdout.contains("added rules: (none)\nremoved rules: (none)\nmodified rules: (none)\n"),
        "{stdout}"
    );
    let whole = stdout
        .lines()
        .find(|line| line.starts_with("whole text:"))
        .unwrap();
    assert!(whole.ends_with("delta +0"), "{whole}");
}

#[test]
fn distinguishes_exact_rule_edits_from_added_and_removed_ids() {
    let repo = Repository::candidate();
    repo.tag("before");
    // A same-length body edit in a core rule and a title edit in a module.
    let core = fs::read_to_string(repo.0.join(CORE)).unwrap();
    let (prefix, rest) = core.split_once("### WORK-6 —").unwrap();
    let changed = rest.replacen("**Trigger:**", "**trigger:**", 1);
    fs::write(repo.0.join(CORE), format!("{prefix}### WORK-6 —{changed}")).unwrap();
    let module = repo.0.join("docs/principles/integration.md");
    let text = fs::read_to_string(&module).unwrap();
    let changed = text
        .replace("### INT-2 — ", "### INT-2 — Revised ")
        .replace("### INT-4 — ", "### INT-9 — ");
    fs::write(module, changed).unwrap();

    let output = repo.check("before");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = String::from_utf8(output.stdout).unwrap();
    assert!(
        report
            .ends_with("added rules: INT-9\nremoved rules: INT-4\nmodified rules: INT-2, WORK-6\n"),
        "{report}"
    );
}

#[test]
fn detects_a_same_length_module_body_edit() {
    let repo = Repository::candidate();
    repo.tag("before");
    let module = repo.0.join("docs/principles/integration.md");
    let text = fs::read_to_string(&module).unwrap();
    let changed = text.replacen("**Trigger:**", "**trigger:**", 1);
    fs::write(module, changed).unwrap();
    let output = repo.check("before");
    assert!(output.status.success());
    let report = String::from_utf8(output.stdout).unwrap();
    assert!(report.ends_with("modified rules: INT-1\n"), "{report}");
}

#[test]
fn counts_trailing_whitespace_but_excludes_the_module_preamble() {
    let repo = Repository::candidate();
    repo.tag("before");
    let module = repo.0.join("docs/principles/integration.md");
    let text = fs::read_to_string(&module).unwrap();
    for (suffix, expected) in [("", "(none)"), ("\n", "INT-4")] {
        fs::write(&module, format!("New introduction\n{text}{suffix}")).unwrap();
        let output = repo.check("before");
        assert!(output.status.success());
        let report = String::from_utf8(output.stdout).unwrap();
        assert!(
            report.ends_with(&format!("modified rules: {expected}\n")),
            "{report}"
        );
    }
}

#[test]
fn rejects_invalid_rule_sets_on_either_side_before_reporting_changes() {
    for (file, invalid, diagnostic) in [
        (CORE, "# Empty\n", "no rule headings found"),
        (
            CORE,
            "## WORK-1 — Wrong level\n",
            "malformed rule heading: ## WORK-1 — Wrong level",
        ),
        (
            "docs/principles/integration.md",
            "# Empty\n",
            "module namespace INT has no rules",
        ),
        (
            "docs/principles/integration.md",
            "### INT-1 — First\n### INT-1 — Again\n",
            "duplicate rule INT-1",
        ),
    ] {
        let repo = Repository::candidate();
        let path = repo.0.join(file);
        let original = fs::read(&path).unwrap();
        fs::write(&path, invalid).unwrap();
        let invalid_current = repo.check(CURRENT);
        repo.tag("invalid");
        fs::write(&path, original).unwrap();
        let invalid_previous = repo.check("invalid");
        for (side, output) in [("current", invalid_current), ("previous", invalid_previous)] {
            assert_eq!(output.status.code(), Some(2), "{side} {file}: {output:?}");
            assert_eq!(
                String::from_utf8_lossy(&output.stderr),
                format!("ERROR: {diagnostic}\n"),
                "{side} {file}"
            );
            assert!(output.stdout.is_empty(), "{side} {file}: {output:?}");
        }
    }
}

impl Drop for Repository {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn measures_tagged_revision_and_rejects_its_excess_reading() {
    let repo = Repository::current();
    let output = repo.check(CURRENT);
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("accept: 45520 bytes"), "{stdout}");
    assert!(stdout.contains("evidence: 30780 bytes"), "{stdout}");
    assert!(stdout.contains("merge: 8611 bytes"), "{stdout}");
    assert!(stdout.contains("definitions: 9617 bytes"), "{stdout}");
    assert!(
        stdout.contains("reference: 94528 bytes (~23632 tokens), previous 94528, delta +0"),
        "{stdout}"
    );
    assert!(stdout.contains("bootstrap: 5062 bytes"), "{stdout}");
    assert!(stdout.contains("whole text: 156372 bytes"), "{stdout}");
    // The interview's 94,583 includes this following section heading in its
    // standalone AGENT-5 count. Keep that quoted baseline pinned while exposing
    // the 55-byte difference from the specified next-heading boundary.
    let reference: usize = stdout
        .lines()
        .find_map(|line| line.strip_prefix("reference: "))
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap();
    let source = fs::read_to_string(repo.0.join(CORE)).unwrap();
    let following_heading = source
        .lines()
        .find(|line| line.starts_with("## 12. Implementation,"))
        .unwrap();
    assert_eq!(reference + following_heading.len() + 2, 94_583);
    assert_eq!(output.status.code(), Some(1));
    let errors = String::from_utf8(output.stderr).unwrap();
    assert!(errors.starts_with("FAIL: reference reading 94528 exceeds 32000 bytes\n"));
    assert!(errors.contains("FAIL: no reading trigger directly names:"));
    assert_eq!(errors.lines().count(), 2);
}

#[test]
fn compares_identifiers_with_an_independent_tag_heading_census() {
    let repo = Repository::current();
    let output = repo.check("2026-08-27.2");
    let stdout = String::from_utf8(output.stdout).unwrap();
    // Independently inspected with `git show TAG:docs/principles/principles-for-repos.md`
    // and `rg '^### [A-Z]+-[0-9]+'`: both real revisions have the same 59 IDs.
    assert!(stdout.contains("added rules: (none)"), "{stdout}");
    assert!(stdout.contains("removed rules: (none)"), "{stdout}");

    // One renamed heading demonstrates that empty historical differences are not
    // merely an always-empty report. Namespace references remain valid.
    repo.replace("### WORK-6 —", "### WORK-7 —");
    let output = repo.check(CURRENT);
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("added rules: WORK-7"), "{stdout}");
    assert!(stdout.contains("removed rules: WORK-6"), "{stdout}");
    assert!(stdout.contains("modified rules: (none)\n"), "{stdout}");
}

#[test]
fn rejects_a_bootstrap_one_byte_over_its_ceiling() {
    let repo = Repository::current();
    repo.replace("Reasonable doubt activates", "Reasonable  doubt activates");
    let output = repo.check(CURRENT);
    assert_eq!(output.status.code(), Some(1));
    let errors = String::from_utf8(output.stderr).unwrap();
    assert!(
        errors.contains("FAIL: bootstrap 5063 exceeds 5062 bytes"),
        "{errors}"
    );
}

#[test]
fn a_full_constitution_trigger_does_not_hide_an_unnamed_rule() {
    let repo = Repository::current();
    repo.compact_test_routes();
    repo.replace(", `GOV-3`", "");
    let output = repo.check(CURRENT);
    assert_eq!(output.status.code(), Some(1));
    let errors = String::from_utf8(output.stderr).unwrap();
    assert_eq!(errors, "FAIL: no reading trigger directly names: GOV-3\n");
}

#[test]
fn rejects_an_instruction_bootstrap_different_from_the_core() {
    let repo = Repository::current();
    let path = repo.0.join("CLAUDE.md");
    let instructions = fs::read_to_string(&path).unwrap();
    fs::write(
        path,
        instructions.replace("Reasonable doubt activates", "Any doubt activates"),
    )
    .unwrap();
    let output = repo.check(CURRENT);
    assert_eq!(output.status.code(), Some(1));
    let errors = String::from_utf8(output.stderr).unwrap();
    assert!(
        errors.contains("FAIL: CLAUDE.md bootstrap differs from the core"),
        "{errors}"
    );
}

#[test]
fn overlapping_routes_count_a_rule_once_and_can_pass_the_mechanical_checks() {
    let repo = Repository::current();
    repo.compact_test_routes();
    // This intentionally under-routed copy exercises mechanics, not semantic
    // adequacy or a proposed amendment. Other real triggers still name all IDs.
    let output = repo.check(CURRENT);
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("accept: 1407 bytes"), "{stdout}");
    assert!(stdout.contains("evidence: 1407 bytes"), "{stdout}");
    assert!(
        stdout.contains("reference: 18228 bytes (~4557 tokens), previous 94528, delta -76300"),
        "{stdout}"
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn missing_event_and_unknown_nonreference_trigger_fail_closed() {
    let repo = Repository::current();
    repo.replace("- Before using a test", "- Before evaluating a test");
    let output = repo.check(CURRENT);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("expected one evidence reading trigger")
    );

    let repo = Repository::current();
    repo.replace(": read `ADOPT`.", ": read `MISSING-1`.");
    let output = repo.check(CURRENT);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("unknown reading reference MISSING-1")
    );
}

#[test]
fn namespace_expansion_does_not_satisfy_direct_rule_reachability() {
    let repo = Repository::current();
    let output = repo.check(CURRENT);
    let errors = String::from_utf8(output.stderr).unwrap();
    assert!(
        errors.contains("FAIL: no reading trigger directly names: ADOPT-1"),
        "{errors}"
    );
}

#[test]
fn malformed_rule_heading_and_unclosed_reference_fail_closed() {
    let repo = Repository::current();
    repo.replace("### WORK-1 —", "### WORK-1 -");
    let output = repo.check(CURRENT);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("malformed rule heading")
    );

    let repo = Repository::current();
    repo.replace(": read `ADOPT`.", ": read `ADOPT");
    let output = repo.check(CURRENT);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("unclosed backtick")
    );
}
