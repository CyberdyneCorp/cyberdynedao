//! What the version-controlled Academy content must keep: the courses there are, their level
//! and shape, and blocks the site can render.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::collections::{BTreeSet, HashSet};
use std::path::Path;
use std::sync::LazyLock;

use cyberdyne_adapters::content;
use cyberdyne_domain::academy_seed::{AcademyContent, SeedCourse, SeedLesson, category_for};
use cyberdyne_domain::courses::LessonType::{self, Code, Quiz, Text, Video};
use regex::Regex;

static CONTENT: LazyLock<AcademyContent> = LazyLock::new(|| {
    content::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap()
});

fn course(slug: &str) -> &'static SeedCourse {
    let found = CONTENT.courses.iter().find(|course| course.slug == slug);
    found.unwrap_or_else(|| panic!("no course {slug}"))
}

/// The courses of a track, one per level.
fn track(prefix: &str) -> [&'static SeedCourse; 3] {
    ["basics", "intermediate", "advanced"].map(|level| course(&format!("{prefix}-{level}")))
}

fn of_type(course: &SeedCourse, wanted: LessonType) -> Vec<&SeedLesson> {
    let lessons = course.lessons.iter();
    lessons.filter(|l| l.lesson_type == wanted).collect()
}

/// Whether all lessons besides quizzes are of these types, each of which occurs.
fn is_made_of(course: &SeedCourse, types: &[LessonType]) -> bool {
    let mut lessons = course.lessons.iter().map(|lesson| lesson.lesson_type);
    types
        .iter()
        .all(|wanted| !of_type(course, *wanted).is_empty())
        && lessons.all(|found| found == Quiz || types.contains(&found))
}

fn text(lesson: &SeedLesson) -> &str {
    lesson.text_body.as_deref().unwrap_or_default()
}

fn body(course: &SeedCourse) -> String {
    let texts: Vec<_> = course.lessons.iter().map(text).collect();
    texts.join("\n")
}

fn titles(course: &SeedCourse) -> String {
    let titles: Vec<_> = course.lessons.iter().map(|l| l.title.as_str()).collect();
    titles.join(" | ")
}

fn mentions(place: &str, text: &str, needles: &[&str]) {
    let text = text.to_lowercase();
    for needle in needles {
        assert!(
            text.contains(&needle.to_lowercase()),
            "{place}: no {needle:?}"
        );
    }
}

fn diagrams(course: &SeedCourse) -> usize {
    body(course).matches("```mermaid").count()
}

/// Plots hold JSON the site draws. Returns how many there are.
fn plots(course: &SeedCourse) -> usize {
    let fence = Regex::new(r"(?s)```(plot|vectors)\n(.*?)\n```").unwrap();
    let mut count = 0;
    for block in fence.captures_iter(&body(course)) {
        let parsed: Result<serde_json::Value, _> = serde_json::from_str(&block[2]);
        assert!(parsed.is_ok(), "{}: {}", course.slug, &block[2]);
        count += usize::from(&block[1] == "plot");
    }
    count
}

/// Every lesson that teaches is followed by a quiz, and the course ends with one.
fn assert_quizzed(course: &SeedCourse) {
    let slug = &course.slug;
    for pair in course.lessons.windows(2) {
        let is_quizzed = pair[0].lesson_type == Quiz || pair[1].lesson_type == Quiz;
        assert!(is_quizzed, "{slug}/{}: no quiz follows", pair[0].title);
    }
    assert_eq!(course.lessons.last().unwrap().lesson_type, Quiz, "{slug}");
    for quiz in of_type(course, Quiz) {
        assert!(quiz.quiz.is_some(), "{slug}/{}: no questions", quiz.title);
    }
}

