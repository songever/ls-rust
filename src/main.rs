use std::path::PathBuf;

use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = "A simple command-line tool to display the contents of a file")]
struct Cli {
    path: Option<PathBuf>,
}

fn main() {
    let cli = Cli::parse();

    match cli.path {
        Some(path) => {
            match std::fs::read_to_string(&path) {
                Ok(contents) => println!("{}", contents),
                Err(e) => eprintln!("Error reading file {}: {}", path.display(), e),
            }
        }
        None => {
            eprintln!("No file path provided. Please provide a file path as an argument.");
        }
    }
}
