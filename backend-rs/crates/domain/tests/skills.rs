use cyberdyne_domain::skills::{CourseStanding, SkillMap, SkillProgress};

fn course(slug: &str, lessons: i64, percent_sum: i64) -> CourseStanding {
    CourseStanding {
        slug: slug.to_owned(),
        lessons,
        percent_sum,
    }
}

fn skill(slug: &str, courses: Vec<CourseStanding>, best_scores: &[i32]) -> SkillProgress {
    SkillProgress {
        slug: slug.to_owned(),
        name: slug.to_owned(),
        domain: "General".to_owned(),
        courses,
        best_scores: best_scores.to_vec(),
    }
}

#[test]
fn mastery_is_lessons_alone_until_a_quiz_is_taken() {
    for (percent_sum, scores, mastery) in [
        (100, &[][..], 50),
        (200, &[40, 60], 80),
        (0, &[100], 40),
        (0, &[0], 0),
        // More progress than lessons cannot pass 100.
        (900, &[100], 100),
        // Halves round to the even number.
        (25, &[], 12),
    ] {
        let map = SkillMap::new(vec![skill(
            "calc",
            vec![course("c", 2, percent_sum)],
            scores,
        )]);
        assert_eq!(map.skills[0].mastery, mastery);
    }
}

#[test]
fn low_mastery_is_a_weak_area() {
    let map = SkillMap::new(vec![
        skill("weak", vec![course("w", 1, 39)], &[]),
        skill("fair", vec![course("f", 1, 40)], &[]),
        skill("ghost", vec![], &[]),
    ]);
    assert_eq!(map.weak_areas, ["weak"]);
    let weak: Vec<_> = map.skills.iter().filter(|skill| skill.is_weak).collect();
    assert_eq!((weak.len(), weak[0].slug.as_str()), (1, "weak"));
}

#[test]
fn the_weakest_skills_are_suggested_first() {
    let map = SkillMap::new(vec![
        skill("a", vec![course("course-a", 1, 35)], &[]),
        skill("b", vec![course("course-b", 1, 10)], &[]),
        skill("c", vec![course("course-c", 1, 90)], &[]),
    ]);
    assert_eq!(map.suggestions, ["course-b", "course-a"]);

    let many = (0..7).map(|n| skill("s", vec![course(&format!("c{n}"), 1, 0)], &[]));
    let map = SkillMap::new(many.collect());
    assert_eq!(map.suggestions, ["c0", "c1", "c2", "c3", "c4"]);
}

#[test]
fn a_skill_suggests_its_least_advanced_unfinished_course() {
    let courses = vec![
        course("empty", 0, 0),
        course("done", 1, 100),
        course("started", 4, 40),
        course("first-new", 5, 0),
        course("second-new", 5, 0),
    ];
    assert_eq!(
        SkillMap::new(vec![skill("s", courses, &[])]).suggestions,
        ["first-new"]
    );
    let empty = skill("s", vec![course("empty", 0, 0)], &[]);
    assert!(SkillMap::new(vec![empty]).suggestions.is_empty());
}

#[test]
fn skills_are_sorted_by_domain_then_name() {
    let named = |slug: &str, name: &str, domain: &str| SkillProgress {
        name: name.to_owned(),
        domain: domain.to_owned(),
        ..skill(slug, vec![], &[])
    };
    let map = SkillMap::new(vec![
        named("z", "Zeta", "math"),
        named("a", "Alpha", "Physics"),
        named("m", "mu", "Math"),
    ]);
    let slugs: Vec<_> = map.skills.iter().map(|skill| skill.slug.as_str()).collect();
    assert_eq!(slugs, ["m", "z", "a"]);
}
