//! Badges earned the first time a learner's figures reach their target.

use std::collections::HashMap;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::storage::StorageError;

/// A learner's figures. Quizzes count once however often they are retaken.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LearnerMetrics {
    pub courses_completed: i64,
    pub quizzes_passed: i64,
    pub perfect_quizzes: i64,
    pub certificates_earned: i64,
    pub modules_completed: i64,
}

#[derive(Debug)]
pub struct Achievement {
    /// Stored once earned, so it must stay stable.
    pub key: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub icon: &'static str,
    pub target: i64,
    metric: fn(&LearnerMetrics) -> i64,
}

/// In display order.
pub static ACHIEVEMENTS: [Achievement; 9] = [
    Achievement {
        key: "first_course",
        title: "First Steps",
        description: "Complete your first course.",
        icon: "🎓",
        target: 1,
        metric: |learner| learner.courses_completed,
    },
    Achievement {
        key: "five_courses",
        title: "Getting Serious",
        description: "Complete five courses.",
        icon: "📚",
        target: 5,
        metric: |learner| learner.courses_completed,
    },
    Achievement {
        key: "ten_courses",
        title: "Dedicated Learner",
        description: "Complete ten courses.",
        icon: "🏅",
        target: 10,
        metric: |learner| learner.courses_completed,
    },
    Achievement {
        key: "first_quiz",
        title: "Quiz Rookie",
        description: "Pass your first quiz.",
        icon: "✅",
        target: 1,
        metric: |learner| learner.quizzes_passed,
    },
    Achievement {
        key: "quiz_master",
        title: "Quiz Master",
        description: "Pass ten quizzes.",
        icon: "🧠",
        target: 10,
        metric: |learner| learner.quizzes_passed,
    },
    Achievement {
        key: "perfectionist",
        title: "Perfectionist",
        description: "Score 100% on five quizzes.",
        icon: "💯",
        target: 5,
        metric: |learner| learner.perfect_quizzes,
    },
    Achievement {
        key: "first_certificate",
        title: "Certified",
        description: "Earn your first certificate.",
        icon: "📜",
        target: 1,
        metric: |learner| learner.certificates_earned,
    },
    Achievement {
        key: "scholar",
        title: "Scholar",
        description: "Earn five certificates.",
        icon: "🏆",
        target: 5,
        metric: |learner| learner.certificates_earned,
    },
    Achievement {
        key: "module_explorer",
        title: "Module Explorer",
        description: "Complete five modules.",
        icon: "🧩",
        target: 5,
        metric: |learner| learner.modules_completed,
    },
];

#[derive(Debug)]
pub struct AchievementStatus {
    pub achievement: &'static Achievement,
    /// Never past the target.
    pub current: i64,
    pub earned_at: Option<DateTime<Utc>>,
}

/// Every achievement's status, and the keys of those earned just now.
pub fn evaluate(
    metrics: &LearnerMetrics,
    earned: &HashMap<String, DateTime<Utc>>,
    now: DateTime<Utc>,
) -> (Vec<AchievementStatus>, Vec<&'static str>) {
    let mut newly_earned = Vec::new();
    let status = |achievement: &'static Achievement| {
        let value = (achievement.metric)(metrics);
        let earned_at = (value >= achievement.target).then(|| {
            earned.get(achievement.key).copied().unwrap_or_else(|| {
                newly_earned.push(achievement.key);
                now
            })
        });
        AchievementStatus {
            achievement,
            current: value.min(achievement.target),
            earned_at,
        }
    };
    let statuses = ACHIEVEMENTS.iter().map(status).collect();
    (statuses, newly_earned)
}

#[async_trait]
pub trait AchievementRepository: Send + Sync {
    async fn metrics(&self, user_id: Uuid) -> Result<LearnerMetrics, StorageError>;
    /// When each achievement was earned, by key.
    async fn earned(&self, user_id: Uuid) -> Result<HashMap<String, DateTime<Utc>>, StorageError>;
    /// Achievements recorded before keep their date.
    async fn record(
        &self,
        user_id: Uuid,
        keys: &[&str],
        earned_at: DateTime<Utc>,
    ) -> Result<(), StorageError>;
}
