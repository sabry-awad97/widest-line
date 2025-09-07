use clap::Parser;
use colored::*;
use std::fs;
use std::io::{self, Read};
use widest_line::widest_line;

/// 🦀 Find the widest line in text with Unicode and ANSI support
#[derive(Parser)]
#[command(name = "widest-line")]
#[command(version = "0.1.0")]
#[command(author = "Dr. Sabry <dr.sabry1997@gmail.com>")]
#[command(about = "Find the widest line in text with Unicode and ANSI support")]
struct Cli {
    /// Input file to analyze (use '-' for stdin)
    #[arg(short, long, value_name = "FILE")]
    file: Option<String>,

    /// Direct text input to analyze
    #[arg(short, long, value_name = "TEXT")]
    text: Option<String>,

    /// Run demonstration with various text examples
    #[arg(short, long)]
    demo: bool,

    /// Show detailed analysis
    #[arg(short, long)]
    verbose: bool,
}

fn main() {
    let cli = Cli::parse();

    if cli.demo {
        run_demo(cli.verbose);
        return;
    }

    let input = if let Some(text) = cli.text {
        text
    } else if let Some(file_path) = cli.file {
        if file_path == "-" {
            let mut buffer = String::new();
            io::stdin().read_to_string(&mut buffer).unwrap_or_else(|e| {
                eprintln!("{} Failed to read from stdin: {}", "Error:".red().bold(), e);
                std::process::exit(1);
            });
            buffer
        } else {
            fs::read_to_string(&file_path).unwrap_or_else(|e| {
                eprintln!(
                    "{} Failed to read file '{}': {}",
                    "Error:".red().bold(),
                    file_path,
                    e
                );
                std::process::exit(1);
            })
        }
    } else {
        eprintln!(
            "{} Please provide input via --text, --file, or use --demo",
            "Error:".red().bold()
        );
        std::process::exit(1);
    };

    analyze_text(&input, cli.verbose);
}

fn analyze_text(text: &str, verbose: bool) {
    let width = widest_line(text);
    let line_count = text.lines().count();

    println!("{}", "📊 Text Analysis Results".cyan().bold());
    println!("{}", "═".repeat(50).cyan());

    println!(
        "{} {}",
        "Widest line width:".green().bold(),
        width.to_string().yellow().bold()
    );
    println!(
        "{} {}",
        "Total lines:".green().bold(),
        line_count.to_string().yellow().bold()
    );

    if verbose {
        println!("\n{}", "📋 Detailed Line Analysis".cyan().bold());
        println!("{}", "─".repeat(50).cyan());

        for (i, line) in text.lines().enumerate() {
            let line_width = widest_line(line);
            let indicator = if line_width == width { "👑" } else { "  " };

            println!(
                "{} {:3}: {} {}",
                indicator,
                (i + 1).to_string().blue(),
                format!("({:3})", line_width).yellow(),
                if line.trim().is_empty() {
                    "<empty line>".italic().dimmed()
                } else {
                    line.normal()
                }
            );
        }

        if width > 0 {
            println!("\n{}", "📏 Width Visualization".cyan().bold());
            println!("{}", "─".repeat(50).cyan());
            println!("{}", "█".repeat(width.min(80)).green());
            println!("{} characters wide", width.to_string().yellow().bold());
        }
    }
}

fn run_demo(verbose: bool) {
    println!(
        "{}",
        "🎨 widest-line Library Demonstration".magenta().bold()
    );
    println!("{}", "═".repeat(60).magenta());

    let examples = vec![
        ("Basic Text", "Hello\nWorld!\nThis is a longer line"),
        ("Unicode (CJK)", "Hello\n世界\nBonjour"),
        (
            "ANSI Colors",
            "Normal\n\x1b[31mRed text\x1b[0m\n\x1b[32mGreen text here\x1b[0m",
        ),
        ("Mixed Content", "Tab\there\nEmoji 🦀\n世界 World"),
        ("Edge Cases", "\n  \nEmpty lines\n\t\n"),
    ];

    for (title, text) in examples {
        println!("\n{} {}", "🔍".yellow(), title.cyan().bold());
        println!("{}", "─".repeat(30).cyan());

        if verbose {
            println!("{}", "Input:".green());
            for (i, line) in text.lines().enumerate() {
                println!(
                    "  {}: {}",
                    (i + 1).to_string().blue(),
                    if line.trim().is_empty() {
                        "<empty>".italic().dimmed()
                    } else {
                        line.normal()
                    }
                );
            }
            println!();
        }

        analyze_text(text, false);
    }

    println!(
        "\n{}",
        "✨ Demo completed! Try with your own text using --text or --file"
            .green()
            .bold()
    );
}
