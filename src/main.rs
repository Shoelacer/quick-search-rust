use std::{
    os::windows::fs::MetadataExt,
    path::{self, Path},
};

use tokio::fs;

#[tokio::main]
async fn main() {
    search_dir("./", 0, &mut 0).await;
}

async fn search_dir(path: impl AsRef<Path>, level: u32, file_count: &mut u32) {
    let path = path.as_ref();
    let mut dir = fs::read_dir(path).await.unwrap();

    while let Ok(Some(entry)) = dir.next_entry().await {
        for _ in 0..level {
            print!("\t");
        }
        print!("{}\t", entry.file_name().into_string().unwrap());

        let mdata = entry.metadata().await.unwrap();
        let is_folder = mdata.is_dir();

        match is_folder {
            true => {
                println!("Folder");
                Box::pin(search_dir(entry.path(), level + 1, file_count)).await;
            }
            false => {
                *file_count = *file_count + 1;
                println!("File");
            }
        };
    }
    if level == 0 {
        println!("File Count: {}", file_count);
    }
}
