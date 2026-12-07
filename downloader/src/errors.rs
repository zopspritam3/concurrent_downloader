#[derive(Debug)]
pub enum ErrorHandler {
    ErrorReadingJSON,
    ErrorParsingJSON,
    EmptyFileError,
    DownloadStartError,
    NoEnvironmentValues,
    ErrorCreatingDirectory,
    FileCreationError,
    ErrorReadingChunk,
    FileWriteError,
    FileFlushError,
    SerializationError,
}
