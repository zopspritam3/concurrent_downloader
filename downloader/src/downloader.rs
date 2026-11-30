use std::fs::File;
use std::env;

use crate::{errors::ErrorHandler, structs::DownloadItem};
use reqwest;

pub async fn downloader(item: DownloadItem, file_name: Option<String>) -> Result<(), ErrorHandler> {
    let response = reqwest::get(&item.url)
        .await
        .map_err(|_| ErrorHandler::DownloadStartError)?;
    let stream = response.bytes_stream();

    let file_name = if file_name.is_some() {
        file_name.unwrap()
    } else {
        let temp_arr: Vec<String> = item.url.split("/").map(|y| y.to_string()).collect();
        let name = temp_arr[temp_arr.len() - 1].clone();
        name
    };


    let file = File::create()

    while let Some(stream) = stream.next() {}

    Ok(())
}