/// The site's parser rejects mindmaps with punctuation.
fn assert_mindmap(lesson: &SeedLesson) {
    let title = &lesson.title;
    let root = Regex::new(r"^  root\(\([A-Za-z0-9 -]+\)\)$").unwrap();
    let node = Regex::new(r"^ {4,}[A-Za-z0-9][A-Za-z0-9 -]*$").unwrap();
    let (_, rest) = text(lesson).split_once("```mermaid").unwrap();
    let (map, _) = rest.split_once("```").unwrap();
    let lines: Vec<_> = map.trim_matches('\n').split('\n').collect();
    assert_eq!(lines[0], "mindmap", "{title}");
    assert!(root.is_match(lines[1]), "{title}: {}", lines[1]);
    for line in &lines[2..] {
        assert!(node.is_match(line), "{title}: {line}");
    }
}

fn assert_videos(course: &SeedCourse, count: usize) {
    let videos = of_type(course, Video);
    assert_eq!(videos.len(), count, "{}", course.slug);
    let mut addresses = HashSet::new();
    for video in videos {
        let url = video.content_url.as_deref().unwrap();
        assert!(url.starts_with("https://www.youtube.com/watch?v="), "{url}");
        assert!(addresses.insert(url), "{url} is repeated");
        mentions(
            &video.title,
            text(video),
            &["## Summary", "## Main ideas", "## Mindmap"],
        );
        assert_mindmap(video);
    }
}

/// Loading already refuses repeated titles, unknown levels and types, missing files, and
/// quizzes without exactly one right answer to each question.
#[test]
fn the_courses_are_the_expected_ones() {
    let actual: BTreeSet<_> = CONTENT.courses.iter().map(|c| c.slug.as_str()).collect();
    let expected: BTreeSet<_> = include_str!("data/course_slugs.txt").lines().collect();
    assert_eq!(actual, expected);
    assert_eq!(CONTENT.courses.len(), 586);
    for course in &CONTENT.courses {
        assert!(!course.lessons.is_empty(), "{}", course.slug);
        for lesson in &course.lessons {
            let needs_text = matches!(lesson.lesson_type, Text | Code);
            assert!(
                !needs_text || !text(lesson).is_empty(),
                "{}/{}",
                course.slug,
                lesson.title
            );
        }
    }
}

/// The pattern newer courses follow: a welcome and eight illustrated lessons, each with a quiz.
/// Listed with the fence of their code examples, and the least number of lessons with one.
#[test]
fn courses_of_the_house_pattern() {
    let mut courses = vec![
        ("react-basics", "```jsx", 8),
        ("svelte-basics", "```svelte", 8),
        ("pytorch-basics", "```python", 8),
        ("tensorflow-basics", "```python", 8),
        ("gpu-programming-cuda-opencl", "```c", 6),
        ("devops-fundamentals", "```", 6),
    ];
    let engineering = include_str!("data/engineering_courses.txt").lines();
    courses.extend(engineering.map(|slug| (slug, "```", 6)));
    assert_eq!(courses.len(), 6 + 18 + 18 + 18 + 16);

    for (slug, fence, examples) in courses {
        let course = course(slug);
        assert_eq!(course.lessons.len(), 19, "{slug}");
        assert_quizzed(course);
        assert_eq!(course.lessons[18].title, "Check your knowledge", "{slug}");
        let texts = of_type(course, Text);
        assert_eq!(texts.len(), 9, "{slug}");
        let taught = &texts[1..];
        for lesson in taught {
            assert!(
                text(lesson).contains("```mermaid"),
                "{slug}/{}",
                lesson.title
            );
        }
        let has_code = |l: &&&SeedLesson| text(l).replace("```mermaid", "").contains(fence);
        assert!(taught.iter().filter(has_code).count() >= examples, "{slug}");
    }
}

