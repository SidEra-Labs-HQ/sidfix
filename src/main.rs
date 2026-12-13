//! SidFix: explains error messages and how to fix them.
//! A SidEra Labs project. https://github.com/SidEra-Labs-HQ/sidfix

mod ai;
mod entry;
mod lint;
mod matcher;
mod new;
mod render;

use std::io::{self, IsTerminal, Read, Write};
use std::path::PathBuf;
use std::process::{Command, ExitCode, Stdio};
use std::thread;

use anstream::{eprintln, println};
use anstyle::{AnsiColor, Style};
use clap::{Parser, Subcommand};

use entry::Database;

const DIM: Style = Style::new().dimmed();
const WARN: Style = AnsiColor::Yellow.on_default().bold();
const OK: Style = AnsiColor::Green.on_default().bold();

#[derive(Parser)]
#[command(
    name = "sidfix",
    version,
    about = "Explains error messages and how to fix them. Works offline.",
    after_help = "Examples:\n  npm run dev 2>&1 | sidfix\n  sidfix run -- cargo build\n  sidfix \"Permission denied (publickey)\"\n  sidfix search docker"
)]
struct Cli {
    /// Error text to explain. Reads from stdin when piped.
    text: Vec<String>,

    /// Print the result as JSON (for editors, scripts and AI agents).
    #[arg(long, global = true)]
    json: bool,

    /// Ask a local or configured AI model when no entry matches.
    #[arg(long, global = true)]
    ai: bool,

    /// Use entries from this folder instead of the built-in ones.
    #[arg(long, global = true, env = "SIDFIX_PAGES", value_name = "DIR")]
    pages: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Cmd>,
}

#[derive(Subcommand)]
enum Cmd {
    /// Run a command; if it fails, explain the error.
    Run {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true, required = true)]
        command: Vec<String>,
    },
    /// Show one entry by id.
    Show { id: String },
    /// Find entries by tool or word.
    Search {
        #[arg(required = true)]
        words: Vec<String>,
    },
    /// List every entry.
    List,
    /// Check entries for mistakes (for contributors).
    Lint {
        /// Folder of entries. Defaults to ./pages, or the built-in entries.
        dir: Option<PathBuf>,
    },
    /// Start a new entry from an error you hit (for contributors).
    New {
        /// Area folder, e.g. node, python, git, docker.
        #[arg(long, default_value = "misc")]
        area: String,
        /// Where the pages folder is.
        #[arg(long, default_value = "pages")]
        out: PathBuf,
        /// Error text. Reads from stdin when piped.
        text: Vec<String>,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => code,
        Err(msg) => {
            eprintln!("{WARN}sidfix:{WARN:#} {msg}");
            ExitCode::from(2)
        }
    }
}

fn load(pages: &Option<PathBuf>) -> Result<Database, String> {
    match pages {
        Some(dir) => Database::from_dir(dir).map_err(|e| format!("can't read {}: {e}", dir.display())),
        None => Ok(Database::embedded()),
    }
}

fn run(cli: Cli) -> Result<ExitCode, String> {
    match cli.command {
        None => {
            let text = input_text(&cli.text)?;
            let Some(text) = text else {
                Cli::parse_from(["sidfix", "--help"]);
                return Ok(ExitCode::SUCCESS);
            };
            let db = load(&cli.pages)?;
            Ok(explain(&db, &text, cli.json, cli.ai))
        }
        Some(Cmd::Run { command }) => {
            let db = load(&cli.pages)?;
            run_and_explain(&db, &command, cli.json, cli.ai)
        }
        Some(Cmd::Show { id }) => {
            let db = load(&cli.pages)?;
            let e = db.get(&id).ok_or(format!("no entry with id `{id}`. Try `sidfix search`."))?;
            let m = matcher::Match { entry: e, score: 0, captures: Default::default() };
            if cli.json {
                println!("{}", render::match_json(&m));
            } else {
                render::print_match(&m, &[]);
            }
            Ok(ExitCode::SUCCESS)
        }
        Some(Cmd::Search { words }) => {
            let db = load(&cli.pages)?;
            let words: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
            let hits: Vec<_> = db
                .entries
                .iter()
                .filter(|e| {
                    let hay = format!("{} {} {}", e.front.id, e.front.title, e.front.tools.join(" ")).to_lowercase();
                    words.iter().all(|w| hay.contains(w.as_str()))
                })
                .collect();
            print_list(&hits, cli.json);
            Ok(if hits.is_empty() { ExitCode::from(1) } else { ExitCode::SUCCESS })
        }
        Some(Cmd::List) => {
            let db = load(&cli.pages)?;
            print_list(&db.entries.iter().collect::<Vec<_>>(), cli.json);
            Ok(ExitCode::SUCCESS)
        }
        Some(Cmd::Lint { dir }) => {
            let dir = dir.or(cli.pages).or_else(|| Some(PathBuf::from("pages")).filter(|p| p.is_dir()));
            let db = load(&dir)?;
            let report = lint::check(&db);
            let source = dir.map_or("built-in entries".to_string(), |d| d.display().to_string());
            if report.problems.is_empty() {
                println!(
                    "{OK}ok{OK:#} {} entries, {} examples in {source}. Every example is matched by its own entry.",
                    report.entries, report.examples
                );
                Ok(ExitCode::SUCCESS)
            } else {
                for p in &report.problems {
                    println!("{WARN}x{WARN:#} {p}");
                }
                println!("\n{} problem(s) in {source}.", report.problems.len());
                Ok(ExitCode::from(1))
            }
        }
        Some(Cmd::New { area, out, text }) => {
            let text = input_text(&text)?.ok_or("paste the error text, or pipe it in: `your-command 2>&1 | sidfix new`")?;
            let draft = if cli.ai { Some(ai::explain(&ai::Config::from_env(), &text)?) } else { None };
            let path = new::write_entry(&out, &area, &text, draft.as_deref())?;
            println!("{OK}created{OK:#} {}", path.display());
            println!("Now fill in the sections, tighten `match`, and run `sidfix lint`.");
            if draft.is_some() {
                println!("{WARN}The sections were drafted by AI. Check every command before you open a PR.{WARN:#}");
            }
            Ok(ExitCode::SUCCESS)
        }
    }
}

