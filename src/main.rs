mod engine;
mod shell;
mod store;

use std::env;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use engine::matches_keywords;
use store::{add_path, default_store_path, import_file, load_entries, now_secs, remove_path};

fn max_age() -> f64 {
    env::var("JKEY_MAXAGE")
        .ok()
        .and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(10_000.0)
}

fn is_excluded(path: &str) -> bool {
    if path == "/tmp" || path.starts_with("/tmp/") {
        return true;
    }
    if let Ok(excl) = env::var("JKEY_EXCLUDE_DIRS") {
        for pat in excl.split(':').filter(|s| !s.is_empty()) {
            if path == pat || path.starts_with(&format!("{}/", pat.trim_end_matches('/'))) {
                return true;
            }
        }
    }
    false
}

fn print_help() {
    println!(
        "jkey {} — Zero-bloat frecency directory jumper for Zsh & Fish\n\n\
         USAGE:\n  \
           jkey init <zsh|fish> [--cmd <name>]\n  \
           jkey add <path>...\n  \
           jkey query [--exclude <path>] [-i|--interactive] [-l|--list] [-s|--score] [keywords...]\n  \
           jkey remove <path>...\n  \
           jkey import <file>\n  \
           jkey stats",
        env!("CARGO_PKG_VERSION")
    );
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "-h" || args[0] == "--help" {
        print_help();
        return;
    }

    let store_path = default_store_path();

    match args[0].as_str() {
        "init" => {
            let shell_name = args.get(1).map(|s| s.as_str()).unwrap_or("zsh");
            let mut cmd = "j".to_string();
            let mut i = 2;
            while i < args.len() {
                if args[i] == "--cmd" {
                    if let Some(c) = args.get(i + 1) {
                        cmd = c.clone();
                        i += 2;
                        continue;
                    }
                }
                i += 1;
            }
            match shell_name {
                "zsh" => print!("{}", shell::init_zsh(&cmd)),
                "fish" => print!("{}", shell::init_fish(&cmd)),
                other => {
                    eprintln!("jkey: unsupported shell '{other}' (supported: zsh, fish)");
                    std::process::exit(1);
                }
            }
        }
        "add" => {
            let age = max_age();
            for p in args.iter().skip(1) {
                if p == "--" {
                    continue;
                }
                let norm = if p == "/" { p.as_str() } else { p.trim_end_matches(std::path::MAIN_SEPARATOR) };
                if !is_excluded(norm) && Path::new(norm).is_dir() {
                    if let Err(e) = add_path(&store_path, norm, age) {
                        eprintln!("jkey: add failed: {e}");
                        std::process::exit(1);
                    }
                }
            }
        }
        "remove" => {
            for p in args.iter().skip(1) {
                if p == "--" {
                    continue;
                }
                if let Err(e) = remove_path(&store_path, p) {
                    eprintln!("jkey: remove failed: {e}");
                    std::process::exit(1);
                }
            }
        }
        "import" => {
            let file = args.get(1).unwrap_or_else(|| {
                eprintln!("jkey: usage: jkey import <file>");
                std::process::exit(1);
            });
            match import_file(&store_path, Path::new(file)) {
                Ok(n) => println!("Imported {n} entries into {}", store_path.display()),
                Err(e) => {
                    eprintln!("jkey: import failed: {e}");
                    std::process::exit(1);
                }
            }
        }
        "clean" => {
            let entries = load_entries(&store_path).unwrap_or_default();
            let mut removed = 0usize;
            for e in entries {
                if e.path.starts_with("/mnt") || e.path.starts_with("/media") {
                    continue;
                }
                if !Path::new(&e.path).is_dir() {
                    if remove_path(&store_path, &e.path).is_ok() {
                        removed += 1;
                    }
                }
            }
            println!("Removed {removed} missing directories from {}", store_path.display());
        }
        "stats" => {
            let mut entries = load_entries(&store_path).unwrap_or_default();
            println!("Store: {}", store_path.display());
            println!("Directories: {}", entries.len());
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            entries.sort_by(|a, b| {
                b.score(now)
                    .partial_cmp(&a.score(now))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            if !entries.is_empty() {
                println!("Top 5:");
                for e in entries.iter().take(5) {
                    println!("  {:>7.1}  {}", e.score(now), e.path);
                }
            }
        }
        "query" => {
            let mut exclude: Option<String> = None;
            let mut interactive = false;
            let mut list = false;
            let mut show_score = false;
            let mut keywords: Vec<String> = Vec::new();
            let mut i = 1;
            let mut literal = false;

            while i < args.len() {
                let a = &args[i];
                if !literal {
                    match a.as_str() {
                        "--" => {
                            literal = true;
                            i += 1;
                            continue;
                        }
                        "--exclude" => {
                            exclude = args.get(i + 1).cloned();
                            i += 2;
                            continue;
                        }
                        "-i" | "--interactive" => {
                            interactive = true;
                            i += 1;
                            continue;
                        }
                        "-l" | "--list" => {
                            list = true;
                            i += 1;
                            continue;
                        }
                        "-s" | "--score" => {
                            show_score = true;
                            i += 1;
                            continue;
                        }
                        _ => {}
                    }
                }
                keywords.push(a.clone());
                i += 1;
            }

            let now = now_secs();
            let mut entries = load_entries(&store_path).unwrap_or_default();
            entries.sort_by(|a, b| {
                b.score(now)
                    .partial_cmp(&a.score(now))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });

            let matches: Vec<_> = entries
                .into_iter()
                .filter(|e| exclude.as_deref() != Some(e.path.as_str()))
                .filter(|e| matches_keywords(&e.path, &keywords))
                .filter(|e| Path::new(&e.path).is_dir())
                .collect();

            if matches.is_empty() {
                std::process::exit(1);
            }

            if interactive {
                let mut child = match Command::new("fzf")
                    .args(["--no-sort", "--height=40%", "--reverse"])
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .spawn()
                {
                    Ok(c) => c,
                    Err(e) => {
                        eprintln!("jkey: failed to launch fzf: {e}");
                        std::process::exit(1);
                    }
                };
                if let Some(mut stdin) = child.stdin.take() {
                    for m in &matches {
                        let _ = writeln!(stdin, "{}", m.path);
                    }
                }
                let out = child.wait_with_output().unwrap_or_else(|_| std::process::exit(1));
                if !out.status.success() {
                    std::process::exit(1);
                }
                print!("{}", String::from_utf8_lossy(&out.stdout));
            } else if list {
                for m in &matches {
                    if show_score {
                        println!("{:>6.1} {}", m.score(now).clamp(0.0, 9999.0), m.path);
                    } else {
                        println!("{}", m.path);
                    }
                }
            } else {
                println!("{}", matches[0].path);
            }
        }
        other => {
            eprintln!("jkey: unknown command '{other}'");
            print_help();
            std::process::exit(1);
        }
    }
}