#[test]
fn courses_built_on_videos() {
    for (slug, lessons, videos) in [
        ("startups-in-the-age-of-ai", 73, 29),
        ("selling-software-in-the-age-of-ai", 13, 1),
        ("fine-tuning-llms", 27, 5),
        ("system-design-interview", 21, 1),
    ] {
        let course = course(slug);
        assert_eq!(course.lessons.len(), lessons, "{slug}");
        assert_quizzed(course);
        assert_eq!(
            course.lessons[lessons - 1].title,
            "Check your knowledge",
            "{slug}"
        );
        assert_videos(course, videos);
    }
    for (slug, texts) in [("fine-tuning-llms", 8), ("system-design-interview", 9)] {
        let lessons = of_type(course(slug), Text);
        assert_eq!(lessons.len(), texts, "{slug}");
        assert!(
            lessons[1..].iter().all(|l| text(l).contains("```mermaid")),
            "{slug}"
        );
    }
    let startups = &course("startups-in-the-age-of-ai").lessons;
    for pair in startups
        .windows(2)
        .filter(|pair| pair[0].lesson_type == Video)
    {
        assert_eq!(pair[1].title, format!("Quiz: {}", pair[0].title));
    }
    let selling = course("selling-software-in-the-age-of-ai");
    let talk = of_type(selling, Video)[0].content_url.as_deref();
    assert_eq!(talk, Some("https://www.youtube.com/watch?v=yhGzXULZkEw"));
    assert!(of_type(selling, Text).len() >= 5);
}

struct Track {
    prefix: &'static str,
    types: &'static [LessonType],
    /// In the text of every course.
    each: &'static [&'static str],
    /// Somewhere in the track.
    any: &'static [&'static str],
    /// Least number of plots in each course, and in the track.
    plots: (usize, usize),
}

const MATLAB: &[&str] = &["```matlab", "```python"];

/// With code to run.
const fn lab(prefix: &'static str, each: &'static [&'static str]) -> Track {
    Track {
        prefix,
        types: &[Text, Code],
        each,
        any: &[],
        plots: (3, 9),
    }
}

const fn reading(
    prefix: &'static str,
    each: &'static [&'static str],
    any: &'static [&'static str],
) -> Track {
    Track {
        prefix,
        types: &[Text],
        each,
        any,
        plots: (0, 0),
    }
}

const TRACKS: &[Track] = &[
    Track {
        plots: (0, 10),
        ..lab("signals", MATLAB)
    },
    Track {
        any: &[
            "PID",
            "root locus",
            "Bode",
            "state-space",
            "LQR",
            "Kalman",
            "Model Predictive Control",
            "Active Disturbance Rejection",
            "Extended State Observer",
            "Watt",
        ],
        plots: (0, 6),
        ..lab("control", MATLAB)
    },
    Track {
        any: &[
            "quality assurance",
            "maintenance",
            "ISO/IEC 25010",
            "CMMI",
            "MPS.BR",
            "PDCA",
        ],
        plots: (0, 3),
        ..lab("software-quality", &[])
    },
    Track {
        any: &[
            "decomposition",
            "algorithm",
            "if",
            "for",
            "while",
            "flowchart",
        ],
        plots: (0, 2),
        ..lab("computational-thinking", &[])
    },
    Track {
        any: &[
            "Ohm",
            "Kirchhoff",
            "Thevenin",
            "capacitor",
            "impedance",
            "resonance",
            "filter",
            "diode",
            "transistor",
            "JFET",
            "MOSFET",
            "Q-point",
            "load line",
            "operational amplifier",
            "oscillator",
            "Barkhausen",
            "buck",
        ],
        plots: (0, 8),
        ..lab("electronics", MATLAB)
    },
    Track {
        any: &[
            "PWM",
            "buck",
            "boost",
            "thyristor",
            "synchronous rectification",
            "flyback",
            "resonant",
            "inverter",
            "field-oriented",
            "SiC",
            "GaN",
        ],
        plots: (0, 8),
        ..lab("power-electronics", MATLAB)
    },
    lab("embedded", &["```c", "```python"]),
    lab("electromagnetics", MATLAB),
    lab("rf-comms", MATLAB),
    lab("sensors", MATLAB),
    lab("pcb", MATLAB),
    lab("semiconductor", MATLAB),
    lab("vlsi", &["```systemverilog", "```python"]),
    lab("dsp", MATLAB),
    lab("machines", MATLAB),
    lab("comparch", &["```c", "```python"]),
    lab("analog-ic", &["```spice", "```python"]),
    lab("photonics", MATLAB),
    lab("battery", MATLAB),
    lab("digital-comms", MATLAB),
    lab("microwave", MATLAB),
    lab("fpga", &["```systemverilog", "```python"]),
    lab("power-systems", MATLAB),
    Track {
        plots: (3, 9),
        ..reading(
            "prob-stats-python",
            &["```python", "```mermaid"],
            &["numpy", "scipy", "pandas"],
        )
    },
    Track {
        plots: (0, 4),
        ..reading(
            "digital-logic",
            &["```systemverilog", "```vhdl", "cocotb"],
            &[
                "always_ff",
                "std_logic",
                "finite state machine",
                "metastab",
                "@cocotb.test",
            ],
        )
    },
    reading("sysverilog", &["```systemverilog", "```mermaid"], &[]),
    reading(
        "software-architecture",
        &["```mermaid"],
        &[
            "classDiagram",
            "sequenceDiagram",
            "MVC",
            "MVVM",
            "Hexagonal",
            "SOLID",
        ],
    ),
    reading("django", &["```python", "```mermaid"], &[]),
    reading("rails", &["```ruby", "```mermaid"], &[]),
    reading("technical-english", &["[[keep]]"], &[]),
    reading("english-br", &["[[keep]]", "```mermaid"], &[]),
    reading("docker", &[], &[]),
    reading("kubernetes", &[], &[]),
    reading("terraform", &[], &[]),
    reading("ansible", &[], &[]),
    reading("linux", &[], &[]),
    reading("csharp", &[], &[]),
];

