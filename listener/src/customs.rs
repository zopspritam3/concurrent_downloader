use axum::http::StatusCode;
use axum::response::IntoResponse;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Deserialize)]
pub struct DownloadURL {
    pub url: String,
}

#[derive(Deserialize, Serialize, Clone)]
pub struct DownloadItem {
    pub url: String,
    pub status: bool,
}

pub enum ErrorHandler {
    SerializationError,
    InvalidEntryError,
}

pub enum SuccessMessage {
    AddedNewDate,
    AddedNewURL,
}

pub type DownloadMap = HashMap<String, Vec<DownloadItem>>;

impl IntoResponse for ErrorHandler {
    fn into_response(self) -> axum::response::Response {
        let body = match self {
            ErrorHandler::InvalidEntryError => "Invalid json entry",
            ErrorHandler::SerializationError => "Error converting to json",
        };

        (StatusCode::BAD_REQUEST, body).into_response()
    }
}

impl IntoResponse for SuccessMessage {
    fn into_response(self) -> axum::response::Response {
        let body = match self {
            SuccessMessage::AddedNewDate => "Added new date",
            SuccessMessage::AddedNewURL => "Added new URL",
        };

        (StatusCode::ACCEPTED, body).into_response()
    }
}
