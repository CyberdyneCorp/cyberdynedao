use cyberdyne_domain::analytics::{LearnerCounts, PlatformCounts};

#[test]
fn a_learners_averages_and_rates() {
    let counts = LearnerCounts {
        module_percent_sum: 300,
        started_modules: 6,
        quizzes_attempted: 4,
        best_score_sum: 300,
        quizzes_passed: 3,
        ..LearnerCounts::default()
    };
    assert_eq!(counts.average_module_percent(), 50.0);
    assert_eq!(counts.quiz_pass_rate(), 75.0);
    assert_eq!(counts.average_quiz_score(), 75.0);
}

#[test]
fn nothing_yet_is_zero() {
    let learner = LearnerCounts::default();
    assert_eq!(learner.average_module_percent(), 0.0);
    assert_eq!(
        (learner.quiz_pass_rate(), learner.average_quiz_score()),
        (0.0, 0.0)
    );
    let platform = PlatformCounts::default();
    assert_eq!(platform.enrollment_completion_rate(), 0.0);
    assert_eq!(
        (platform.quiz_pass_rate(), platform.average_quiz_score()),
        (0.0, 0.0)
    );
}

#[test]
fn the_platforms_rates() {
    let counts = PlatformCounts {
        enrollments: 20,
        completed_enrollments: 5,
        quiz_attempts: 40,
        passed_quiz_attempts: 30,
        quiz_score_sum: 2800,
        ..PlatformCounts::default()
    };
    assert_eq!(counts.enrollment_completion_rate(), 25.0);
    assert_eq!(
        (counts.quiz_pass_rate(), counts.average_quiz_score()),
        (75.0, 70.0)
    );
    let third = PlatformCounts {
        enrollments: 3,
        completed_enrollments: 1,
        ..PlatformCounts::default()
    };
    assert_eq!(third.enrollment_completion_rate(), 33.3);
}