/// Tracks go from beginner to advanced, with a quiz to every lesson.
#[test]
fn tracks_teach_their_subject_at_three_levels() {
    for expected in TRACKS {
        let (prefix, courses) = (expected.prefix, track(expected.prefix));
        let levels = courses.map(|course| course.level.as_str());
        assert_eq!(levels, ["Beginner", "Intermediate", "Advanced"], "{prefix}");
        for course in courses {
            let slug = &course.slug;
            assert!(is_made_of(course, expected.types), "{slug}");
            assert_quizzed(course);
            mentions(slug, &body(course), expected.each);
            assert!(plots(course) >= expected.plots.0, "{slug}");
        }
        let total: usize = courses.map(plots).iter().sum();
        assert!(total >= expected.plots.1, "{prefix}: {total} plots");
        mentions(prefix, &courses.map(body).join("\n"), expected.any);
    }
}

#[test]
fn electrical_engineering_is_rich_in_plots() {
    let tiers: [(&[&str], usize); 3] = [
        (&["embedded", "electromagnetics", "rf-comms", "sensors"], 60),
        (&["pcb", "semiconductor", "vlsi", "dsp", "machines"], 75),
        (
            &[
                "comparch",
                "analog-ic",
                "photonics",
                "battery",
                "digital-comms",
                "microwave",
                "fpga",
                "power-systems",
            ],
            120,
        ),
    ];
    for (prefixes, least) in tiers {
        let courses = prefixes.iter().flat_map(|prefix| track(prefix));
        assert!(courses.map(plots).sum::<usize>() >= least, "{prefixes:?}");
    }
}

#[test]
fn some_tracks_have_more_diagrams_and_labs() {
    for prefix in ["software-quality", "computational-thinking"] {
        assert!(
            track(prefix).map(diagrams).iter().sum::<usize>() >= 6,
            "{prefix}"
        );
    }
    let mut thinking = track("computational-thinking").into_iter();
    assert!(thinking.all(|course| of_type(course, Code).len() >= 3));
    let mut architecture = track("software-architecture").into_iter();
    assert!(architecture.all(|course| diagrams(course) >= 5));
    for prefix in [
        "software-architecture",
        "prob-stats-python",
        "django",
        "rails",
    ] {
        assert!(
            track(prefix).iter().all(|c| of_type(c, Text).len() == 6),
            "{prefix}"
        );
    }
}

