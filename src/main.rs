use std::{fs, path::{Path, PathBuf}};
use owo_colors::OwoColorize;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = "A simple command-line tool to display the contents of a file")]
struct Cli {
    path: Option<PathBuf>,
}


fn main() {
    let cli = Cli::parse();

    let path = cli.path.unwrap_or(PathBuf::from("."));
    
    if let Ok(exists) = fs::exists(&path) {
        if exists {
            get_files(&path).iter().for_each(|file| println!("{}", file));
        } else {
            println!("{}: {:?}","The file or directory does not exist at".red(), path);
        }
    } else {
        println!("{}: {:?}", "Path does not exist".red(), path);
    }
}

fn get_files(path: &Path) -> Vec<String> {
    fs::read_dir(path)
       .unwrap()
       .filter_map(|entry| entry.ok())
       .map(|entry| entry.file_name().into_string().unwrap_or("unknown name".into()))
       .collect()
}