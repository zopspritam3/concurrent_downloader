use crate::customs::{self};
use axum::Json;
use chrono::Utc;
use std::fs;

pub async fn get_url(
    Json(payload): Json<customs::DownloadURL>,
) -> Result<customs::SuccessMessage, customs::ErrorHandler> {
    let now = Utc::now();
    let date_string = now.date_naive().to_string();
    let url = payload.url;

    let content = fs::read_to_string("./download_list.json").expect("Could not read list file");

    let mut download_map: customs::DownloadMap =
        serde_json::from_str(&content).expect("Could not read json content");

    if !download_map.contains_key(&date_string) {
        let new_arr = vec![customs::DownloadItem { url, status: false }];
        download_map.insert(date_string, new_arr);

        let new_content = serde_json::to_string_pretty(&download_map);

        if let Ok(val) = new_content {
            fs::write("./download_list.json", val).expect("Serialization Error");

            Ok(customs::SuccessMessage::AddedNewDate)
        } else {
            return Err(customs::ErrorHandler::SerializationError);
        }
    } else {
        let subject_entry = download_map.get(&date_string);

        match subject_entry {
            Some(entry) => {
                let mut urls = entry.clone();
                urls.push(customs::DownloadItem { url, status: false });
                download_map.insert(date_string, urls);
                let serialized =
                    serde_json::to_string_pretty(&download_map).expect("Serialization Error");
                fs::write("./download_list.json", serialized).expect("Writing e Error");

                Ok(customs::SuccessMessage::AddedNewURL)
            }
            None => return Err(customs::ErrorHandler::InvalidEntryError),
        }
    }
}
