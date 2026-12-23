#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::sync::Mutex;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use cyberdyne_application::recommendations::{RecommendationsCache, recommend};
use cyberdyne_domain::ai_chat::llm::{ChatModel, LlmChunk, LlmRequest, LlmResponse, ProviderError};
use cyberdyne_domain::analytics::LearnerCounts;
use cyberdyne_domain::recommendations::{
    Candidate, Level, Recommendations, Situation, SituationReader,
};
use cyberdyne_domain::storage::StorageError;
use futures_core::stream::BoxStream;
use uuid::Uuid;

const HOUR: Duration = Duration::from_secs(3600);
const LEARNER: Uuid = Uuid::from_u128(1);

struct Fixed(Situation);

#[async_trait]
impl SituationReader for Fixed {
    async fn situation(&self, _: Uuid) -> Result<Situation, StorageError> {
        Ok(self.0.clone())
    }
}

#[derive(Default)]
struct Scripted(Mutex<Vec<(String, String)>>);

#[async_trait]
impl ChatModel for Scripted {
    async fn complete(&self, request: LlmRequest<'_>) -> Result<LlmResponse, ProviderError> {
        let question = request.messages.last().unwrap().content.clone();
        let asked = (request.system_prompt.to_owned(), question);
        self.0.lock().unwrap().push(asked);
        Ok(LlmResponse {
            content: "Great progress!".to_owned(),
            ..LlmResponse::default()
        })
    }

    fn stream<'a>(&'a self, _: LlmRequest<'a>) -> BoxStream<'a, Result<LlmChunk, ProviderError>> {
        unreachable!("nothing here is streamed")
    }
}

fn course(title: &str, level: Level) -> Candidate {
    Candidate {
        slug: title.to_lowercase(),
        title: title.to_owned(),
        level,
        is_mandatory: false,
        sort_order: 0,
    }
}

fn learner() -> LearnerCounts {
    LearnerCounts::default()
}

async fn recommended(courses: Vec<Candidate>, learner: LearnerCounts) -> Recommendations {
    let reader = Fixed(Situation { learner, courses });
    let cache = RecommendationsCache::new(HOUR);
    let model = Scripted::default();
    recommend(&reader, &model, &cache, LEARNER, Instant::now())
        .await
        .unwrap()
}

fn titles(recommendations: &Recommendations) -> Vec<&str> {
    let courses = recommendations.courses.iter();
    courses.map(|course| course.title.as_str()).collect()
}

fn reasons(recommendations: &Recommendations) -> Vec<&str> {
    let courses = recommendations.courses.iter();
    courses.map(|course| course.reason).collect()
}

#[tokio::test]
async fn beginners_start_with_beginner_courses() {
    use Level::{Advanced, Beginner, Intermediate};
    let courses = vec![
        course("Adv", Advanced),
        course("Beg", Beginner),
        course("Int", Intermediate),
    ];
    let result = recommended(courses, learner()).await;
    assert_eq!(titles(&result), ["Beg", "Int", "Adv"]);
    let step_up = "A step up to stretch your skills";
    assert_eq!(
        reasons(&result),
        ["Matches your current level", step_up, step_up]
    );
    assert_eq!(result.summary, "Great progress!");
}

#[tokio::test]
async fn three_courses_are_enough() {
    let courses = (0..6).map(|n| Candidate {
        sort_order: -n,
        ..course(&format!("C{n}"), Level::Beginner)
    });
    assert_eq!(
        titles(&recommended(courses.collect(), learner()).await),
        ["C5", "C4", "C3"]
    );
}

#[tokio::test]
async fn mandatory_courses_come_first() {
    let mandatory = Candidate {
        is_mandatory: true,
        ..course("Must", Level::Advanced)
    };
    let courses = vec![course("Beg", Level::Beginner), mandatory];
    let result = recommended(courses, learner()).await;
    assert_eq!(titles(&result), ["Must", "Beg"]);
    assert_eq!(reasons(&result)[0], "Required course");
}

