//! Storing files sent by editors and learners.

use chrono::Utc;
use cyberdyne_domain::uploads::{
    FileStorage, IncomingFile, StoredFile, UploadError, UploadRepository,
};
use uuid::Uuid;

/// Stores all files or, when any is refused, none.
pub async fn save(
    uploads: &dyn UploadRepository,
    storage: &dyn FileStorage,
    url_prefix: &str,
    uploaded_by: Uuid,
    files: Vec<IncomingFile>,
) -> Result<Vec<StoredFile>, UploadError> {
    let name = |file| StoredFile::new(file, url_prefix, uploaded_by, Utc::now());
    let named = files.iter().map(name).collect::<Result<Vec<_>, _>>()?;
    for (stored, file) in named.iter().zip(files) {
        storage.save(&stored.relative_path, file.data).await?;
        uploads.save(stored).await?;
    }
    Ok(named)
}
