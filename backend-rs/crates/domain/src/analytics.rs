//! Dashboards: a learner's own standing, and the platform's figures for editors.

use async_trait::async_trait;
use uuid::Uuid;

use crate::storage::StorageError;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct LearnerCounts {
    pub enrolled_paths: i64,
    pub completed_paths: i64,
    pub active_paths: i64,
    pub completed_modules: i64,
    pub in_progress_modules: i64,
    pub started_modules: i64,
    /// Over every started module.
    pub module_percent_sum: i64,
    pub certificates: i64,
    pub quizzes_attempted: i64,
    pub quizzes_passed: i64,
    /// The best score of each attempted quiz, added up.
    pub best_score_sum: i64,
    pub total_quiz_attempts: i64,
    /// Every lesson completed.
    pub completed_courses: i64,
    pub in_progress_courses: i64,
}

impl LearnerCounts {
    pub fn average_module_percent(&self) -> f64 {
        mean(self.module_percent_sum, self.started_modules)
    }

    pub fn quiz_pass_rate(&self) -> f64 {
        rate(self.quizzes_passed, self.quizzes_attempted)
    }

    pub fn average_quiz_score(&self) -> f64 {
        mean(self.best_score_sum, self.quizzes_attempted)
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlatformCounts {
    pub learners: i64,
    pub enrollments: i64,
    pub completed_enrollments: i64,
    pub published_courses: i64,
    pub draft_courses: i64,
    pub modules: i64,
    pub paths: i64,
    pub certificates: i64,
    pub quiz_attempts: i64,
    pub passed_quiz_attempts: i64,
    pub quiz_score_sum: i64,
}

impl PlatformCounts {
    pub fn enrollment_completion_rate(&self) -> f64 {
        rate(self.completed_enrollments, self.enrollments)
    }

    pub fn quiz_pass_rate(&self) -> f64 {
        rate(self.passed_quiz_attempts, self.quiz_attempts)
    }

    pub fn average_quiz_score(&self) -> f64 {
        mean(self.quiz_score_sum, self.quiz_attempts)
    }
}

/// A percentage, zero of nothing.
fn rate(part: i64, whole: i64) -> f64 {
    if whole <= 0 {
        return 0.0;
    }
    one_decimal(part as f64 / whole as f64 * 100.0)
}

/// Zero over nothing.
fn mean(sum: i64, count: i64) -> f64 {
    if count <= 0 {
        return 0.0;
    }
    one_decimal(sum as f64 / count as f64)
}

/// Rounds the exact value, halves to the even digit. Multiplying by ten first would move some
/// values onto or off a half.
fn one_decimal(value: f64) -> f64 {
    format!("{value:.1}").parse().unwrap_or(value)
}

#[async_trait]
pub trait AnalyticsRepository: Send + Sync {
    async fn learner(&self, user_id: Uuid) -> Result<LearnerCounts, StorageError>;
    async fn platform(&self) -> Result<PlatformCounts, StorageError>;
}

#[cfg(test)]
mod tests {
    use super::one_decimal;

    #[test]
    fn rounding_matches_python() {
        for (value, expected) in [
            (0.25, 0.2),
            (0.35, 0.3),
            (0.75, 0.8),
            (62.5, 62.5),
            (66.25, 66.2),
            (66.75, 66.8),
            (0.05, 0.1),
            (2.45, 2.5),
            (33.333_333_333_333_33, 33.3),
            (99.95, 100.0),
        ] {
            assert_eq!(one_decimal(value), expected, "{value}");
        }
    }
}
