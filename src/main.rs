use ignore::Walk;
use rayon::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        println!("Insufficient amount of arguments");
    } else {
        if &args[1] == "find" {
            if (args.len() == 2) {
                println!("Please include a search query");
            } else {
                find_query(&args[2])?;
            }
        }
        if &args[1] == "ls" {}
    }

    Ok(())
}

fn find_query(query: &str) -> Result<(), Box<dyn std::error::Error>> {
    let dir = "../../";
    let files: Vec<PathBuf> = Walk::new(dir)
        .filter_map(Result::ok)
        .filter(|e| e.file_type().map_or(false, |ft| ft.is_file()))
        .map(|e| e.path().to_path_buf())
        .collect();

    println!("Searching {} files for {query}...", files.len());

    let results: Vec<(PathBuf, Vec<(usize, String)>)> = files
        .par_iter()
        .filter_map(|path| {
            let content = fs::read_to_string(path).ok()?;
            let found: Vec<(usize, String)> = content
                .lines()
                .enumerate()
                .filter(|(_, line)| line.contains(query))
                .map(|(i, line)| (i + 1, line.to_string()))
                .collect();

            if found.len() > 0 {
                Some((path.clone(), found))
            } else {
                None
            }
        })
        .collect();

    for (path, matches) in results {
        println!("{}:", path.display());
        for (line_num, line) in matches {
            println!("{line_num}: {}", line.trim());
        }
    }
    Ok(())
}
