//! How well a learner masters each skill, that is each course category.

use async_trait::async_trait;
use uuid::Uuid;

use crate::storage::StorageError;

const LESSON_WEIGHT: f64 = 0.6;
const QUIZ_WEIGHT: f64 = 0.4;
/// Mastery below this percentage is a weak area.
const WEAK_BELOW: i64 = 40;
const MAX_SUGGESTIONS: usize = 5;

/// A learner's progress through one course.
#[derive(Debug, Clone, PartialEq)]
pub struct CourseStanding {
    pub slug: String,
    pub lessons: i64,
    /// Over all lessons; those not started add nothing.
    pub percent_sum: i64,
}

/// A learner's progress through the published courses of one category.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SkillProgress {
    pub slug: String,
    pub name: String,
    /// The parent category's name, or the skill's own at the top level.
    pub domain: String,
    pub courses: Vec<CourseStanding>,
    /// The best score of each attempted quiz.
    pub best_scores: Vec<i32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Skill {
    pub slug: String,
    pub name: String,
    pub domain: String,
    /// Percent.
    pub mastery: i64,
    pub course_count: usize,
    pub is_weak: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SkillMap {
    /// By domain, then name.
    pub skills: Vec<Skill>,
    /// Slugs, in the same order.
    pub weak_areas: Vec<String>,
    /// Courses to continue with, for the weakest skills first.
    pub suggestions: Vec<String>,
}

fn completion(lessons: i64, percent_sum: i64) -> f64 {
    if lessons <= 0 {
        return 0.0;
    }
    percent_sum as f64 / (100 * lessons) as f64
}

impl SkillProgress {
    /// Lessons and quizzes weigh in; a skill without attempted quizzes is judged by its lessons.
    fn mastery(&self) -> i64 {
        let lessons = self.courses.iter().map(|course| course.lessons).sum();
        let percents = self.courses.iter().map(|course| course.percent_sum).sum();
        let mut mastery = completion(lessons, percents);
        if !self.best_scores.is_empty() {
            let total: i64 = self.best_scores.iter().copied().map(i64::from).sum();
            let quizzes = total as f64 / self.best_scores.len() as f64 / 100.0;
            mastery = LESSON_WEIGHT * mastery + QUIZ_WEIGHT * quizzes;
        }
        (100.0 * mastery.clamp(0.0, 1.0)).round_ties_even() as i64
    }

    /// The unfinished course with the least progress, the first among equals.
    fn next_course(&self) -> Option<&str> {
        let progress = |course: &CourseStanding| completion(course.lessons, course.percent_sum);
        self.courses
            .iter()
            .filter(|course| course.lessons > 0 && progress(course) < 1.0)
            .min_by(|a, b| progress(a).total_cmp(&progress(b)))
            .map(|course| course.slug.as_str())
    }
}

impl SkillMap {
    pub fn new(progress: Vec<SkillProgress>) -> Self {
        let mut rated: Vec<_> = progress
            .iter()
            .map(|skill| (skill.mastery(), skill))
            .collect();
        rated.sort_by_key(|(mastery, _)| *mastery);
        let suggestions = suggestions(&rated);

        let mut skills: Vec<_> = progress.into_iter().map(Skill::from).collect();
        skills.sort_by_cached_key(|skill| (skill.domain.to_lowercase(), skill.name.to_lowercase()));
        let weak = skills.iter().filter(|skill| skill.is_weak);
        Self {
            weak_areas: weak.map(|skill| skill.slug.clone()).collect(),
            skills,
            suggestions,
        }
    }
}

fn is_weak(mastery: i64, skill: &SkillProgress) -> bool {
    !skill.courses.is_empty() && mastery < WEAK_BELOW
}

/// Takes skills from the weakest to the strongest.
fn suggestions(rated: &[(i64, &SkillProgress)]) -> Vec<String> {
    let weak = rated
        .iter()
        .filter(|(mastery, skill)| is_weak(*mastery, skill));
    // A course has one category, so none comes twice.
    let courses = weak.filter_map(|(_, skill)| skill.next_course());
    courses.take(MAX_SUGGESTIONS).map(str::to_owned).collect()
}

impl From<SkillProgress> for Skill {
    fn from(progress: SkillProgress) -> Self {
        let mastery = progress.mastery();
        Self {
            mastery,
            course_count: progress.courses.len(),
            is_weak: is_weak(mastery, &progress),
            slug: progress.slug,
            name: progress.name,
            domain: progress.domain,
        }
    }
}

#[async_trait]
pub trait SkillRepository: Send + Sync {
    /// Categories with published courses.
    async fn progress(&self, user_id: Uuid) -> Result<Vec<SkillProgress>, StorageError>;
}
