use std::{
    os::windows::fs::MetadataExt,
    path::{self, Path},
};

use tokio::fs;

#[tokio::main]
async fn main() {
    search_dir("./").await;
}

async fn search_dir(path: impl AsRef<Path>) {
    let path = path.as_ref();
    let mut dir = fs::read_dir(path).await.unwrap();

    while let Ok(Some(entry)) = dir.next_entry().await {
        print!("File Name: {:?}\t", entry.file_name());

        let mdata = entry.metadata().await.unwrap();
        let is_folder = mdata.is_dir();

        match is_folder {
            true => {
                println!("Folder");
                Box::pin(search_dir(path.join(entry.file_name()))).await;
            }
            false => println!("File"),
        };
        //println!("Data: \n{:?}\n", mdata);
        //println!("Size: {}\n", entry.metadata().await.unwrap().file_size());
    }
}
