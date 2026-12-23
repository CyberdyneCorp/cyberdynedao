use std::collections::HashMap;

use async_trait::async_trait;
use cyberdyne_domain::skills::{CourseStanding, SkillProgress, SkillRepository};
use cyberdyne_domain::storage::StorageError;
use sqlx::FromRow;
use uuid::Uuid;

use crate::database::UnitOfWork;

/// Reads the tables of several contexts, and writes none.
pub struct PgSkillRepository(pub UnitOfWork);

#[derive(FromRow)]
struct CourseRow {
    category_id: Uuid,
    skill: String,
    name: String,
    domain: String,
    slug: String,
    lessons: i64,
    percent_sum: i64,
}

#[async_trait]
impl SkillRepository for PgSkillRepository {
    async fn progress(&self, user_id: Uuid) -> Result<Vec<SkillProgress>, StorageError> {
        // Between courses and skills alike, the first stored is suggested first.
        let courses = sqlx::query_as::<_, CourseRow>(
            "SELECT c.category_id, category.slug AS skill, category.name,
                    coalesce(nullif(parent.name, ''), category.name) AS domain, c.slug,
                    count(l.id) AS lessons, coalesce(sum(p.percent), 0) AS percent_sum
             FROM courses c
             JOIN categories category ON category.id = c.category_id
             LEFT JOIN categories parent ON parent.id = category.parent_id
             LEFT JOIN lessons l ON l.course_id = c.id
             LEFT JOIN lesson_progress p ON p.lesson_id = l.id AND p.user_id = $1
             WHERE c.status = 'published'
             GROUP BY c.id, c.ctid, category.id, parent.id
             ORDER BY c.ctid",
        )
        .bind(user_id);
        let scores = sqlx::query_as::<_, (Uuid, i32)>(
            "SELECT c.category_id, max(a.score) FROM quiz_attempts a
             JOIN quizzes q ON q.id = a.quiz_id
             JOIN lessons l ON l.id = q.lesson_id
             JOIN courses c ON c.id = l.course_id
             WHERE a.user_id = $1 AND c.status = 'published' AND c.category_id IS NOT NULL
             GROUP BY c.category_id, a.quiz_id",
        )
        .bind(user_id);
        let courses = self.0.run(async |db| courses.fetch_all(db).await).await?;
        let scores = self.0.run(async |db| scores.fetch_all(db).await).await?;

        let mut skills: Vec<SkillProgress> = Vec::new();
        let mut positions = HashMap::new();
        for row in courses {
            let position = *positions.entry(row.category_id).or_insert_with(|| {
                skills.push(SkillProgress {
                    slug: row.skill,
                    name: row.name,
                    domain: row.domain,
                    ..SkillProgress::default()
                });
                skills.len() - 1
            });
            skills[position].courses.push(CourseStanding {
                slug: row.slug,
                lessons: row.lessons,
                percent_sum: row.percent_sum,
            });
        }
        for (category, best) in scores {
            if let Some(&position) = positions.get(&category) {
                skills[position].best_scores.push(best);
            }
        }
        Ok(skills)
    }
}
