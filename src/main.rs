use ignore::{Walk, WalkBuilder};
use rayon::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread;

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
        if &args[1] == "ls" {
            ls();
        }
    }

    Ok(())
}

fn ls() {
    for entry in WalkBuilder::new(".").max_depth(Some(1)).build() {
        let entry = entry.unwrap();
        let path = entry.path();

        let name = entry.file_name().to_string_lossy();

        if entry.file_type().map_or(false, |ft| ft.is_dir()) {
            println!("{}/", name);
        } else {
            println!("{}", name);
        }
    }
}

fn find_query(query: &str) -> Result<(), Box<dyn std::error::Error>> {
    let dir = ".";
    let files: Vec<PathBuf> = Walk::new(dir)
        .filter_map(Result::ok)
        .filter(|e| e.file_type().map_or(false, |ft| ft.is_file()))
        .par_bridge()
        .map(|e| e.path().to_path_buf())
        .collect();

    println!("🔍 Searching {} files for '{}'...", files.len(), query);

    let (tx, rx): (std::sync::mpsc::Sender<i32>, std::sync::mpsc::Receiver<i32>) = mpsc::channel();
    let tx_clone = tx.clone();
    let total = files.len();

    let progress = thread::spawn(move || {
        let mut count = 0;
        for _ in rx {
            count += 1;
            if count % 10 == 0 || count == total {
                print!("\rProcessed {}/{} files", count, total);
                std::io::Write::flush(&mut std::io::stdout()).unwrap();
            }
        }
        println!("\rProcessed all files, printing results:");
    });
    let searched = Arc::new(AtomicUsize::new(0));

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

            searched.fetch_add(1, Ordering::SeqCst);

            tx_clone.send(1).unwrap();
            if found.len() > 0 {
                Some((path.clone(), found))
            } else {
                None
            }
        })
        .collect();
    drop(tx);
    drop(tx_clone);
    progress.join().unwrap();
    for (path, matches) in results {
        println!("{}:", path.display());
        for (line_num, line) in matches {
            println!("{line_num}: {}", line.trim());
        }
    }

    Ok(())
}
