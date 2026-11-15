use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::{
        OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
};

static TOOL: OnceLock<PathBuf> = OnceLock::new();
static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Case(PathBuf);
impl Case {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "principles-publication-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(path.join("bin")).unwrap();
        let tool = TOOL.get_or_init(|| {
            let exe = std::env::temp_dir()
                .join(format!("principles-command-double-{}", std::process::id()));
            assert!(
                Command::new("rustc")
                    .args(["--edition=2024", "tests/support/commands.rs", "-o"])
                    .arg(&exe)
                    .status()
                    .unwrap()
                    .success()
            );
            exe
        });
        for name in ["git", "cargo", "gh"] {
            fs::copy(tool, path.join("bin").join(name)).unwrap();
        }
        Self(path)
    }
    fn run(&self, args: &[&str], fail: Option<&str>) -> std::process::Output {
        self.run_env(args, fail, None)
    }
    fn run_env(
        &self,
        args: &[&str],
        fail: Option<&str>,
        extra: Option<(&str, &str)>,
    ) -> std::process::Output {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_repo"));
        cmd.current_dir(&self.0)
            .args(args)
            .env("PATH", self.0.join("bin"))
            .env("TRACE", self.0.join("trace"));
        if let Some(fail) = fail {
            cmd.env("FAIL_COMMAND", fail);
        }
        if let Some((key, value)) = extra {
            cmd.env(key, value);
        }
        cmd.output().unwrap()
    }
    fn trace(&self) -> String {
        fs::read_to_string(self.0.join("trace")).unwrap_or_default()
    }
}

#[test]
fn every_failed_prerequisite_prevents_publication() {
    for failure in [
        "cargo fmt",
        "cargo clippy",
        "cargo test",
        "--bin reading-checker",
        "git diff --check",
        "issues/comments/",
        "git fetch",
    ] {
        let case = Case::new();
        let result = case.run(
            &[
                "publish",
                "8",
                &"a".repeat(40),
                &"b".repeat(40),
                "123",
                "2026-09-30.1",
            ],
            Some(failure),
        );
        assert!(!result.status.success(), "{failure}");
        assert!(!case.trace().contains("gh pr merge"), "{failure}");
        assert!(!case.trace().contains("git tag"), "{failure}");
    }
}

#[test]
fn a_head_changed_while_checks_run_is_not_merged() {
    let case = Case::new();
    let result = case.run_env(
        &[
            "publish",
            "8",
            &"a".repeat(40),
            &"b".repeat(40),
            "123",
            "2026-09-30.1",
        ],
        None,
        Some(("CHANGE_HEAD", "yes")),
    );
    assert!(!result.status.success());
    assert!(case.trace().contains("cargo test"));
    assert!(!case.trace().contains("gh pr merge"));
}

#[test]
fn constitutional_publication_requires_a_revision_and_an_authorization_record() {
    for setting in ["CONSTITUTION_CHANGED", "MISSING_ACCEPTANCE"] {
        let case = Case::new();
        let result = case.run_env(
            &[
                "publish",
                "8",
                &"a".repeat(40),
                &"b".repeat(40),
                "123",
                "2026-09-30.1",
            ],
            None,
            Some((setting, "yes")),
        );
        assert!(!result.status.success(), "{setting}");
        assert!(!case.trace().contains("gh pr merge"));
    }
}

#[test]
fn tag_is_published_only_after_the_merged_tree_matches() {
    for bad_tree in [false, true] {
        let case = Case::new();
        fs::create_dir_all(case.0.join("docs/principles")).unwrap();
        fs::write(
            case.0.join("docs/principles/principles-for-repos.md"),
            "**Constitution revision:** 2026-11-16.1\n",
        )
        .unwrap();
        let result = case.run_env(
            &[
                "publish",
                "8",
                &"a".repeat(40),
                &"b".repeat(40),
                "123",
                "2026-09-30.1",
                "2026-11-16.1",
            ],
            None,
            bad_tree.then_some(("BAD_MERGE_TREE", "yes")),
        );
        assert_eq!(
            result.status.success(),
            !bad_tree,
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert_eq!(case.trace().contains("git push"), !bad_tree);
        if !bad_tree {
            assert!(
                case.trace()
                    .contains(&format!("git tag 2026-11-16.1 {}", "d".repeat(40)))
            );
        }
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn verification_failure_stops_before_later_checks() {
    let case = Case::new();
    let result = case.run(&["verify", "2026-09-30.1"], Some("cargo fmt"));
    assert!(
        !result.status.success(),
        "format failure must fail verification"
    );
    assert!(case.trace().contains("cargo fmt"));
    assert!(!case.trace().contains("cargo clippy"));
    assert!(!case.trace().contains("gh "));
}

#[test]
fn a_failed_publication_check_retains_the_reviewed_base() {
    let case = Case::new();
    let result = case.run(
        &[
            "publish",
            "8",
            &"a".repeat(40),
            &"b".repeat(40),
            "123",
            "2026-09-30.1",
        ],
        Some("cargo fmt"),
    );
    assert!(!result.status.success());
    let attempt = fs::read_dir(case.0.join("target/repo-checks"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let metadata = fs::read_to_string(attempt.join("publication.txt"))
        .expect("failed attempt must retain publication identities");
    assert!(metadata.contains(&format!("base={}", "b".repeat(40))));
    assert!(metadata.contains("pr=8\n"));
    assert!(metadata.contains("acceptance_comment=123\n"));
}

#[test]
fn publication_runs_verification_before_merging_the_exact_head() {
    let case = Case::new();
    let result = case.run(
        &[
            "publish",
            "8",
            &"a".repeat(40),
            &"b".repeat(40),
            "123",
            "2026-09-30.1",
        ],
        None,
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let trace = case.trace();
    assert!(trace.find("cargo test").unwrap() < trace.find("gh pr merge").unwrap());
    assert!(trace.contains(&format!("--match-head-commit {}", "a".repeat(40))));
    assert!(!trace.contains("git tag"));
}
