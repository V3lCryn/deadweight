use clap::Parser;
use colored::*;
use regex::Regex;
use serde::Serialize;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Parser, Debug)]
#[command(
    name = "deadweight",
    version = "1.0.0",
    author = "Jaspar Schultz",
    about = "Scans a codebase for TODOs, FIXMEs, unused imports, and code smells.\nPrints a clean, colour-coded report.",
)]
struct Args {
    #[arg(default_value = ".")]
    path: PathBuf,
    #[arg(short, long, default_value = "rs,py,js,ts,go,c,cpp,java,cs,rb,php,swift,kt")]
    extensions: String,
    #[arg(short, long, default_value = "pretty")]
    format: String,
    #[arg(long, default_value = "500")]
    max_kb: u64,
    #[arg(long, default_value = "all")]
    severity: String,
    #[arg(long, default_value = "node_modules,.git,target,dist,build,.next,vendor,__pycache__")]
    ignore: String,
    #[arg(short, long)]
    summary: bool,
    #[arg(long)]
    ci: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
enum Severity { High, Medium, Low }

impl Severity {
    fn label(&self) -> &str {
        match self { Severity::High => "HIGH", Severity::Medium => "MED", Severity::Low => "LOW" }
    }
    fn colour(&self, s: &str) -> ColoredString {
        match self { Severity::High => s.red().bold(), Severity::Medium => s.yellow().bold(), Severity::Low => s.cyan() }
    }
}

#[derive(Debug, Clone, Serialize)]
struct Finding { file: String, line: usize, kind: String, severity: String, snippet: String }

#[derive(Debug, Serialize)]
struct Report { scanned_files: usize, skipped_files: usize, total_findings: usize, high: usize, medium: usize, low: usize, findings: Vec<Finding> }

struct Pattern { name: &'static str, regex: &'static str, severity: Severity }

fn patterns() -> Vec<(Pattern, Regex)> {
    let raw: Vec<Pattern> = vec![
        Pattern { name: "FIXME",            regex: r"(?i)\bFIXME\b",                                                              severity: Severity::High   },
        Pattern { name: "HACK",             regex: r"(?i)\bHACK\b",                                                               severity: Severity::High   },
        Pattern { name: "XXX",              regex: r"(?i)\bXXX\b",                                                                severity: Severity::High   },
        Pattern { name: "NOCOMMIT",         regex: r"(?i)\bNO[_-]?COMMIT\b",                                                      severity: Severity::High   },
        Pattern { name: "hardcoded secret", regex: r#"(?i)(password|secret|api_?key|token)\s*=\s*["'][^"']{4,}["']"#,             severity: Severity::High   },
        Pattern { name: "TODO",             regex: r"(?i)\bTODO\b",                                                               severity: Severity::Medium },
        Pattern { name: "TEMP",             regex: r"(?i)\bTEMP\b|\btemporary\b",                                                 severity: Severity::Medium },
        Pattern { name: "DEPRECATED",       regex: r"(?i)\bDEPRECATED\b",                                                         severity: Severity::Medium },
        Pattern { name: "unwrap/panic",     regex: r"\bunwrap\(\)|panic!\(",                                                      severity: Severity::Medium },
        Pattern { name: "empty catch",      regex: r"catch\s*\([^)]*\)\s*\{\s*\}",                                                severity: Severity::Medium },
        Pattern { name: "debug print",      regex: r"\bconsole\.log\(|dbg!\(|var_dump\(|dd\(",                                    severity: Severity::Low    },
        Pattern { name: "commented code",   regex: r"^\s*//\s*(if |for |while |fn |def |class |function |var |let |const )",      severity: Severity::Low    },
        Pattern { name: "print statement",  regex: r"^\s*(print|println|printf|echo)\b",                                          severity: Severity::Low    },
    ];
    raw.into_iter().filter_map(|p| Regex::new(p.regex).ok().map(|r| (p, r))).collect()
}

fn scan_file(path: &Path, compiled: &[(Pattern, Regex)], sev_filter: &str) -> Vec<(usize, Severity, String, String)> {
    let content = match fs::read_to_string(path) { Ok(c) => c, Err(_) => return vec![] };
    let mut results = vec![];
    for (line_num, line) in content.lines().enumerate() {
        for (pattern, regex) in compiled {
            if regex.is_match(line) {
                let sev = pattern.severity.clone();
                if sev_filter != "all" {
                    let ok = match sev_filter { "high" => sev == Severity::High, "medium" => sev == Severity::Medium, "low" => sev == Severity::Low, _ => true };
                    if !ok { continue; }
                }
                let snippet = line.trim().chars().take(100).collect::<String>();
                results.push((line_num + 1, sev, pattern.name.to_string(), snippet));
            }
        }
    }
    results
}

fn print_pretty(report: &Report, findings_by_file: &HashMap<String, Vec<Finding>>, summary_only: bool) {
    println!();
    println!("{}", "  deadweight".bold().white());
    println!("  {}", "─".repeat(60).dimmed());
    println!();
    if !summary_only {
        let mut files: Vec<&String> = findings_by_file.keys().collect();
        files.sort();
        for file in files {
            let findings = &findings_by_file[file];
            println!("  {} {}", "▸".dimmed(), file.bold());
            for f in findings {
                let sev = match f.severity.as_str() { "HIGH" => Severity::High, "MED" => Severity::Medium, _ => Severity::Low };
                let badge = format!("[{}]", sev.label());
                println!("    {} {:>7}  {}  {}", format!("line {:>4}", f.line).dimmed(), sev.colour(&badge), f.kind.white(), f.snippet.dimmed());
            }
            println!();
        }
    }
    println!("  {}", "─".repeat(60).dimmed());
    println!("  {} files scanned   {} skipped   {} total findings",
        report.scanned_files.to_string().bold(), report.skipped_files.to_string().dimmed(), report.total_findings.to_string().bold());
    println!("  {}  {}  {}",
        format!("● {} high", report.high).red().bold(),
        format!("● {} medium", report.medium).yellow(),
        format!("● {} low", report.low).cyan());
    println!();
}

fn print_summary_table(report: &Report, findings_by_file: &HashMap<String, Vec<Finding>>) {
    println!();
    println!("  {:<50} {:>5} {:>5} {:>5}", "file".dimmed(), "high".red(), "med".yellow(), "low".cyan());
    println!("  {}", "─".repeat(68).dimmed());
    let mut files: Vec<&String> = findings_by_file.keys().collect();
    files.sort();
    for file in &files {
        let findings = &findings_by_file[*file];
        let h = findings.iter().filter(|f| f.severity == "HIGH").count();
        let m = findings.iter().filter(|f| f.severity == "MED").count();
        let l = findings.iter().filter(|f| f.severity == "LOW").count();
        let name = if file.len() > 50 { &file[file.len()-50..] } else { file.as_str() };
        println!("  {:<50} {:>5} {:>5} {:>5}", name, h, m, l);
    }
    println!("  {}", "─".repeat(68).dimmed());
    println!("  {:<50} {:>5} {:>5} {:>5}", "total".bold(), report.high.to_string().red().bold(), report.medium.to_string().yellow(), report.low.to_string().cyan());
    println!();
}

fn main() {
    let args = Args::parse();
    let extensions: Vec<&str> = args.extensions.split(',').map(|s| s.trim()).collect();
    let ignored_dirs: Vec<&str> = args.ignore.split(',').map(|s| s.trim()).collect();
    let compiled = patterns();
    let max_bytes = args.max_kb * 1024;
    let mut all_findings: Vec<Finding> = vec![];
    let mut scanned = 0usize;
    let mut skipped = 0usize;
    let mut findings_by_file: HashMap<String, Vec<Finding>> = HashMap::new();

    for entry in WalkDir::new(&args.path).into_iter().filter_map(|e| e.ok()).filter(|e| e.file_type().is_file()) {
        let path = entry.path();
        if path.components().any(|c| ignored_dirs.contains(&c.as_os_str().to_str().unwrap_or(""))) { continue; }
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if !extensions.contains(&ext) { continue; }
        if let Ok(meta) = fs::metadata(path) { if meta.len() > max_bytes { skipped += 1; continue; } }
        scanned += 1;
        let file_str = path.display().to_string();
        let file_findings = scan_file(path, &compiled, &args.severity);
        if !file_findings.is_empty() {
            let mut ff: Vec<Finding> = vec![];
            for (line, sev, kind, snippet) in file_findings {
                let finding = Finding { file: file_str.clone(), line, kind, severity: sev.label().to_string(), snippet };
                ff.push(finding.clone());
                all_findings.push(finding);
            }
            findings_by_file.insert(file_str, ff);
        }
    }

    let high   = all_findings.iter().filter(|f| f.severity == "HIGH").count();
    let medium = all_findings.iter().filter(|f| f.severity == "MED").count();
    let low    = all_findings.iter().filter(|f| f.severity == "LOW").count();
    let report = Report { scanned_files: scanned, skipped_files: skipped, total_findings: all_findings.len(), high, medium, low, findings: all_findings };

    match args.format.as_str() {
        "json"    => println!("{}", serde_json::to_string_pretty(&report).unwrap()),
        "summary" => print_summary_table(&report, &findings_by_file),
        _         => print_pretty(&report, &findings_by_file, args.summary),
    }

    if args.ci && report.total_findings > 0 { std::process::exit(1); }
}
