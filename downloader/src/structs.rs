use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Clone)]
pub struct DownloadItem {
    pub url: String,
    pub status: bool,
}

pub type DownloadMap = HashMap<String, Vec<DownloadItem>>;
