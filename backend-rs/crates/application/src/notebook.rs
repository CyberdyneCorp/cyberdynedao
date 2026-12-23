//! Writing notes, reviewing them, and attaching flashcards.

pub mod ai;

use chrono::Utc;
use cyberdyne_domain::notebook::{
    Flashcard, Note, NoteContent, NotebookError, NotebookRepository, Recall,
};
use uuid::Uuid;

pub async fn create(
    repository: &dyn NotebookRepository,
    user_id: Uuid,
    content: NoteContent,
) -> Result<Note, NotebookError> {
    let note = Note::new(user_id, content, Utc::now())?;
    repository.add(&note).await?;
    Ok(note)
}

pub async fn update(
    repository: &dyn NotebookRepository,
    user_id: Uuid,
    id: Uuid,
    content: NoteContent,
) -> Result<Note, NotebookError> {
    let mut note = repository.get(user_id, id).await?;
    note.rewrite(content, Utc::now())?;
    repository.update(&note).await?;
    Ok(note)
}

pub async fn review(
    repository: &dyn NotebookRepository,
    user_id: Uuid,
    id: Uuid,
    recall: Recall,
) -> Result<Note, NotebookError> {
    let mut note = repository.get(user_id, id).await?;
    note.record_review(recall, Utc::now());
    repository.update(&note).await?;
    Ok(note)
}

/// A missing note is reported before a bad card.
pub async fn add_flashcard(
    repository: &dyn NotebookRepository,
    user_id: Uuid,
    note_id: Uuid,
    question: &str,
    answer: &str,
) -> Result<Flashcard, NotebookError> {
    repository.get(user_id, note_id).await?;
    let card = Flashcard::new(note_id, question, answer, Utc::now())?;
    let cards = std::slice::from_ref(&card);
    repository.add_flashcards(user_id, note_id, cards).await?;
    Ok(card)
}

pub async fn list_flashcards(
    repository: &dyn NotebookRepository,
    user_id: Uuid,
    note_id: Uuid,
) -> Result<Vec<Flashcard>, NotebookError> {
    repository.get(user_id, note_id).await?;
    repository.list_flashcards(user_id, note_id).await
}

pub async fn delete_flashcard(
    repository: &dyn NotebookRepository,
    user_id: Uuid,
    note_id: Uuid,
    id: Uuid,
) -> Result<(), NotebookError> {
    repository.get(user_id, note_id).await?;
    repository.delete_flashcard(user_id, note_id, id).await
}
