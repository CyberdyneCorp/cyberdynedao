//! Syncing and editing notes on lessons.

use chrono::Utc;
use cyberdyne_domain::lesson_notes::{
    LessonNote, LessonNoteChanges, LessonNoteDraft, LessonNoteError, LessonNoteRepository, Synced,
};
use uuid::Uuid;

pub async fn sync(
    repository: &dyn LessonNoteRepository,
    user_id: Uuid,
    draft: LessonNoteDraft,
) -> Result<(LessonNote, Synced), LessonNoteError> {
    let note = LessonNote::new(user_id, draft, Utc::now())?;
    let synced = repository.sync(&note).await?;
    Ok((note, synced))
}

pub async fn update(
    repository: &dyn LessonNoteRepository,
    user_id: Uuid,
    id: Uuid,
    changes: LessonNoteChanges,
) -> Result<LessonNote, LessonNoteError> {
    let mut note = repository.get(user_id, id).await?;
    note.change(changes, Utc::now())?;
    repository.update(&note).await?;
    Ok(note)
}
