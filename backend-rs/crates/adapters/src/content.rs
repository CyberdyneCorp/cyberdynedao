//! Reads the version-controlled Academy content: `courses.toml` and `categories.toml`, and per
//! course a `course.toml` beside the Markdown of its lessons.

use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};

use cyberdyne_domain::academy_seed::{
    AcademyContent, CategoryRule, SeedCategory, SeedCourse, SeedLesson, SeedOption, SeedQuestion,
    SeedQuiz, title_key,
};
use cyberdyne_domain::courses::{CourseLevel, LessonType};
use serde::Deserialize;
use serde::de::DeserializeOwned;

/// Names the file, and what is wrong with it.
#[derive(Debug, thiserror::Error)]
#[error("{}: {problem}", path.display())]
pub struct ContentError {
    path: PathBuf,
    problem: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CourseList {
    courses: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CourseFile {
    title: String,
    description: String,
    level: String,
    #[serde(default)]
    lessons: Vec<LessonEntry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LessonEntry {
    title: String,
    r#type: String,
    duration: Option<String>,
    content_url: Option<String>,
    #[serde(default = "default_passing_score")]
    passing_score: i32,
    /// The name of a Markdown file.
    body: Option<String>,
    #[serde(default)]
    quiz: Vec<QuestionEntry>,
}

fn default_passing_score() -> i32 {
    70
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct QuestionEntry {
    prompt: String,
    #[serde(default)]
    explanation: String,
    options: Vec<OptionEntry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OptionEntry {
    text: String,
    #[serde(default)]
    correct: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CategoryFile {
    categories: Vec<CategoryEntry>,
    rules: Vec<RuleEntry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CategoryEntry {
    slug: String,
    name: String,
    icon: String,
    sort_order: i32,
    parent: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RuleEntry {
    category: String,
    #[serde(default)]
    slugs: Vec<String>,
    #[serde(default)]
    prefixes: Vec<String>,
}

pub fn load(root: &Path) -> Result<AcademyContent, ContentError> {
    let list: CourseList = parse(&root.join("courses.toml"))?;
    let folders = list
        .courses
        .into_iter()
        .map(|slug| load_course(&root.join("courses").join(&slug), slug));
    let courses = folders.collect::<Result<_, _>>()?;
    let file: CategoryFile = parse(&root.join("categories.toml"))?;
    Ok(AcademyContent {
        courses,
        categories: file.categories.into_iter().map(category).collect(),
        category_rules: file.rules.into_iter().map(rule).collect(),
    })
}

fn load_course(folder: &Path, slug: String) -> Result<SeedCourse, ContentError> {
    let path = folder.join("course.toml");
    let file: CourseFile = parse(&path)?;
    let level = CourseLevel::parse(&file.level);
    let level = level.ok_or_else(|| wrong(&path, format!("unknown level {:?}", file.level)))?;
    let mut titles = HashSet::new();
    let mut lessons = Vec::with_capacity(file.lessons.len());
    for entry in file.lessons {
        // The title is how a lesson is found again.
        if !titles.insert(title_key(&entry.title)) {
            return Err(wrong(&path, format!("repeated title {:?}", entry.title)));
        }
        lessons.push(lesson(folder, &path, entry)?);
    }
    Ok(SeedCourse {
        slug,
        title: file.title,
        description: file.description,
        level,
        lessons,
    })
}

fn lesson(folder: &Path, path: &Path, entry: LessonEntry) -> Result<SeedLesson, ContentError> {
    let lesson_type = LessonType::parse(&entry.r#type);
    let lesson_type = lesson_type
        .ok_or_else(|| wrong(path, format!("unknown lesson type {:?}", entry.r#type)))?;
    let quiz = SeedQuiz {
        passing_score: entry.passing_score,
        questions: entry.quiz.into_iter().map(question).collect(),
    };
    let has_quiz = lesson_type == LessonType::Quiz && !quiz.questions.is_empty();
    if has_quiz {
        let checked = quiz.validate();
        checked.map_err(|problem| wrong(path, format!("{:?}: {problem}", entry.title)))?;
    }
    let text_body = match entry.body {
        Some(name) => Some(read(&folder.join(name))?),
        None => None,
    };
    Ok(SeedLesson {
        title: entry.title,
        lesson_type,
        text_body,
        content_url: entry.content_url,
        duration: entry.duration,
        quiz: has_quiz.then_some(quiz),
    })
}

fn question(entry: QuestionEntry) -> SeedQuestion {
    let option = |entry: OptionEntry| SeedOption {
        text: entry.text,
        is_correct: entry.correct,
    };
    SeedQuestion {
        prompt: entry.prompt,
        explanation: entry.explanation,
        options: entry.options.into_iter().map(option).collect(),
    }
}

fn category(entry: CategoryEntry) -> SeedCategory {
    SeedCategory {
        slug: entry.slug,
        name: entry.name,
        icon: entry.icon,
        sort_order: entry.sort_order,
        parent: entry.parent,
    }
}

fn rule(entry: RuleEntry) -> CategoryRule {
    CategoryRule {
        category: entry.category,
        slugs: entry.slugs,
        prefixes: entry.prefixes,
    }
}

fn parse<T: DeserializeOwned>(path: &Path) -> Result<T, ContentError> {
    toml::from_str(&read(path)?).map_err(|error| wrong(path, error.to_string()))
}

fn read(path: &Path) -> Result<String, ContentError> {
    std::fs::read_to_string(path).map_err(|error: io::Error| wrong(path, error.to_string()))
}

fn wrong(path: &Path, problem: String) -> ContentError {
    ContentError {
        path: path.to_owned(),
        problem,
    }
}
