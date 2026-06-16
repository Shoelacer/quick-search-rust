use std::os::windows::fs::MetadataExt;

use tokio::fs;

#[tokio::main]
async fn main() {
    let mut dir = fs::read_dir("./").await.unwrap();
    while let Ok(Some(entry)) = dir.next_entry().await {
        print!("File Name: {:?}\t", entry.file_name());
        //print!("File Type: {:?}", entry.file_type().await.unwrap());
        println!("Size: {}\n", entry.metadata().await.unwrap().file_size());
    }
}
