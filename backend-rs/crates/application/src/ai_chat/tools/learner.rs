//! Tools over the signed-in learner's own records.

use std::collections::HashMap;

use chrono::Utc;
use cyberdyne_domain::access::AccessError;
use cyberdyne_domain::ai_chat::toolbox::{NotebookFilter, ToolFailure};
use cyberdyne_domain::courses::Completion;
use cyberdyne_domain::deadlines;
use cyberdyne_domain::learning::gates;
use cyberdyne_domain::lesson_notes::LessonNotePage;
use cyberdyne_domain::notebook::{Flashcard, Note};
use cyberdyne_domain::text::iso_timestamp;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{TutorServices, TutorTools};
use crate::access::wallet_access;
use crate::ai_chat::tooling::{Arguments, ToolOutcome, refusal};

impl TutorTools {
    pub(super) async fn learner_tool(
        &self,
        tool: &str,
        arguments: &Arguments,
    ) -> Option<ToolOutcome> {
        if tool == "get_user_tier" {
            return Some(self.get_user_tier().await);
        }
        let learner = Learner {
            services: &self.services,
            user_id: match &self.user {
                Some(profile) => profile.user_id,
                None if LEARNER_TOOLS.contains(&tool) => return Some(refusal("sign_in_required")),
                None => return None,
            },
        };
        Some(match tool {
            "enroll_in_path" => learner.enroll(arguments).await,
            "get_my_learning" => learner.learning().await,
            "set_module_progress" => learner.set_module_progress(arguments).await,
            "get_my_deadlines" => learner.deadlines().await,
            "get_path_gating" => learner.path_gating(arguments).await,
            "get_my_dashboard" => learner.dashboard().await,
            "get_my_course_progress" => learner.course_progress(arguments).await,
            "get_my_courses" => learner.courses().await,
            "get_my_notes" => learner.notes(arguments).await,
            "get_my_notebook" => learner.notebook(arguments).await,
            _ => return None,
        })
    }

    async fn get_user_tier(&self) -> ToolOutcome {
        let wallet = self.user.as_ref().and_then(|u| u.wallet_address.as_deref());
        let Some(wallet) = wallet.filter(|wallet| !wallet.is_empty()) else {
            return refusal("no_wallet_linked");
        };
        let access = match wallet_access(self.services.access.as_ref(), wallet).await {
            Ok(access) => access,
            Err(AccessError::InvalidAddress(_)) => {
                return Ok(json!({"error": "invalid_wallet_address", "wallet": wallet}));
            }
            Err(error) => return Err(ToolFailure(error.to_string())),
        };
        let traits = access.traits;
        Ok(json!({
            "address": access.address,
            "has_access_nft": access.has_access_nft,
            "token_count": access.token_count,
            "traits": {
                "learning": traits.learning,
                "frontend": traits.frontend,
                "backend": traits.backend,
                "blog_creator": traits.blog_creator,
                "admin": traits.admin,
                "marketplace": traits.marketplace,
            },
        }))
    }
}

const LEARNER_TOOLS: [&str; 10] = [
    "enroll_in_path",
    "get_my_learning",
    "set_module_progress",
    "get_my_deadlines",
    "get_path_gating",
    "get_my_dashboard",
    "get_my_course_progress",
    "get_my_courses",
    "get_my_notes",
    "get_my_notebook",
];

struct Learner<'a> {
    services: &'a TutorServices,
    user_id: Uuid,
}

