//! Reconciling the version-controlled Academy content with what the database holds.
//!
//! Editors, translations and learners' progress hang on row ids, so existing rows are kept and
//! changed in place. A course is known by its slug and a lesson by its title, ignoring case.

use std::collections::HashMap;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::courses::{
    Category, Course, CourseDraft, CourseError, CourseLevel, Lesson, LessonChanges, LessonDraft,
    LessonType,
};
use crate::storage::StorageError;

pub struct AcademyContent {
    /// In seed order.
    pub courses: Vec<SeedCourse>,
    /// Parents come before their children.
    pub categories: Vec<SeedCategory>,
    pub category_rules: Vec<CategoryRule>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SeedCourse {
    pub slug: String,
    pub title: String,
    pub description: String,
    pub level: CourseLevel,
    /// Titles are distinct, ignoring case.
    pub lessons: Vec<SeedLesson>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SeedLesson {
    pub title: String,
    pub lesson_type: LessonType,
    pub text_body: Option<String>,
    pub content_url: Option<String>,
    pub duration: Option<String>,
    /// Absent for lessons other than quizzes, and for quizzes left to be authored by hand.
    pub quiz: Option<SeedQuiz>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SeedQuiz {
    pub passing_score: i32,
    pub questions: Vec<SeedQuestion>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SeedQuestion {
    pub prompt: String,
    pub explanation: String,
    pub options: Vec<SeedOption>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SeedOption {
    pub text: String,
    pub is_correct: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SeedCategory {
    pub slug: String,
    pub name: String,
    pub icon: String,
    pub sort_order: i32,
    pub parent: Option<String>,
}

/// Gives a category to courses by their slug. The first rule that matches wins.
#[derive(Debug, Clone, PartialEq)]
pub struct CategoryRule {
    pub category: String,
    pub slugs: Vec<String>,
    pub prefixes: Vec<String>,
}

pub fn category_for<'a>(rules: &'a [CategoryRule], slug: &str) -> Option<&'a str> {
    let matches = |rule: &&CategoryRule| {
        rule.slugs.iter().any(|exact| exact == slug)
            || rule.prefixes.iter().any(|prefix| slug.starts_with(prefix))
    };
    rules
        .iter()
        .find(matches)
        .map(|rule| rule.category.as_str())
}

impl SeedQuiz {
    /// The rules every quiz keeps, whoever authored it.
    pub fn validate(&self) -> Result<(), String> {
        let count = self.questions.len();
        if !(1..=15).contains(&count) {
            return Err(format!("quiz must have 1-15 questions, got {count}"));
        }
        if !(1..=100).contains(&self.passing_score) {
            return Err(format!(
                "passing_score must be 1-100, got {}",
                self.passing_score
            ));
        }
        self.questions.iter().try_for_each(SeedQuestion::validate)
    }
}

impl SeedQuestion {
    fn validate(&self) -> Result<(), String> {
        let correct = self.options.iter().filter(|o| o.is_correct).count();
        let problem = if self.prompt.trim().is_empty() {
            "prompt cannot be empty".to_owned()
        } else if !(2..=6).contains(&self.options.len()) {
            format!("must have 2-6 options, got {}", self.options.len())
        } else if correct != 1 {
            format!("must have exactly one correct option, got {correct}")
        } else {
            return Ok(());
        };
        Err(format!("question {:?} {problem}", self.prompt))
    }
}

/// The key lessons are matched by.
pub fn title_key(title: &str) -> String {
    caseless::default_case_fold_str(title)
}

/// What a lesson needs written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LessonWrite {
    Nothing,
    /// Only its modification time.
    Touch,
    Update,
    Insert,
}

#[derive(Debug, Clone)]
pub struct ReconciledCourse {
    pub course: Course,
    pub is_new: bool,
    /// One for each of the course's lessons.
    pub writes: Vec<LessonWrite>,
    pub added: usize,
    pub matched: usize,
}

/// Lessons end up in the seed's order, followed by those it does not mention. A lesson whose
/// title matches but whose type differs was authored by hand, and keeps its content.
pub fn reconcile(
    existing: Option<Course>,
    seed: &SeedCourse,
    now: DateTime<Utc>,
) -> Result<ReconciledCourse, CourseError> {
    let is_new = existing.is_none();
    let mut course = match existing {
        Some(course) => course,
        None => new_course(seed, now)?,
    };
    course.description.clone_from(&seed.description);
    course.publish(now);

    let mut remaining: Vec<_> = course.lessons.drain(..).map(Some).collect();
    let by_title: HashMap<_, _> = remaining
        .iter()
        .flatten()
        .enumerate()
        .map(|(index, lesson)| (title_key(&lesson.title), index))
        .collect();
    let (mut added, mut matched) = (0, 0);
    let mut placed = Vec::with_capacity(seed.lessons.len());
    for wanted in &seed.lessons {
        let found = by_title
            .get(&title_key(&wanted.title))
            .and_then(|index| remaining[*index].take());
        placed.push(match found {
            None => {
                added += 1;
                (new_lesson(course.id, wanted, now)?, LessonWrite::Insert)
            }
            Some(lesson) if lesson.lesson_type == wanted.lesson_type => {
                matched += 1;
                refresh(lesson, wanted, now)?
            }
            Some(lesson) => (lesson, LessonWrite::Nothing),
        });
    }
    let unmentioned = remaining.into_iter().flatten();
    placed.extend(unmentioned.map(|lesson| (lesson, LessonWrite::Nothing)));

    let mut writes = Vec::with_capacity(placed.len());
    for (position, (mut lesson, write)) in placed.into_iter().enumerate() {
        let moved = lesson.sort_order != position as i32;
        lesson.sort_order = position as i32;
        writes.push(match write {
            LessonWrite::Nothing | LessonWrite::Touch if moved => LessonWrite::Update,
            write => write,
        });
        course.lessons.push(lesson);
    }
    Ok(ReconciledCourse {
        course,
        is_new,
        writes,
        added,
        matched,
    })
}

fn new_course(seed: &SeedCourse, now: DateTime<Utc>) -> Result<Course, CourseError> {
    let draft = CourseDraft {
        title: seed.title.clone(),
        description: seed.description.clone(),
        level: seed.level,
        slug: Some(seed.slug.clone()),
        mandatory: false,
        sort_order: 0,
    };
    Course::new(draft, now)
}

fn new_lesson(
    course_id: Uuid,
    seed: &SeedLesson,
    now: DateTime<Utc>,
) -> Result<Lesson, CourseError> {
    let draft = LessonDraft {
        title: seed.title.clone(),
        lesson_type: seed.lesson_type,
        content_url: seed.content_url.clone(),
        text_body: seed.text_body.clone(),
        duration: seed.duration.clone(),
        sort_order: 0,
    };
    Lesson::new(course_id, draft, now)
}

fn refresh(
    mut lesson: Lesson,
    seed: &SeedLesson,
    now: DateTime<Utc>,
) -> Result<(Lesson, LessonWrite), CourseError> {
    if lesson.lesson_type == LessonType::Quiz {
        return Ok((lesson, LessonWrite::Nothing));
    }
    let is_url_backed = lesson.lesson_type.is_url_backed();
    let before = lesson.clone();
    let changes = LessonChanges {
        content_url: seed.content_url.clone().filter(|_| is_url_backed),
        text_body: seed.text_body.clone(),
        duration: seed.duration.clone(),
        ..LessonChanges::default()
    };
    lesson.change(changes, now)?;
    let unchanged = lesson
        == Lesson {
            updated_at: lesson.updated_at,
            ..before
        };
    let write = if unchanged {
        LessonWrite::Touch
    } else {
        LessonWrite::Update
    };
    Ok((lesson, write))
}

impl ReconciledCourse {
    /// The seed's quizzes with the lessons that carry them.
    pub fn quizzes<'a>(&self, seed: &'a SeedCourse) -> impl Iterator<Item = (Uuid, &'a SeedQuiz)> {
        let wanted: HashMap<_, _> = seed
            .lessons
            .iter()
            .filter_map(|lesson| Some((title_key(&lesson.title), lesson.quiz.as_ref()?)))
            .collect();
        let quizzes = self.course.lessons.iter();
        let quizzes = quizzes.filter(|lesson| lesson.lesson_type == LessonType::Quiz);
        quizzes.filter_map(move |lesson| Some((lesson.id, *wanted.get(&title_key(&lesson.title))?)))
    }
}

/// Reads and writes whole batches: the catalogue has thousands of lessons.
#[async_trait]
pub trait AcademySeedRepository: Send + Sync {
    /// By slug, drafts included, with lessons in order.
    async fn courses(&self, slugs: &[String]) -> Result<HashMap<String, Course>, StorageError>;
    async fn save_courses(&self, courses: &[ReconciledCourse]) -> Result<(), StorageError>;
    /// Replaces the quiz of each lesson. Questions and options are matched by position and keep
    /// their ids, because translations hang on those.
    async fn save_quizzes(
        &self,
        quizzes: &[(Uuid, &SeedQuiz)],
        now: DateTime<Utc>,
    ) -> Result<(), StorageError>;
    async fn categories(&self) -> Result<Vec<Category>, StorageError>;
    async fn save_category(&self, category: &Category) -> Result<(), StorageError>;
    /// Ids and slugs.
    async fn uncategorised_courses(&self) -> Result<Vec<(Uuid, String)>, StorageError>;
    /// Pairs of course and category.
    async fn categorise(&self, courses: &[(Uuid, Uuid)]) -> Result<(), StorageError>;
}
