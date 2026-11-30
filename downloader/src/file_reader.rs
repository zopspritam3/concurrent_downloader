use crate::errors::ErrorHandler;
use crate::structs::{DownloadItem, DownloadMap};
use std::{collections::HashMap, fs};

pub fn read_json(path: &str) -> Result<DownloadMap, ErrorHandler> {
    let content = fs::read_to_string(path).map_err(|_| ErrorHandler::ErrorReadingJSON)?;

    if content.is_empty() {
        return Err(ErrorHandler::EmptyFileError);
    }

    let mut to_download_map: DownloadMap = HashMap::new();

    let download_map: DownloadMap =
        serde_json::from_str(&content).map_err(|_| ErrorHandler::ErrorParsingJSON)?;

    // Populating the list of files to download
    for (key, entry) in download_map {
        let entries: Vec<DownloadItem> = entry
            .iter()
            .filter(|e| !e.status)
            .map(|e| e.clone())
            .collect();

        to_download_map.insert(key, entries);
    }

    Ok(to_download_map)
}
