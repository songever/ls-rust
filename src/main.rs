use chrono::{DateTime, Utc};
use clap::Parser;
use owo_colors::OwoColorize;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};
use strum_macros::Display;
use tabled::{
    Table, Tabled,
    settings::{
        Color, Style,
        object::{Columns, Rows},
    },
};

#[derive(Parser, Debug)]
#[command(
    author,
    version,
    about,
    long_about = "A simple command-line tool to display the contents of a file"
)]
struct Cli {
    path: Option<PathBuf>,
    #[arg(short, long, default_value_t = false, help = "Output in JSON format")]
    json: bool,
}

#[derive(Debug, Display, Default, Serialize, Deserialize)]
enum EntryType {
    #[default]
    File,
    Directory,
}

#[derive(Debug, Default, Tabled, Serialize, Deserialize)]
struct FileEntry {
    #[tabled(rename = "Name")]
    name: String,
    #[tabled(rename = "Type")]
    e_type: EntryType,
    #[tabled(rename = "Size (bytes)")]
    len_bytes: u64,
    modified: String,
}

fn main() {
    let cli = Cli::parse();

    let path = cli.path.unwrap_or(PathBuf::from("."));

    if let Ok(exists) = fs::exists(&path) {
        if exists {
            let get_files = get_files(&path);
            if cli.json {
                let json_output = serde_json::to_string_pretty(&get_files).unwrap();
                println!("{}", json_output);
            } else {
                print_table(&path);
            }
        } else {
            println!(
                "{}: {:?}",
                "The file or directory does not exist at".red(),
                path
            );
        }
    } else {
        println!("{}: {:?}", "Path does not exist".red(), path);
    }
}

fn print_table(path: &Path) {
    let get_files = get_files(path);
    let mut table = Table::new(get_files);
    table.with(Style::rounded());
    table.modify(Columns::first(), Color::FG_BRIGHT_CYAN);
    table.modify(Columns::one(1), Color::FG_BRIGHT_YELLOW);
    table.modify(Columns::one(2), Color::FG_BRIGHT_MAGENTA);
    table.modify(Columns::one(3), Color::FG_BRIGHT_WHITE);
    table.modify(Rows::first(), Color::FG_BRIGHT_GREEN);
    println!("{}", table);
}

fn get_files(path: &Path) -> Vec<FileEntry> {
    fs::read_dir(path)
        .unwrap()
        .filter_map(|entry| entry.ok())
        .map(|entry| FileEntry::from(&entry))
        .filter(|file| file.len_bytes != 0)
        .collect()
}

impl From<&fs::DirEntry> for FileEntry {
    fn from(entry: &fs::DirEntry) -> Self {
        if let Ok(meta) = entry.metadata() {
            Self::from_metadata(entry, &meta)
        } else {
            FileEntry::default()
        }
    }
}
impl FileEntry {
    fn from_metadata(entry: &fs::DirEntry, metadata: &fs::Metadata) -> Self {
        FileEntry {
            name: entry
                .file_name()
                .into_string()
                .unwrap_or("unknown name".into()),
            e_type: if metadata.is_dir() {
                EntryType::Directory
            } else {
                EntryType::File
            },
            len_bytes: metadata.len(),
            modified: if let Ok(time) = metadata.modified() {
                let date: DateTime<Utc> = time.into();
                format!("{}", date.format("%Y-%m-%d %H:%M:%S"))
            } else {
                String::default()
            }, // Placeholder for modified time
        }
    }
}
