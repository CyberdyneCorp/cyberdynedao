//! Use cases. Depends only on the domain and its ports.
//!
//! Operations that only forward to a repository have no use case; routes call the port.

pub mod academy_seed;
pub mod academy_translation;
pub mod access;
pub mod achievements;
pub mod activity;
pub mod agent_chat;
pub mod ai_chat;
pub mod blog;
pub mod code;
mod completion;
pub mod concepts;
pub mod course_finder;
pub mod courses;
pub mod dao_treasury;
pub mod leads;
pub mod learning;
pub mod lesson_notes;
pub mod marketplace;
pub mod notebook;
pub mod quizzes;
pub mod quota;
pub mod recommendations;
pub mod sources;
pub mod uploads;
pub mod websearch;
pub mod youtube;