/// `[[keep]]` marks words that translations leave alone, which only language courses need.
#[test]
fn only_language_courses_keep_words_untranslated() {
    let nested = Regex::new(r"\[\[keep\]\][^\[]*\[\[keep\]\]").unwrap();
    for course in ["technical-english", "english-br"]
        .into_iter()
        .flat_map(track)
    {
        let body = body(course);
        let (opened, closed) = (body.matches("[[keep]]"), body.matches("[[/keep]]"));
        assert_eq!(opened.count(), closed.count(), "{}", course.slug);
        assert!(!nested.is_match(&body), "{}", course.slug);
    }
    let basics = body(course("english-br-basics"));
    mentions(
        "english-br-basics",
        &basics,
        &["empurrar", "puxar", "biblioteca", "falso"],
    );

    let technical = [
        "software-architecture",
        "prob-stats-python",
        "django",
        "rails",
    ];
    let technical = technical.into_iter().flat_map(track);
    for course in technical.chain([course("algorithms-logic-computing")]) {
        assert!(!body(course).contains("[[keep]]"), "{}", course.slug);
    }
}

#[test]
fn programming_languages_and_databases() {
    let names = [
        "c",
        "cpp",
        "swift",
        "go",
        "rust",
        "javascript",
        "typescript",
        "sql",
    ];
    let slugs = names
        .iter()
        .flat_map(|name| [format!("{name}-basics"), format!("{name}-intermediate")]);
    for slug in slugs.chain(["mongodb".to_owned(), "postgresql".to_owned()]) {
        let course = course(&slug);
        assert!(is_made_of(course, &[Text]), "{slug}");
        assert!(!of_type(course, Quiz).is_empty(), "{slug}");
        assert_ne!(course.level.as_str(), "Advanced", "{slug}");
    }
}

/// What each course was commissioned to cover, in its titles and in its text.
#[test]
fn commissioned_topics() {
    type Topics = &'static [&'static str];
    let courses: [(&str, Topics, Topics); 12] = [
        (
            "linux-basics",
            &["shell", "permissions", "Processes", "Pipes", "SSH"],
            &[],
        ),
        (
            "linux-intermediate",
            &[],
            &["module_init", "copy_to_user", "file_operations", "kmalloc"],
        ),
        (
            "linux-advanced",
            &[
                "device model",
                "Platform drivers",
                "Block",
                "Network",
                "PCI & USB",
            ],
            &[
                "probe",
                "of_match_table",
                "dma_alloc_coherent",
                "net_device",
                "pci_driver",
            ],
        ),
        (
            "csharp-basics",
            &[],
            &["dotnet new", "Console.WriteLine", "var ", "switch"],
        ),
        (
            "csharp-intermediate",
            &[],
            &["record", "async", "await", ".Where(", "interface"],
        ),
        (
            "csharp-advanced",
            &[
                "Dependency injection",
                "REST API",
                "Entity Framework",
                "Testing",
            ],
            &[
                "AddScoped",
                "WebApplication.CreateBuilder",
                "DbContext",
                "[Fact]",
            ],
        ),
        (
            "physics-quadrotor-dynamics",
            &["Newton", "Lagrangian", "Hamiltonian", "Simulate"],
            &[],
        ),
        (
            "algorithms-logic-computing",
            &[],
            &[
                "Entscheidungsproblem",
                "Halting Problem",
                "Turing machine",
                "Rice's theorem",
                "Busy Beaver",
                "undecidable",
            ],
        ),
        (
            "blockchain-basics",
            &[
                "blockchain",
                "Hashing",
                "Proof of Work",
                "Mine a block",
                "Bitcoin",
            ],
            &[],
        ),
        (
            "blockchain-beyond-basics",
            &[
                "Bitcoin Script",
                "Consensus",
                "Cold wallets",
                "Ethereum",
                "Solidity",
            ],
            &[],
        ),
        (
            "matlab-basics",
            &["Welcome to MATLAB", "Run your first script"],
            &["Command Window", "trace"],
        ),
        (
            "python-course",
            &["Welcome to Python", "Run your first Python script"],
            &["scores"],
        ),
    ];
    for (slug, in_titles, in_text) in courses {
        mentions(slug, &titles(course(slug)), in_titles);
        mentions(slug, &body(course(slug)), in_text);
    }
    for (slug, level) in [
        ("physics-basics", "Beginner"),
        ("physics-intermediate", "Intermediate"),
        ("physics-quadrotor-dynamics", "Advanced"),
        ("algorithms-logic-computing", "Beginner"),
    ] {
        assert_eq!(course(slug).level.as_str(), level, "{slug}");
    }
    let computing = course("algorithms-logic-computing");
    assert!(is_made_of(computing, &[Text]) && diagrams(computing) >= 5);
    assert_quizzed(computing);
    for slug in ["matlab-basics", "python-course"] {
        let lessons = &course(slug).lessons;
        let control = lessons
            .iter()
            .find(|l| l.title.starts_with("Control flow"))
            .unwrap();
        let expected = ["if", "for", "while", "break", "continue", "```mermaid"];
        mentions(slug, text(control), &expected);
    }
}

