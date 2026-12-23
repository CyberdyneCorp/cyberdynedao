//! Routes, one module per bounded context.

mod achievements;
mod activity;
mod agent_chat;
mod ai_chat;
mod analytics;
mod assistants;
mod blog;
mod bookmarks;
mod code;
mod concepts;
mod content;
mod course_demand;
mod course_finder;
mod courses;
mod dao;
mod feedback;
mod leads;
mod learning;
mod lesson_notes;
mod marketplace;
mod notebook;
mod quizzes;
mod quota;
mod recommendations;
mod skills;
mod uploads;
mod wallet;
mod websearch;
mod youtube;

use axum::Router;

use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .merge(achievements::routes())
        .merge(activity::routes())
        .merge(analytics::routes())
        .merge(blog::routes())
        .merge(bookmarks::routes())
        .merge(concepts::routes())
        .merge(content::routes())
        .merge(course_demand::routes())
        .merge(feedback::routes())
        .merge(leads::routes())
        .merge(learning::routes())
        .merge(quizzes::routes())
        .merge(recommendations::routes())
        .merge(skills::routes())
        .merge(dao::routes())
        .merge(marketplace::routes())
        .merge(quota::routes())
        .merge(wallet::routes())
        .merge(lesson_notes::routes())
        .merge(notebook::routes())
        .merge(courses::routes())
        .merge(uploads::routes())
        .merge(ai_chat::routes())
        .merge(agent_chat::routes())
        .merge(code::routes())
        .merge(course_finder::routes())
        .merge(websearch::routes())
        .merge(youtube::routes())
}
