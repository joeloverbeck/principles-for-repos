use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};

type Result<T> = std::result::Result<T, String>;
const REPO: &str = "joeloverbeck/principles-for-repos";

fn require(condition: bool, message: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}

fn sha(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|c| c.is_ascii_hexdigit())
}

struct Publication<'a> {
    pr: &'a str,
    head: &'a str,
    base: &'a str,
    comment: &'a str,
    previous: &'a str,
    revision: Option<&'a str>,
}
impl Publication<'_> {
    fn check_remote(&self) -> Result<()> {
        let pull = run(
            "gh",
            &[
                "pr",
                "view",
                self.pr,
                "--repo",
                REPO,
                "--json",
                "state,isDraft,baseRefName,headRefOid,baseRefOid",
                "--jq",
                "[.state,.isDraft,.baseRefName,.headRefOid,.baseRefOid] | @tsv",
            ],
        )?;
        require(
            pull == format!("OPEN\tfalse\tmain\t{}\t{}", self.head, self.base),
            "PR state, head or base changed; requires an open, ready PR at the accepted head and reviewed base",
        )?;
        run("git", &["fetch", "--quiet", "origin", "main"])?;
        require(
            run("git", &["rev-parse", "origin/main"])? == self.base,
            "main differs from the reviewed base",
        )?;
        run(
            "git",
            &["merge-base", "--is-ancestor", self.base, self.head],
        )?;
        let comment = run(
            "gh",
            &[
                "api",
                &format!("repos/{REPO}/issues/comments/{}", self.comment),
                "--jq",
                ".body",
            ],
        )?;
        require(
            comment.contains(self.head),
            "authorization comment does not name the accepted head",
        )
    }

    fn publish(&self) -> Result<()> {
        require(
            sha(self.head) && sha(self.base),
            "head and base must be full commit SHAs",
        )?;
        require(
            [self.pr, self.comment]
                .iter()
                .all(|s| s.parse::<u64>().is_ok_and(|n| n > 0)),
            "PR and acceptance comment must be positive numbers",
        )?;
        let remote = run("git", &["remote", "get-url", "origin"])?;
        require(
            remote == format!("https://github.com/{REPO}.git")
                || remote == format!("git@github.com:{REPO}.git"),
            "origin must be the principles-for-repos owner repository",
        )?;
        let snapshot = Snapshot::read()?;
        require(
            snapshot.head == self.head,
            "checkout differs from the accepted head",
        )?;
        self.check_remote()?;
        let paths = run("git", &["diff", "--name-only", self.base, self.head])?;
        let constitution_changes = paths.lines().any(|p| p.starts_with("docs/principles/"));
        require(
            !constitution_changes || self.revision.is_some(),
            "constitutional changes require a revision label and exact-head human acceptance",
        )?;
        if let Some(revision) = self.revision {
            let label = revision.split_once('.');
            require(
                label.is_some_and(|(date, n)| {
                    date.len() == 10
                        && date.bytes().enumerate().all(|(i, c)| {
                            if i == 4 || i == 7 {
                                c == b'-'
                            } else {
                                c.is_ascii_digit()
                            }
                        })
                        && n.parse::<u32>().is_ok_and(|n| n > 0)
                }),
                "revision must have the form YYYY-MM-DD.N",
            )?;
            let core = fs::read_to_string("docs/principles/principles-for-repos.md")
                .map_err(|e| e.to_string())?;
            require(
                core.lines()
                    .any(|line| line == format!("**Constitution revision:** {revision}")),
                "revision does not match the core",
            )?;
            require(
                run("git", &["tag", "--list", revision])?.is_empty(),
                "local revision tag already exists; inspect before publication",
            )?;
            require(
                run(
                    "git",
                    &[
                        "ls-remote",
                        "--tags",
                        "origin",
                        &format!("refs/tags/{revision}"),
                    ],
                )?
                .is_empty(),
                "revision tag already exists; do not merge or overwrite it",
            )?;
        }
        let logs = verify(self.previous, &snapshot, Some(self))?;
        run("git", &["diff", "--check", self.base, self.head])?;
        self.check_remote()?;
        snapshot.unchanged()?;
        run(
            "gh",
            &[
                "pr",
                "merge",
                self.pr,
                "--repo",
                REPO,
                "--squash",
                "--match-head-commit",
                self.head,
            ],
        )?;
        // A failed post-merge check never triggers a retry or a tag. Inspect the
        // PR and retained logs: the merge is already an external effect.
        let merged = run(
            "gh",
            &[
                "pr",
                "view",
                self.pr,
                "--repo",
                REPO,
                "--json",
                "state,mergeCommit",
                "--jq",
                "if .state == \"MERGED\" then .mergeCommit.oid else empty end",
            ],
        )?;
        require(
            sha(&merged),
            "merge outcome unknown; inspect PR before any retry",
        )?;
        run("git", &["fetch", "--quiet", "origin", "main"])?;
        require(
            run("git", &["rev-parse", &format!("{merged}^{{tree}}")])? == snapshot.tree,
            "merged tree differs from verified candidate; no tag; inspect PR",
        )?;
        require(
            run("git", &["rev-parse", &format!("{merged}^")])? == self.base,
            "merge base changed during publication; no tag; inspect PR",
        )?;
        fs::write(logs.join("merged.txt"), format!("{merged}\n")).map_err(|e| e.to_string())?;
        if let Some(revision) = self.revision {
            run("git", &["tag", revision, &merged])?;
            run("git", &["push", "origin", &format!("refs/tags/{revision}")])?;
            let remote = run(
                "git",
                &[
                    "ls-remote",
                    "--tags",
                    "origin",
                    &format!("refs/tags/{revision}"),
                ],
            )?;
            require(
                remote == format!("{merged}\trefs/tags/{revision}"),
                "remote tag differs; inspect before recovery",
            )?;
        }
        eprintln!(
            "published {merged}; verified tree {}; logs {}",
            snapshot.tree,
            logs.display()
        );
        Ok(())
    }
}

