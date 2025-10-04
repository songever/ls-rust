use clap::Parser;
use owo_colors::OwoColorize;
use strum_macros::Display;
use std::{
    fs,
    path::{Path, PathBuf},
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
}

#[derive(Debug, Display, Default)]
enum EntryType {
    #[default]
    File,
    Directory,
}

#[derive(Debug, Default)]
struct FileEntry {
    name: String,
    e_type: EntryType,
    len_bytes: u64,
    modified: String,
}

fn main() {
    let cli = Cli::parse();

    let path = cli.path.unwrap_or(PathBuf::from("."));

    if let Ok(exists) = fs::exists(&path) {
        if exists {
            get_files(&path)
                .iter()
                .for_each(|file| println!("{}", file.name));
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
            return Self::from_metadata(entry, &meta)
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
            modified: "".to_string(), // Placeholder for modified time
        }
    }
}