/// Text from arguments, or from stdin if it's piped. `None` if there is neither.
fn input_text(args: &[String]) -> Result<Option<String>, String> {
    if !args.is_empty() {
        return Ok(Some(args.join(" ")));
    }
    if io::stdin().is_terminal() {
        return Ok(None);
    }
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).map_err(|e| format!("can't read stdin: {e}"))?;
    Ok(Some(buf).filter(|s| !s.trim().is_empty()))
}

/// Print the explanation. Exit code 0 if something matched, 1 if not.
fn explain(db: &Database, text: &str, json: bool, use_ai: bool) -> ExitCode {
    let found = matcher::find(db, text);
    if let Some(best) = found.first() {
        if json {
            let all: Vec<_> = found.iter().take(4).map(render::match_json).collect();
            println!("{}", serde_json::json!({ "matches": all }));
        } else {
            let others: Vec<_> = found.iter().skip(1).take(3).collect();
            render::print_match(best, &others);
        }
        return ExitCode::SUCCESS;
    }

    if use_ai {
        let cfg = ai::Config::from_env();
        match ai::explain(&cfg, text) {
            Ok(answer) => {
                if json {
                    println!("{}", serde_json::json!({ "matches": [], "ai": { "model": cfg.model, "answer": answer } }));
                } else {
                    println!();
                    println!("  {WARN}AI guess{WARN:#} {DIM}({}, not reviewed by people){DIM:#}", cfg.model);
                    render::print_markdown(&answer);
                    println!();
                    println!("  {DIM}If this fixed it, add it for everyone: pipe the error into `sidfix new`.{DIM:#}");
                    println!();
                }
                return ExitCode::SUCCESS;
            }
            Err(e) => eprintln!("{WARN}sidfix:{WARN:#} AI lookup failed: {e}"),
        }
    }

    if json {
        println!("{}", serde_json::json!({ "matches": [] }));
    } else {
        println!("{DIM}sidfix: no known fix for this error yet.{DIM:#}");
        if !use_ai {
            println!("{DIM}Try `--ai` to ask a local model, or add an entry: `sidfix new`.{DIM:#}");
        }
    }
    ExitCode::from(1)
}

/// Run a command, show its output live, and explain it if it fails.
fn run_and_explain(db: &Database, command: &[String], json: bool, use_ai: bool) -> Result<ExitCode, String> {
    let mut child = spawn(command)?;
    let out = child.stdout.take().expect("piped stdout");
    let err = child.stderr.take().expect("piped stderr");
    let t_out = thread::spawn(move || tee(out, io::stdout()));
    let t_err = thread::spawn(move || tee(err, io::stderr()));
    let status = child.wait().map_err(|e| format!("command failed to run: {e}"))?;
    let mut captured = t_out.join().unwrap_or_default();
    captured.push_str(&t_err.join().unwrap_or_default());

    if status.success() {
        return Ok(ExitCode::SUCCESS);
    }
    let _ = explain(db, &captured, json, use_ai);
    let code = status.code().unwrap_or(1).clamp(1, 255);
    Ok(ExitCode::from(code as u8))
}

fn spawn(command: &[String]) -> Result<std::process::Child, String> {
    let piped = |c: &mut Command| {
        c.stdin(Stdio::inherit()).stdout(Stdio::piped()).stderr(Stdio::piped());
    };
    let mut cmd = Command::new(&command[0]);
    cmd.args(&command[1..]);
    piped(&mut cmd);
    match cmd.spawn() {
        Ok(c) => Ok(c),
        // On Windows, npm, yarn and friends are .cmd scripts that only cmd.exe can find.
        Err(e) if cfg!(windows) && e.kind() == io::ErrorKind::NotFound => {
            let mut cmd = Command::new("cmd");
            cmd.arg("/C").args(command);
            piped(&mut cmd);
            cmd.spawn().map_err(|e| format!("can't run `{}`: {e}", command[0]))
        }
        Err(e) => Err(format!("can't run `{}`: {e}", command[0])),
    }
}

/// Copy a stream to the terminal as it arrives, and keep a copy.
fn tee(mut from: impl Read, mut to: impl Write) -> String {
    let mut kept = Vec::new();
    let mut buf = [0u8; 8192];
    while let Ok(n) = from.read(&mut buf) {
        if n == 0 {
            break;
        }
        let _ = to.write_all(&buf[..n]);
        let _ = to.flush();
        kept.extend_from_slice(&buf[..n]);
    }
    String::from_utf8_lossy(&kept).into_owned()
}

fn print_list(entries: &[&entry::Entry], json: bool) {
    if json {
        let items: Vec<_> = entries
            .iter()
            .map(|e| serde_json::json!({ "id": e.front.id, "title": e.front.title, "tools": e.front.tools }))
            .collect();
        println!("{}", serde_json::Value::Array(items));
        return;
    }
    let width = entries.iter().map(|e| e.front.id.len()).max().unwrap_or(0);
    for e in entries {
        println!("{:width$}  {}", e.front.id, e.front.title);
    }
    if entries.is_empty() {
        println!("{DIM}No entries found.{DIM:#}");
    }
}
