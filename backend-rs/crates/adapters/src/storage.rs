//! Uploaded files on the local disk.

use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

use async_trait::async_trait;
use cyberdyne_domain::storage::StorageError;
use cyberdyne_domain::uploads::{FileStorage, UploadError};

pub struct LocalFileStorage {
    root: PathBuf,
}

impl LocalFileStorage {
    /// The root is created on the first save.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Stored names are generated, so any other kind of path is a fault or an attack.
    fn resolve(&self, relative_path: &str) -> Result<PathBuf, StorageError> {
        let path = Path::new(relative_path);
        let is_plain = path
            .components()
            .all(|part| matches!(part, Component::Normal(_)));
        if relative_path.is_empty() || !is_plain {
            let problem = format!("resolved path escapes storage root: {relative_path}");
            return Err(StorageError::new(problem));
        }
        Ok(self.root.join(path))
    }
}

#[async_trait]
impl FileStorage for LocalFileStorage {
    async fn save(&self, relative_path: &str, data: Vec<u8>) -> Result<(), StorageError> {
        let target = self.resolve(relative_path)?;
        if let Some(folder) = target.parent() {
            let created = tokio::fs::create_dir_all(folder).await;
            created.map_err(StorageError::new)?;
        }
        tokio::fs::write(target, data)
            .await
            .map_err(StorageError::new)
    }

    async fn read(&self, relative_path: &str) -> Result<Vec<u8>, UploadError> {
        let target = self.resolve(relative_path)?;
        tokio::fs::read(target)
            .await
            .map_err(|error| match error.kind() {
                ErrorKind::NotFound => UploadError::NotFound,
                _ => StorageError::new(error).into(),
            })
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    #[tokio::test]
    async fn files_round_trip_and_cannot_leave_the_root() {
        let folder = std::env::temp_dir().join(format!("storage-{}", Uuid::new_v4()));
        let storage = LocalFileStorage::new(folder.join("root"));
        storage.save("image/a.png", b"abc".to_vec()).await.unwrap();
        assert_eq!(storage.read("image/a.png").await.unwrap(), b"abc");
        let missing = storage.read("image/b.png").await.unwrap_err();
        assert!(matches!(missing, UploadError::NotFound));
        for escape in ["../out.png", "image/../../out.png", "/etc/passwd", ""] {
            assert!(storage.save(escape, Vec::new()).await.is_err(), "{escape}");
            assert!(storage.read(escape).await.is_err(), "{escape}");
        }
        assert!(!folder.join("out.png").exists());
        tokio::fs::remove_dir_all(folder).await.unwrap();
    }
}
