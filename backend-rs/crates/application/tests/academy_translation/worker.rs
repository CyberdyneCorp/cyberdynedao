use std::sync::Arc;
use std::time::Duration;

use cyberdyne_application::academy_translation::worker::{Worker, run_pool};
use cyberdyne_domain::academy_translation::MAX_ATTEMPTS;
use cyberdyne_domain::academy_translation::PassageKind::{Course, Lesson};
use tokio::sync::watch;

use crate::fakes::{Academy, Behaviour, Model, Queue, counts, passage};

struct Setup {
    queue: Arc<Queue>,
    academy: Arc<Academy>,
    model: Arc<Model>,
}

impl Setup {
    fn new(queue: Queue, behaviour: Behaviour) -> Self {
        let passages = vec![
            passage(Course, "Algebra", Some("d")),
            passage(Lesson, "Intro", Some("has `code`")),
        ];
        Self {
            queue: Arc::new(queue),
            academy: Arc::new(Academy::new(passages)),
            model: Arc::new(Model::new(behaviour)),
        }
    }

    fn worker(&self) -> Worker {
        Worker {
            queue: self.queue.clone(),
            academy: self.academy.clone(),
            model: self.model.clone(),
            idle: Duration::from_millis(5),
        }
    }

    async fn run_once(&self) -> bool {
        let (_stop, stopped) = watch::channel(false);
        self.worker().run_once(&stopped).await.unwrap()
    }
}

async fn until(mut condition: impl FnMut() -> bool) {
    let wait = async {
        while !condition() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(5), wait)
        .await
        .unwrap();
}

#[tokio::test]
async fn a_job_is_translated_and_done() {
    let setup = Setup::new(Queue::with("alg", "pending"), Behaviour::Echo);
    assert!(setup.run_once().await);
    assert_eq!(setup.queue.state(), ("done", 0, None));
    assert_eq!(setup.academy.saved().len(), 2);
    assert!(!setup.run_once().await, "the queue is empty");
}

#[tokio::test]
async fn a_failed_job_is_retried_until_it_has_failed_too_often() {
    let setup = Setup::new(Queue::with("alg", "pending"), Behaviour::FailOn("d"));
    setup.run_once().await;
    let boom = Some("boom".to_owned());
    assert_eq!(setup.queue.state(), ("pending", 1, boom.clone()));
    for _ in 1..MAX_ATTEMPTS {
        setup.run_once().await;
    }
    assert_eq!(setup.queue.state(), ("failed", MAX_ATTEMPTS, boom));
    assert!(!setup.run_once().await);
}

#[tokio::test]
async fn a_job_with_a_garbled_lesson_is_retried_and_names_it() {
    let setup = Setup::new(Queue::with("alg", "pending"), Behaviour::DropAbove(0));
    setup.run_once().await;
    let (status, attempts, error) = setup.queue.state();
    assert_eq!((status, attempts), ("pending", 1));
    let lesson = &setup.academy.passages[1];
    let named = format!("lesson \"Intro\" ({})", lesson.id);
    assert!(error.unwrap().contains(&named));
    assert_eq!(setup.academy.saved().len(), 1, "the course is kept");
}

#[tokio::test]
async fn a_job_of_a_deleted_course_fails() {
    let setup = Setup::new(Queue::with("gone", "pending"), Behaviour::Echo);
    setup.run_once().await;
    let gone = Some("gone".to_owned());
    assert_eq!(setup.queue.state(), ("pending", 1, gone));
}

#[tokio::test]
async fn interrupted_jobs_resume_once_and_the_pool_stops() {
    let setup = Setup::new(Queue::with("alg", "running"), Behaviour::Echo);
    let (stop, stopped) = watch::channel(false);
    let pool = tokio::spawn(run_pool(setup.worker(), 4, stopped));
    until(|| setup.queue.state().0 == "done").await;
    stop.send_replace(true);
    pool.await.unwrap();
    let asked = setup.model.asked();
    assert!(counts(&asked).values().all(|times| *times == 1));
}

#[tokio::test]
async fn a_shutdown_gives_the_job_back_without_an_attempt() {
    let setup = Setup::new(Queue::with("alg", "pending"), Behaviour::Hang);
    let (stop, stopped) = watch::channel(false);
    let pool = tokio::spawn(run_pool(setup.worker(), 2, stopped));
    until(|| !setup.model.asked().is_empty()).await;
    assert_eq!(setup.queue.state().0, "running");
    stop.send_replace(true);
    tokio::time::timeout(Duration::from_secs(1), pool)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(setup.queue.state(), ("pending", 0, None));
    assert!(setup.academy.saved().is_empty());
}

#[tokio::test]
async fn no_workers_touch_nothing() {
    let setup = Setup::new(Queue::with("alg", "running"), Behaviour::Echo);
    let (_stop, stopped) = watch::channel(false);
    run_pool(setup.worker(), 0, stopped).await;
    assert_eq!(setup.queue.state().0, "running");
}
