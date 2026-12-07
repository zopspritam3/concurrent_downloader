mod downloader;
mod environment;
mod errors;
mod file_reader;
mod structs;

use std::{fs, path::Path};

use crate::{downloader::downloader, environment::get_env_vars, errors::ErrorHandler};
use tokio::task::JoinSet;

#[tokio::main]
async fn main() -> Result<(), ErrorHandler> {
    let vals = get_env_vars().map_err(|_| ErrorHandler::NoEnvironmentValues)?;

    let mut entries = file_reader::read_json(vals.1.as_str())?;

    let mut set = JoinSet::new();
    let home_path = vals.0;

    for (key, entries) in entries.clone() {
        for entry in entries {
            if entry.status {
                continue;
            }

            let cloned_key = key.clone();
            let path = home_path.clone();
            set.spawn(async move { downloader(cloned_key, entry, path).await });
        }
    }

    while let Some(result) = set.join_next().await {
        match result {
            Ok(Ok(val)) => {
                let relevant_entries = entries.get_mut(&val.0.to_string());

                if let Some(entries) = relevant_entries {
                    entries.iter_mut().for_each(|f| {
                        if f.url == val.1.url {
                            f.status = true;
                        }
                    })
                }

                println!("URL downloaded: {}", val.1.url)
            }
            Ok(Err(e)) => {
                println!("URL errored: {:?}", e)
            }
            Err(e) => {
                println!("Task itself errored: {}", e)
            }
        }
    }

    let json =
        serde_json::to_string_pretty(&entries).map_err(|_| ErrorHandler::SerializationError)?;

    let path = Path::new(&vals.1);
    fs::write(path, json).map_err(|_| ErrorHandler::FileWriteError)?;

    Ok(())
}
