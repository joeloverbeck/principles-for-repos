use std::{env, fs, io::Write, path::Path};

fn main() {
    let args: Vec<String> = env::args().collect();
    let name = Path::new(&args[0]).file_name().unwrap().to_str().unwrap();
    let command = format!("{name} {}", args[1..].join(" "));
    let trace = env::var("TRACE").unwrap();
    let mut log = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&trace)
        .unwrap();
    writeln!(log, "{command}").unwrap();
    if env::var("FAIL_COMMAND").is_ok_and(|s| command.contains(&s)) {
        eprintln!("injected command failure");
        std::process::exit(42);
    }
    let head = "a".repeat(40);
    let base = "b".repeat(40);
    let tree = "c".repeat(40);
    if name == "git" {
        match args[1].as_str() {
            "remote" => println!("https://github.com/joeloverbeck/principles-for-repos.git"),
            "rev-parse" => match args[2].as_str() {
                "--show-toplevel" => println!("{}", env::current_dir().unwrap().display()),
                "HEAD" => println!("{head}"),
                "origin/main" => println!("{base}"),
                value if value.ends_with('^') => println!("{base}"),
                value if value.starts_with('d') && env::var_os("BAD_MERGE_TREE").is_some() => {
                    println!("{}", "e".repeat(40))
                }
                _ => println!("{tree}"),
            },
            "diff" if args.iter().any(|s| s == "--name-only") => println!(
                "{}",
                if env::var_os("CONSTITUTION_CHANGED").is_some() {
                    "docs/principles/principles-for-repos.md"
                } else {
                    "README.md"
                }
            ),
            "ls-remote" if fs::read_to_string(&trace).unwrap().contains("git push") => {
                println!("{}\trefs/tags/2026-11-16.1", "d".repeat(40))
            }
            _ => (),
        }
    } else if name == "gh" {
        if args[1..].starts_with(&["pr".into(), "view".into()]) {
            if args.iter().any(|s| s.contains("mergeCommit")) {
                println!("{}", "d".repeat(40));
            } else {
                let changed = env::var_os("CHANGE_HEAD").is_some()
                    && fs::read_to_string(&trace).unwrap().contains("cargo fmt");
                println!(
                    "OPEN\tfalse\tmain\t{}\t{base}",
                    if changed { "e".repeat(40) } else { head }
                );
            }
        } else if command.contains("issues/comments/") {
            if env::var_os("MISSING_ACCEPTANCE").is_none() {
                println!("Accepted head: {head}");
            }
        }
    }
}
