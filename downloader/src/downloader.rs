use crate::{errors::ErrorHandler, structs::DownloadItem};
use futures::StreamExt;
use reqwest;
use std::path::PathBuf;
use tokio::fs::{self, File};
use tokio::io::AsyncWriteExt;

pub async fn downloader(
    date: String,
    item: DownloadItem,
    home_path: String,
) -> Result<(String, DownloadItem), ErrorHandler> {
    let response = reqwest::get(&item.url)
        .await
        .map_err(|_| ErrorHandler::DownloadStartError)?;
    let mut stream = response.bytes_stream();

    let temp_arr: Vec<String> = item.url.split("/").map(|y| y.to_string()).collect();
    let name = temp_arr[temp_arr.len() - 1].clone();

    let mut path_to_create = PathBuf::from(&home_path);
    path_to_create.push("downloads");
    path_to_create.push(date.clone());

    fs::create_dir_all(&path_to_create)
        .await
        .map_err(|_| ErrorHandler::ErrorCreatingDirectory)?;

    path_to_create.push(name);

    let mut file = File::create(path_to_create)
        .await
        .map_err(|_| ErrorHandler::FileCreationError)?;

    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|_| ErrorHandler::ErrorReadingChunk)?;

        file.write_all(&chunk)
            .await
            .map_err(|_| ErrorHandler::FileWriteError)?
    }

    file.flush()
        .await
        .map_err(|_| ErrorHandler::FileFlushError)?;

    Ok((date, item))
}
