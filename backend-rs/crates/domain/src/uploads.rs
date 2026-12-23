//! Media uploads: what may be stored, how large, and under which name.
//!
//! A stored file is always named by a fresh id and the extension of its declared type, so the
//! name the client sent can never choose a path. It is kept, sanitised, only to be shown.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::storage::StorageError;
use crate::text_enum;

const MB: usize = 1024 * 1024;
const MAX_NAME: usize = 200;

/// The largest cap of any category: the bound while the category is still unknown.
pub const MAX_UPLOAD_BYTES: usize = 200 * MB;

text_enum!(UploadCategory {
    Image = "image",
    Document = "document",
    Presentation = "presentation",
    Video = "video",
});

impl UploadCategory {
    pub fn max_bytes(self) -> usize {
        match self {
            Self::Image => 10 * MB,
            Self::Document => 25 * MB,
            Self::Presentation => 50 * MB,
            Self::Video => MAX_UPLOAD_BYTES,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum UploadError {
    #[error("unsupported media type: {0}")]
    UnsupportedMediaType(String),
    #[error("{} upload is {size} bytes; cap is {}", .category.as_str(), .category.max_bytes())]
    TooLarge {
        category: UploadCategory,
        size: usize,
    },
    #[error("unsafe filename: {0}")]
    UnsafeFilename(String),
    #[error("upload not found")]
    NotFound,
    #[error(transparent)]
    Storage(#[from] StorageError),
}

/// What a declared content type is allowed to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MediaType {
    pub essence: &'static str,
    pub category: UploadCategory,
    pub extension: &'static str,
}

const ALLOWED: [MediaType; 13] = {
    use UploadCategory::{Document, Image, Presentation, Video};
    const fn media(
        essence: &'static str,
        category: UploadCategory,
        extension: &'static str,
    ) -> MediaType {
        MediaType {
            essence,
            category,
            extension,
        }
    }
    [
        media("image/png", Image, ".png"),
        media("image/jpeg", Image, ".jpg"),
        media("image/webp", Image, ".webp"),
        media("image/gif", Image, ".gif"),
        media("application/pdf", Document, ".pdf"),
        media(
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            Document,
            ".docx",
        ),
        media("text/csv", Document, ".csv"),
        media(
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            Document,
            ".xlsx",
        ),
        media("application/vnd.ms-powerpoint", Presentation, ".ppt"),
        media(
            "application/vnd.openxmlformats-officedocument.presentationml.presentation",
            Presentation,
            ".pptx",
        ),
        media("video/mp4", Video, ".mp4"),
        media("video/webm", Video, ".webm"),
        media("video/ogg", Video, ".ogv"),
    ]
};

/// Parameters such as `; charset=…` are ignored.
pub fn classify(content_type: &str) -> Result<MediaType, UploadError> {
    let essence = content_type.split(';').next().unwrap_or_default().trim();
    ALLOWED
        .into_iter()
        .find(|media| media.essence.eq_ignore_ascii_case(essence))
        .ok_or_else(|| UploadError::UnsupportedMediaType(content_type.to_owned()))
}

/// The last path segment, without leading dots, and with unusual characters as underscores.
pub fn display_name(filename: &str) -> Result<String, UploadError> {
    let base = filename.rsplit(['/', '\\']).next().unwrap_or_default();
    let mut name = String::new();
    for letter in base.trim().trim_start_matches('.').chars() {
        if letter.is_ascii_alphanumeric() || matches!(letter, '.' | '_' | '-') {
            name.push(letter);
        } else if !name.ends_with(REPLACED) {
            name.push(REPLACED);
        }
    }
    let name = name.replace(REPLACED, "_");
    let name = name.trim_matches(['.', '_']);
    if name.is_empty() {
        return Err(UploadError::UnsafeFilename(filename.to_owned()));
    }
    Ok(name.chars().take(MAX_NAME).collect())
}

/// Marks a run of replaced characters, so that it is told from underscores of the name itself.
const REPLACED: char = '\0';

#[derive(Debug, Clone)]
pub struct IncomingFile {
    pub filename: String,
    pub content_type: String,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StoredFile {
    pub id: Uuid,
    pub original_filename: String,
    pub stored_filename: String,
    pub category: UploadCategory,
    pub content_type: String,
    pub size_bytes: i32,
    /// `<category>/<stored filename>`, within the storage.
    pub relative_path: String,
    pub url: String,
    pub uploaded_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

impl StoredFile {
    /// Names an acceptable file. Nothing is written yet.
    pub fn new(
        file: &IncomingFile,
        url_prefix: &str,
        uploaded_by: Uuid,
        now: DateTime<Utc>,
    ) -> Result<Self, UploadError> {
        let media = classify(&file.content_type)?;
        let (category, size) = (media.category, file.data.len());
        if size > category.max_bytes() {
            return Err(UploadError::TooLarge { category, size });
        }
        let stored_filename = format!("{}{}", Uuid::new_v4().simple(), media.extension);
        let relative_path = format!("{}/{stored_filename}", category.as_str());
        Ok(Self {
            id: Uuid::new_v4(),
            original_filename: display_name(&file.filename)?,
            category,
            content_type: media.essence.to_owned(),
            size_bytes: size as i32,
            url: format!("{}/{relative_path}", url_prefix.trim_end_matches('/')),
            stored_filename,
            relative_path,
            uploaded_by: Some(uploaded_by),
            created_at: now,
        })
    }
}

/// Where the bytes live, addressed by relative path. Paths outside the storage are refused.
#[async_trait]
pub trait FileStorage: Send + Sync {
    async fn save(&self, relative_path: &str, data: Vec<u8>) -> Result<(), StorageError>;
    async fn read(&self, relative_path: &str) -> Result<Vec<u8>, UploadError>;
}

#[async_trait]
pub trait UploadRepository: Send + Sync {
    async fn save(&self, file: &StoredFile) -> Result<(), StorageError>;
    async fn get(&self, id: Uuid) -> Result<StoredFile, UploadError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_types_map_to_a_category_and_extension() {
        for (sent, category, extension) in [
            ("image/png", UploadCategory::Image, ".png"),
            ("image/jpeg", UploadCategory::Image, ".jpg"),
            ("IMAGE/PNG; charset=binary", UploadCategory::Image, ".png"),
            ("application/pdf", UploadCategory::Document, ".pdf"),
            (
                "application/vnd.openxmlformats-officedocument.presentationml.presentation",
                UploadCategory::Presentation,
                ".pptx",
            ),
            ("video/mp4", UploadCategory::Video, ".mp4"),
            ("video/webm", UploadCategory::Video, ".webm"),
        ] {
            let media = classify(sent).unwrap();
            assert_eq!((media.category, media.extension), (category, extension));
        }
        for refused in ["application/x-msdownload", "text/html", ""] {
            let error = classify(refused).unwrap_err();
            assert_eq!(
                error.to_string(),
                format!("unsupported media type: {refused}")
            );
        }
    }

    fn png(filename: &str, size: usize) -> Result<StoredFile, UploadError> {
        let file = IncomingFile {
            filename: filename.to_owned(),
            content_type: "image/png".to_owned(),
            data: vec![0; size],
        };
        StoredFile::new(&file, "/media/", Uuid::nil(), Utc::now())
    }

    #[test]
    fn each_category_has_its_cap() {
        assert!(png("a.png", 10 * MB).is_ok());
        assert_eq!(
            png("a.png", 10 * MB + 1).unwrap_err().to_string(),
            "image upload is 10485761 bytes; cap is 10485760"
        );
        let largest = UploadCategory::ALL.iter().map(|c| c.max_bytes()).max();
        assert_eq!(largest, Some(MAX_UPLOAD_BYTES));
    }

    #[test]
    fn stored_names_ignore_the_clients() {
        let stored = png("../../x.exe", 1).unwrap();
        let (stem, extension) = stored.stored_filename.split_once('.').unwrap();
        assert_eq!((stem.len(), extension), (32, "png"));
        assert_eq!(
            stored.url,
            format!("/media/image/{}", stored.stored_filename)
        );
    }

    #[test]
    fn display_names_are_sanitised() {
        for (sent, expected) in [
            ("photo.png", "photo.png"),
            ("../../etc/passwd", "passwd"),
            ("/abs/path/report.pdf", "report.pdf"),
            ("..\\..\\windows\\system32\\evil.dll", "evil.dll"),
            ("my file (1).png", "my_file_1_.png"),
            ("a_ _b.png", "a___b.png"),
            ("...hidden", "hidden"),
        ] {
            assert_eq!(display_name(sent).unwrap(), expected);
        }
        assert_eq!(display_name(&"x".repeat(300)).unwrap().len(), 200);
        for unusable in ["///", "   ", "", "...", "é"] {
            assert!(display_name(unusable).is_err(), "{unusable:?}");
        }
    }
}
