use anyhow::{Context, Result};
use clap::Parser;
use colored::*;
use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(Parser)]
#[command(name = "Rust Search")]
#[command(version = "1.0")]
#[command(about = "A lightning fast grep clone", long_about = None)]
struct Cli {
    /// The text to search for
    pattern: String,
    
    /// The path to the file to read
    path: std::path::PathBuf,
}

fn main() -> Result<()> {
    let args = Cli::parse();

    let file = File::open(&args.path)
        .with_context(|| format!("Could not read file `{}`", args.path.display()))?;

    let reader = BufReader::new(file);

    // AQUI ESTAVA O ERRO: Adicionamos .to_string() antes do .blue()
    println!("🔎 Searching for '{}' in {}...\n", args.pattern.cyan(), args.path.display().to_string().blue());

    let mut found = false;

    for (index, line) in reader.lines().enumerate() {
        let line = line?;
        
        if line.contains(&args.pattern) {
            found = true;
            let line_num = (index + 1).to_string().green();
            
            // Aqui também precisamos garantir que é string, mas o colored já trata &str bem
            let highlighted_line = line.replace(&args.pattern, &args.pattern.red().to_string());
            
            println!("{}: {}", line_num, highlighted_line);
        }
    }

    if !found {
        println!("\n❌ No matches found.");
    }

    Ok(())
}