/// The site runs code lessons in a sandbox that has few modules.
#[test]
fn runnable_lessons_stay_within_the_sandbox() {
    let courses: [(&str, &[&str], &str); 3] = [
        ("physics-quadrotor-dynamics", &[], "import"),
        ("blockchain-basics", &["toy_hash", "nonce"], "hashlib"),
        ("blockchain-beyond-basics", &["stack"], "import"),
    ];
    for (slug, needed, forbidden) in courses {
        let code = text(of_type(course(slug), Code)[0]);
        mentions(slug, code, needed);
        assert!(!code.contains(forbidden), "{slug}: {forbidden}");
    }
}

#[test]
fn courses_fall_into_their_categories() {
    let category = |slug| category_for(&CONTENT.category_rules, slug);
    let expected: [(&str, &[&str]); 7] = [
        (
            "computer-architecture",
            &["comparch-basics", "sysverilog-advanced"],
        ),
        (
            "foundations",
            &[
                "python-course",
                "computational-thinking-advanced",
                "technical-english-basics",
                "english-br-basics",
                "algorithms-logic-computing",
            ],
        ),
        ("languages", &["c-basics"]),
        ("ai-machine-learning", &["ml-transformers"]),
        ("web-development", &["django-basics", "rails-advanced"]),
        (
            "software-engineering",
            &["software-quality-basics", "software-architecture-basics"],
        ),
        (
            "mathematics",
            &["prob-stats-python-basics", "stochastic-processes-basics"],
        ),
    ];
    for (name, slugs) in expected {
        for slug in slugs {
            assert_eq!(category(slug), Some(name), "{slug}");
        }
    }
    for slug in [
        "fpga-intermediate",
        "circuit-analysis-basics",
        "filter-design-advanced",
        "data-converters-intermediate",
        "rfic-basics",
        "coding-theory-advanced",
        "wireless-comms-basics",
        "radar-intermediate",
        "audio-processing-basics",
        "adaptive-dsp-advanced",
        "advanced-control-basics",
        "electric-drives-intermediate",
        "high-voltage-advanced",
        "power-protection-basics",
        "smart-grid-intermediate",
        "renewable-ev-advanced",
    ] {
        assert_eq!(category(slug), Some("electronic-engineering"), "{slug}");
    }
    // Shown under "Other" until an editor files them.
    assert_eq!(category("csharp-basics"), None);
    assert_eq!(category("linux-basics"), None);
}

#[test]
fn categories_follow_their_parents_and_rules_name_known_ones() {
    let mut known = HashSet::new();
    for category in &CONTENT.categories {
        let parent = category.parent.as_deref();
        assert!(
            parent.is_none_or(|slug| known.contains(slug)),
            "{}",
            category.slug
        );
        known.insert(category.slug.as_str());
    }
    let mut rules = CONTENT.category_rules.iter();
    assert!(rules.all(|rule| known.contains(rule.category.as_str())));
}