impl Learner<'_> {
    async fn enroll(&self, arguments: &Arguments) -> ToolOutcome {
        let path_slug = arguments.text("path_slug")?;
        if path_slug.trim().is_empty() {
            return refusal("missing_path_slug");
        }
        let records = &self.services.learner;
        let Some(enrollment) = records.enroll(self.user_id, path_slug).await? else {
            return Ok(json!({"error": "not_found", "path_slug": path_slug}));
        };
        Ok(json!({
            "ok": true,
            "path_slug": enrollment.path_slug,
            "status": enrollment.status.to_string(),
        }))
    }

    async fn learning(&self) -> ToolOutcome {
        let records = &self.services.learner;
        let enrollments = records.enrollments(self.user_id).await?;
        let progress = records.module_progress(self.user_id).await?;
        let certificates = records.certificates(self.user_id).await?;
        Ok(json!({
            "enrollments": enrollments.iter()
                .map(|e| json!({"path_slug": e.path_slug, "status": e.status.to_string()}))
                .collect::<Value>(),
            "progress": progress.iter()
                .map(|p| json!({"module_slug": p.module_slug, "percent": p.percent}))
                .collect::<Value>(),
            "certificates": certificates.iter()
                .map(|c| json!({
                    "path_slug": c.path_slug,
                    "verification_hash": c.verification_hash,
                }))
                .collect::<Value>(),
        }))
    }

    async fn set_module_progress(&self, arguments: &Arguments) -> ToolOutcome {
        let module_slug = arguments.text("module_slug")?;
        if module_slug.trim().is_empty() {
            return refusal("missing_module_slug");
        }
        let Some(percent) = arguments.get("percent")?.and_then(Value::as_i64) else {
            return refusal("percent_must_be_int");
        };
        let Some(percent) = i32::try_from(percent)
            .ok()
            .filter(|p| (0..=100).contains(p))
        else {
            return refusal("percent_out_of_range");
        };
        let records = &self.services.learner;
        records
            .report_progress(self.user_id, module_slug, percent)
            .await?;
        Ok(json!({"ok": true, "module_slug": module_slug, "percent": percent}))
    }

    async fn deadlines(&self) -> ToolOutcome {
        let enrollments = self.services.learner.enrollments(self.user_id).await?;
        let now = Utc::now();
        Ok(enrollments
            .iter()
            .map(|enrollment| {
                json!({
                    "path_slug": enrollment.path_slug,
                    "due_at": enrollment.due_at.as_ref().map(iso_timestamp),
                    "status": deadlines::status(enrollment.due_at, now).as_str(),
                    "days_remaining": deadlines::days_remaining(enrollment.due_at, now),
                })
            })
            .collect())
    }

    async fn path_gating(&self, arguments: &Arguments) -> ToolOutcome {
        let path_slug = arguments.text("path_slug")?;
        if path_slug.trim().is_empty() {
            return refusal("missing_path_slug");
        }
        let records = &self.services.learner;
        let Some((path, modules)) = records.path(path_slug).await? else {
            return Ok(json!({"error": "not_found", "path_slug": path_slug}));
        };
        let progress = records.module_progress(self.user_id).await?;
        Ok(gates(&path, &modules, &progress)
            .into_iter()
            .map(|gate| {
                let lock = gate
                    .lock
                    .map(|lock| (lock.blocked_by, lock.reason.to_string()));
                let (blocked_by, reason) = lock.unzip();
                json!({
                    "module_slug": gate.module_slug,
                    "level": gate.level,
                    "unlocked": blocked_by.is_none(),
                    "completed": gate.completed,
                    "blocked_by": blocked_by,
                    "reason": reason,
                })
            })
            .collect())
    }

    async fn dashboard(&self) -> ToolOutcome {
        let counts = self.services.learner.counts(self.user_id).await?;
        Ok(json!({
            "enrolled_paths": counts.enrolled_paths,
            "completed_paths": counts.completed_paths,
            "active_paths": counts.active_paths,
            "completed_modules": counts.completed_modules,
            "in_progress_modules": counts.in_progress_modules,
            "avg_module_percent": counts.average_module_percent(),
            "quizzes_attempted": counts.quizzes_attempted,
            "quizzes_passed": counts.quizzes_passed,
            "quiz_pass_rate": counts.quiz_pass_rate(),
            "avg_quiz_score": counts.average_quiz_score(),
            "total_quiz_attempts": counts.total_quiz_attempts,
            "certificates": counts.certificates,
            "completed_courses": counts.completed_courses,
            "in_progress_courses": counts.in_progress_courses,
        }))
    }

    async fn course_progress(&self, arguments: &Arguments) -> ToolOutcome {
        let slug = arguments.text("slug")?;
        if slug.trim().is_empty() {
            return refusal("missing_slug");
        }
        let records = &self.services.learner;
        let Some(progress) = records.course_progress(self.user_id, slug).await? else {
            return Ok(json!({"error": "not_found", "slug": slug}));
        };
        let lessons: Vec<Value> = progress
            .lessons
            .iter()
            .map(|standing| {
                json!({
                    "title": standing.lesson.title,
                    "percent": standing.percent,
                    "completed": standing.completed,
                })
            })
            .collect();
        Ok(json!({
            "slug": progress.slug,
            "total_lessons": progress.completion.total,
            "completed_lessons": progress.completion.completed,
            "percent": progress.completion.percent(),
            "completed": progress.completion.is_complete(),
            "lessons": lessons,
        }))
    }

    /// Every published course, begun or not.
    async fn courses(&self) -> ToolOutcome {
        let courses = self.services.catalog.courses(None).await?;
        let started = self.services.learner.started_courses(self.user_id).await?;
        let started: HashMap<_, _> = started
            .into_iter()
            .map(|course| (course.slug, course.completion))
            .collect();
        let courses: Vec<Value> = courses
            .iter()
            .map(|summary| {
                let course = &summary.course;
                let nothing_done = Completion {
                    total: summary.lesson_count,
                    completed: 0,
                };
                let completion = started.get(&course.slug).copied().unwrap_or(nothing_done);
                json!({
                    "slug": course.slug,
                    "title": course.title,
                    "level": course.level.as_str(),
                    "percent": completion.percent(),
                    "completed": completion.is_complete(),
                    "completed_lessons": completion.completed,
                    "total_lessons": completion.total,
                })
            })
            .collect();
        Ok(json!({ "courses": courses }))
    }

    async fn notes(&self, arguments: &Arguments) -> ToolOutcome {
        let course_slug = arguments.optional_text("course_slug")?;
        let records = &self.services.learner;
        let page = records.lesson_notes(self.user_id, course_slug).await?;
        Ok(notes_view(&page))
    }

    async fn notebook(&self, arguments: &Arguments) -> ToolOutcome {
        let kind = arguments.get("type")?.and_then(Value::as_str);
        let filter = NotebookFilter {
            // A type the model made up is ignored.
            kind: kind.and_then(|kind| kind.parse().ok()),
            query: arguments.optional_text("query")?.map(str::to_owned),
            due: arguments.is_set("due")?,
        };
        let records = &self.services.learner;
        let page = records.notebook(self.user_id, filter, Utc::now()).await?;
        let notes: Vec<Value> = page.notes.iter().map(notebook_view).collect();
        Ok(json!({"notes": notes, "next_cursor": page.next_cursor}))
    }
}

fn notes_view(page: &LessonNotePage) -> Value {
    let notes: Vec<Value> = page
        .items
        .iter()
        .map(|note| {
            json!({
                "id": note.id,
                "course_slug": note.course_slug,
                "lesson_id": note.lesson_id,
                "body": note.body,
                "quote": note.quote,
                "created_at": iso_timestamp(&note.created_at),
            })
        })
        .collect();
    json!({"notes": notes, "next_cursor": page.next_cursor})
}

fn notebook_view((note, flashcards): &(Note, Vec<Flashcard>)) -> Value {
    let content = &note.content;
    let flashcards: Vec<Value> = flashcards
        .iter()
        .map(|card| json!({"question": card.question, "answer": card.answer}))
        .collect();
    json!({
        "id": note.id,
        "title": content.title,
        "type": content.kind,
        "body": content.body,
        "course_slug": content.course_slug,
        "lesson_id": content.lesson_id,
        "language": content.language,
        "tags": content.tags,
        "next_review_at": note.review.next_review_at.as_ref().map(iso_timestamp),
        "review_interval_days": note.review.interval_days,
        "flashcards": flashcards,
    })
}