#[tokio::test]
async fn experience_raises_the_level() {
    let passed = LearnerCounts {
        quizzes_passed: 1,
        ..learner()
    };
    let certified = LearnerCounts {
        certificates: 1,
        ..learner()
    };
    let on_a_path = LearnerCounts {
        completed_paths: 1,
        ..learner()
    };
    for (learner, first) in [(passed, "Int"), (certified, "Adv"), (on_a_path, "Adv")] {
        let courses = vec![
            course("Beg", Level::Beginner),
            course("Int", Level::Intermediate),
            course("Adv", Level::Advanced),
        ];
        let result = recommended(courses, learner).await;
        assert_eq!(titles(&result)[0], first);
        let refresher = "A solid refresher at a level you have covered";
        assert!(reasons(&result).contains(&refresher));
    }
}

#[tokio::test]
async fn the_model_introduces_the_courses() {
    let reader = Fixed(Situation {
        learner: LearnerCounts {
            completed_modules: 4,
            quizzes_passed: 1,
            quizzes_attempted: 2,
            certificates: 1,
            ..learner()
        },
        courses: vec![
            course("Beg", Level::Beginner),
            course("Adv", Level::Advanced),
        ],
    });
    let (model, cache) = (Scripted::default(), RecommendationsCache::new(HOUR));
    recommend(&reader, &model, &cache, LEARNER, Instant::now())
        .await
        .unwrap();
    let system = "You are an encouraging learning advisor for Cyberdyne Academy. Given a learner's progress and a shortlist of recommended courses, write a warm 2-3 sentence intro that motivates them to start the shortlist. Do not invent courses beyond the ones listed, do not ask questions, and do not mention that you are an AI.";
    let prompt = "Learner progress: 4 modules completed, 1/2 quizzes passed, 1 certificates earned.\nRecommended courses: Adv (Advanced); Beg (Beginner).\nWrite the intro.";
    assert_eq!(
        *model.0.lock().unwrap(),
        [(system.to_owned(), prompt.to_owned())]
    );
}

#[tokio::test]
async fn an_empty_catalogue_is_explained_without_the_model() {
    let reader = Fixed(Situation::default());
    let (model, cache) = (Scripted::default(), RecommendationsCache::new(HOUR));
    let result = recommend(&reader, &model, &cache, LEARNER, Instant::now())
        .await
        .unwrap();
    assert!(result.courses.is_empty());
    assert!(result.summary.contains("no published courses"));
    assert!(model.0.lock().unwrap().is_empty());
}

#[tokio::test]
async fn the_model_is_asked_once_per_learner_until_the_answer_expires() {
    let reader = Fixed(Situation {
        learner: learner(),
        courses: vec![course("Beg", Level::Beginner)],
    });
    let (model, cache) = (Scripted::default(), RecommendationsCache::new(HOUR));
    let start = Instant::now();
    let other = Uuid::from_u128(2);
    for (user, seconds, asked) in [
        (LEARNER, 0, 1),
        (LEARNER, 3599, 1),
        (LEARNER, 3600, 2),
        (other, 3600, 3),
        (LEARNER, 3601, 3),
    ] {
        let now = start + Duration::from_secs(seconds);
        let result = recommend(&reader, &model, &cache, user, now).await.unwrap();
        assert_eq!(titles(&result), ["Beg"]);
        assert_eq!(model.0.lock().unwrap().len(), asked, "after {seconds} s");
    }
}

#[test]
fn cached_answers_expire_and_belong_to_one_learner() {
    let cache = RecommendationsCache::new(Duration::from_secs(100));
    let start = Instant::now();
    let value = Recommendations {
        summary: "hi".to_owned(),
        courses: Vec::new(),
    };
    assert_eq!(cache.get(LEARNER, start), None);
    cache.set(LEARNER, value.clone(), start);
    assert_eq!(
        cache.get(LEARNER, start + Duration::from_secs(99)),
        Some(value)
    );
    assert_eq!(cache.get(LEARNER, start + Duration::from_secs(100)), None);
    assert_eq!(cache.get(Uuid::from_u128(2), start), None);
}
