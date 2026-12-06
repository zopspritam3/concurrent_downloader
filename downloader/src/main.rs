mod downloader;
mod environment;
mod errors;
mod file_reader;
mod structs;

use crate::{downloader::downloader, environment::get_env_vars, errors::ErrorHandler};
use tokio::task::JoinSet;

#[tokio::main]
async fn main() -> Result<(), ErrorHandler> {
    let vals = get_env_vars().map_err(|_| ErrorHandler::NoEnvironmentValues)?;

    let entries = file_reader::read_json(vals.1.as_str())?;

    let mut set = JoinSet::new();
    let home_path = vals.0;

    for (key, entries) in entries {
        for entry in entries {
            let cloned_key = key.clone();
            let path = home_path.clone();
            set.spawn(async move { downloader(cloned_key, entry, path).await });
        }
    }

    while let Some(result) = set.join_next().await {
        match result {
            Ok(Ok(val)) => {
                println!("URL downloaded: {}", val)
            }
            Ok(Err(e)) => {
                println!("URL errored: {:?}", e)
            }
            Err(e) => {
                println!("Task itself errored: {}", e)
            }
        }
    }
    Ok(())
}
