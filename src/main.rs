pub mod analyzer;
pub mod exporter;
pub mod formatting;
pub mod models;

use analyzer::{AnalyzerConfig, PackageAnalyzer};
use exporter::{export_wrapped_files, print_console_report};
use std::io::{self, Write};
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut config = AnalyzerConfig::default();
    let mut package_path_arg: Option<String> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--anonymize" | "-a" => {
                config.do_anonymize_guids = true;
            }
            "--cutoff-year" if i + 1 < args.len() => {
                if let Ok(yr) = args[i + 1].parse::<i64>() {
                    config.cutoff_year = yr;
                }
                i += 1;
            }
            arg if !arg.starts_with('-') && package_path_arg.is_none() => {
                package_path_arg = Some(arg.to_string());
            }
            _ => {}
        }
        i += 1;
    }

    let read_path = match package_path_arg {
        Some(p) => p,
        None => {
            println!("Discord Data Summarizer VCV2 (Rust Edition + Wrapped Exporter)");
            println!("Please enter directory/path of unzipped Discord data package");
            println!("Example: C:\\Downloads\\package");
            print!("> ");
            let _ = io::stdout().flush();
            let mut input = String::new();
            if io::stdin().read_line(&mut input).is_err() {
                eprintln!("FAIL: Could not read input from stdin.");
                std::process::exit(1);
            }
            input
        }
    };

    let cleaned_path = read_path.trim().trim_matches('"').trim_matches('\'');
    let package_dir = PathBuf::from(cleaned_path);

    if !package_dir.is_dir() {
        eprintln!("FAIL: Path does not exist: {}", package_dir.display());
        std::process::exit(1);
    }

    let mut analyzer = PackageAnalyzer::new(config);
    if let Err(err) = analyzer.process_package(&package_dir) {
        eprintln!("FAIL: {}", err);
        std::process::exit(1);
    }

    print_console_report(&analyzer);

    if let Err(err) = export_wrapped_files(&analyzer, &package_dir) {
        eprintln!("WARN: Could not write Wrapped export files: {}", err);
    }

    println!("Finished! Scroll up to review console stats or view my_discord_wrapped.html.");
}
