use std::{
    os::windows::fs::MetadataExt,
    path::{self, Path},
};

use tokio::fs;

#[tokio::main]
async fn main() {
    search_dir("./", 0).await;
}

async fn search_dir(path: impl AsRef<Path>, level: u32) {
    let path = path.as_ref();
    let mut dir = fs::read_dir(path).await.unwrap();

    while let Ok(Some(entry)) = dir.next_entry().await {
        for _ in 0..level {
            print!("\t");
        }
        print!("Name: {:?}\t", entry.file_name());

        let mdata = entry.metadata().await.unwrap();
        let is_folder = mdata.is_dir();

        match is_folder {
            true => {
                println!("Folder");
                Box::pin(search_dir(path.join(entry.file_name()), level + 1)).await;
            }
            false => {
                println!("File");
            }
        };
        //println!("Data: \n{:?}\n", mdata);
        //println!("Size: {}\n", entry.metadata().await.unwrap().file_size());
    }
}
