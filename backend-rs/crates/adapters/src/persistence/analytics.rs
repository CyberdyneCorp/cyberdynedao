use async_trait::async_trait;
use cyberdyne_domain::analytics::{AnalyticsRepository, LearnerCounts, PlatformCounts};
use cyberdyne_domain::storage::StorageError;
use sqlx::FromRow;
use uuid::Uuid;

use crate::database::UnitOfWork;

/// Reads the tables of several contexts, and writes none.
pub struct PgAnalyticsRepository(pub UnitOfWork);

#[derive(FromRow)]
struct LearnerRow {
    enrolled_paths: i64,
    completed_paths: i64,
    active_paths: i64,
    started_modules: i64,
    completed_modules: i64,
    in_progress_modules: i64,
    module_percent_sum: i64,
    certificates: i64,
    quizzes_attempted: i64,
    quizzes_passed: i64,
    best_score_sum: i64,
    total_quiz_attempts: i64,
    started_courses: i64,
    completed_courses: i64,
}

#[derive(FromRow)]
struct PlatformRow {
    learners: i64,
    enrollments: i64,
    completed_enrollments: i64,
    published_courses: i64,
    draft_courses: i64,
    modules: i64,
    paths: i64,
    certificates: i64,
    quiz_attempts: i64,
    passed_quiz_attempts: i64,
    quiz_score_sum: i64,
}

#[async_trait]
impl AnalyticsRepository for PgAnalyticsRepository {
    async fn learner(&self, user_id: Uuid) -> Result<LearnerCounts, StorageError> {
        let query = sqlx::query_as::<_, LearnerRow>(
            "SELECT paths.*, modules.*, quizzes.*, courses.*,
                    (SELECT count(*) FROM certificates WHERE user_id = $1) AS certificates
             FROM (SELECT count(*) AS enrolled_paths,
                          count(*) FILTER (WHERE status = 'completed') AS completed_paths,
                          count(*) FILTER (WHERE status = 'active') AS active_paths
                   FROM enrollments WHERE user_id = $1) paths,
                  (SELECT count(*) AS started_modules,
                          count(completed_at) AS completed_modules,
                          count(*) FILTER (WHERE percent > 0 AND percent < 100)
                            AS in_progress_modules,
                          coalesce(sum(percent), 0) AS module_percent_sum
                   FROM module_progress WHERE user_id = $1) modules,
                  (SELECT count(*) AS quizzes_attempted,
                          count(*) FILTER (WHERE passed) AS quizzes_passed,
                          coalesce(sum(best), 0) AS best_score_sum,
                          coalesce(sum(attempts), 0)::bigint AS total_quiz_attempts
                   FROM (SELECT max(score) AS best, bool_or(passed) AS passed,
                                count(*) AS attempts
                         FROM quiz_attempts WHERE user_id = $1 GROUP BY quiz_id) quiz) quizzes,
                  (SELECT count(*) AS started_courses,
                          count(*) FILTER (WHERE lessons > 0 AND completed >= lessons)
                            AS completed_courses
                   FROM (SELECT count(completed_at) AS completed,
                                (SELECT count(*) FROM lessons
                                 WHERE lessons.course_id = progress.course_id) AS lessons
                         FROM lesson_progress progress WHERE user_id = $1
                         GROUP BY progress.course_id) course) courses",
        )
        .bind(user_id);
        let row = self.0.run(async |db| query.fetch_one(db).await).await?;
        Ok(LearnerCounts {
            enrolled_paths: row.enrolled_paths,
            completed_paths: row.completed_paths,
            active_paths: row.active_paths,
            completed_modules: row.completed_modules,
            in_progress_modules: row.in_progress_modules,
            started_modules: row.started_modules,
            module_percent_sum: row.module_percent_sum,
            certificates: row.certificates,
            quizzes_attempted: row.quizzes_attempted,
            quizzes_passed: row.quizzes_passed,
            best_score_sum: row.best_score_sum,
            total_quiz_attempts: row.total_quiz_attempts,
            completed_courses: row.completed_courses,
            in_progress_courses: row.started_courses - row.completed_courses,
        })
    }

    async fn platform(&self) -> Result<PlatformCounts, StorageError> {
        let query = sqlx::query_as::<_, PlatformRow>(
            "SELECT enrollments.*, courses.*, attempts.*,
                    (SELECT count(*) FROM learning_modules) AS modules,
                    (SELECT count(*) FROM learning_paths) AS paths,
                    (SELECT count(*) FROM certificates) AS certificates
             FROM (SELECT count(DISTINCT user_id) AS learners, count(*) AS enrollments,
                          count(*) FILTER (WHERE status = 'completed') AS completed_enrollments
                   FROM enrollments) enrollments,
                  (SELECT count(*) FILTER (WHERE status = 'published') AS published_courses,
                          count(*) FILTER (WHERE status = 'draft') AS draft_courses
                   FROM courses) courses,
                  (SELECT count(*) AS quiz_attempts,
                          count(*) FILTER (WHERE passed) AS passed_quiz_attempts,
                          coalesce(sum(score), 0) AS quiz_score_sum
                   FROM quiz_attempts) attempts",
        );
        let row = self.0.run(async |db| query.fetch_one(db).await).await?;
        Ok(PlatformCounts {
            learners: row.learners,
            enrollments: row.enrollments,
            completed_enrollments: row.completed_enrollments,
            published_courses: row.published_courses,
            draft_courses: row.draft_courses,
            modules: row.modules,
            paths: row.paths,
            certificates: row.certificates,
            quiz_attempts: row.quiz_attempts,
            passed_quiz_attempts: row.passed_quiz_attempts,
            quiz_score_sum: row.quiz_score_sum,
        })
    }
}