fn run(program: &str, args: &[&str]) -> Result<String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("{program}: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "{program} {} failed ({}): {}",
            args.join(" "),
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    String::from_utf8(output.stdout)
        .map(|s| s.trim().to_owned())
        .map_err(|e| e.to_string())
}

#[derive(PartialEq, Debug)]
struct Snapshot {
    head: String,
    tree: String,
}
impl Snapshot {
    fn read() -> Result<Self> {
        if !run("git", &["status", "--porcelain", "--untracked-files=all"])?.is_empty() {
            return Err("commit or remove working-tree changes before verification".into());
        }
        Ok(Self {
            head: run("git", &["rev-parse", "HEAD"])?,
            tree: run("git", &["rev-parse", "HEAD^{tree}"])?,
        })
    }
    fn unchanged(&self) -> Result<()> {
        if Self::read()? != *self {
            return Err("candidate changed during verification; no publication".into());
        }
        Ok(())
    }
}

fn verify(
    previous: &str,
    snapshot: &Snapshot,
    publication: Option<&Publication<'_>>,
) -> Result<PathBuf> {
    let previous_ref = format!("refs/tags/{previous}^{{commit}}");
    let previous_commit = run("git", &["rev-parse", "--verify", &previous_ref])?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let logs = Path::new("target/repo-checks").join(format!("{}-{stamp}", snapshot.head));
    fs::create_dir_all(&logs).map_err(|e| e.to_string())?;
    fs::write(
        logs.join("candidate.txt"),
        format!(
            "head={}\ntree={}\nprevious={previous}\nprevious_commit={previous_commit}\n",
            snapshot.head, snapshot.tree
        ),
    )
    .map_err(|e| e.to_string())?;
    if let Some(publication) = publication {
        fs::write(
            logs.join("publication.txt"),
            format!(
                "pr={}\nbase={}\nacceptance_comment={}\n",
                publication.pr, publication.base, publication.comment
            ),
        )
        .map_err(|e| e.to_string())?;
    }
    eprintln!("verification logs: {}", logs.display());
    let checks: &[(&str, &str, &[&str])] = &[
        ("fmt", "cargo", &["fmt", "--check"]),
        (
            "clippy",
            "cargo",
            &[
                "clippy",
                "--locked",
                "--offline",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ],
        ),
        ("tests", "cargo", &["test", "--locked", "--offline"]),
        (
            "reading",
            "cargo",
            &[
                "run",
                "--locked",
                "--offline",
                "--bin",
                "reading-checker",
                "--",
                "--previous",
                previous,
            ],
        ),
        ("whitespace", "git", &["diff", "--check", "HEAD^"]),
    ];
    let result = (|| {
        for (name, program, args) in checks {
            eprintln!("verify: {name}");
            let log =
                fs::File::create(logs.join(format!("{name}.log"))).map_err(|e| e.to_string())?;
            let status = Command::new(program)
                .args(*args)
                .stdout(Stdio::from(log.try_clone().map_err(|e| e.to_string())?))
                .stderr(Stdio::from(log))
                .status()
                .map_err(|e| e.to_string())?;
            fs::write(logs.join(format!("{name}.status")), format!("{status}\n"))
                .map_err(|e| e.to_string())?;
            if !status.success() {
                return Err(format!("{name} failed; see {}", logs.display()));
            }
        }
        snapshot.unchanged()?;
        require(
            run("git", &["rev-parse", "--verify", &previous_ref])? == previous_commit,
            "comparison tag changed during verification",
        )
    })();
    fs::write(
        logs.join("result.txt"),
        match &result {
            Ok(()) => "passed\n".to_owned(),
            Err(e) => format!("FAILED: {e}\n"),
        },
    )
    .map_err(|e| e.to_string())?;
    result?;
    eprintln!("verify: passed at {}", snapshot.head);
    Ok(logs)
}

fn execute() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let root = run("git", &["rev-parse", "--show-toplevel"])?;
    env::set_current_dir(root).map_err(|e| e.to_string())?;
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["verify", previous] => { verify(previous, &Snapshot::read()?, None)?; Ok(()) },
        ["publish", pr, head, base, comment, previous, revision @ ..] if revision.len() <= 1 => Publication { pr, head, base, comment, previous, revision: revision.first().copied() }.publish(),
        _ => Err("usage: cargo run --bin repo -- verify <previous-tag>\n       cargo run --bin repo -- publish <pr> <accepted-head> <reviewed-base> <acceptance-comment-id> <previous-tag> [revision]".into()),
    }
}

fn main() -> ExitCode {
    match execute() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("repo: REFUSED: {e}");
            ExitCode::FAILURE
        }
    }
}
