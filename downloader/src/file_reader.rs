use std::fs;

#[derive(Deserialize, Serialize, Clone)]
pub struct DownloadItem {
    pub url: String,
    pub status: bool,
}

pub fn read_json(path: &str) {
    let content = fs::read_to_string(path).expect("Could not read list file");
}
