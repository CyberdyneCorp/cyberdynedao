//! Everything outside the assistants, in memory. Fields hold what the ports answer; `log`
//! holds what they were asked.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cyberdyne_application::agent_chat::{AgentServices, AgentTools};
use cyberdyne_application::ai_chat::attachments::Ingestor;
use cyberdyne_application::ai_chat::tooling::Toolset;
use cyberdyne_application::ai_chat::tools::{Treasury, TutorServices, TutorTools};
use cyberdyne_application::ai_chat::turn::Assistant;
use cyberdyne_application::recommendations::RecommendationsCache;
use cyberdyne_application::sources::Sources;
use cyberdyne_domain::access::{AccessError, AccessReader, WalletAccess};
use cyberdyne_domain::ai_chat::attachments::*;
use cyberdyne_domain::ai_chat::llm::*;
use cyberdyne_domain::ai_chat::toolbox::*;
use cyberdyne_domain::ai_chat::{ChatError, ChatMessage, ChatRepository, ChatSession, MessageKey};
use cyberdyne_domain::analytics::LearnerCounts;
use cyberdyne_domain::auth_identity::UserProfile;
use cyberdyne_domain::blog::{Post, PostDraft};
use cyberdyne_domain::code_execution::*;
use cyberdyne_domain::content::Project;
use cyberdyne_domain::course_demand::CourseRequest;
use cyberdyne_domain::course_finder::{CatalogEntry, CatalogTexts};
use cyberdyne_domain::courses::{
    Completion, Course, CourseDraft, CourseLevel, CourseOutline, CourseProgress, CourseSummary,
    Lesson, LessonDraft, LessonName, LessonProgress, LessonType, StartedCourse,
};
use cyberdyne_domain::dao_treasury::{ChainReader, TokenBalance, TreasuryError, TreasurySnapshot};
use cyberdyne_domain::leads::Ask;
use cyberdyne_domain::learning::{
    Certificate, Enrollment, LearningModule, LearningPath, ModuleProgress,
};
use cyberdyne_domain::lesson_notes::{LessonNote, LessonNoteDraft, LessonNotePage};
use cyberdyne_domain::marketplace::{Product, ProductStatus, ProductType};
use cyberdyne_domain::meetings::{MeetingDetail, MeetingSummary, Meetings, MeetingsError};
use cyberdyne_domain::notebook::{Flashcard, Note};
use cyberdyne_domain::quizzes::{OptionDraft, QuestionDraft, Quiz, QuizDraft};
use cyberdyne_domain::recommendations::{Candidate, Level, Situation, SituationReader};
use cyberdyne_domain::storage::StorageError;
use cyberdyne_domain::websearch::{SearchError, SearchResponse, SearchResult, WebSearch};
use cyberdyne_domain::youtube::{Playlist, VideoTranscript, YouTubeContent, YouTubeError};
use futures_core::stream::BoxStream;
use futures_util::{StreamExt, stream};
use rust_decimal::dec;
use serde_json::{Value, json};
use uuid::Uuid;

pub const USER: Uuid = Uuid::from_u128(1);
pub const LESSON: Uuid = Uuid::from_u128(0xaa);

fn mcp_servers() -> LearningModule {
    LearningModule {
        slug: "mcp-servers".to_owned(),
        title: "MCP Servers".to_owned(),
        category: "Development".to_owned(),
        description: "MCP backends".to_owned(),
        level: "Intermediate".to_owned(),
        duration: "1h 15min".to_owned(),
        icon: String::new(),
        topics: vec!["MCP".to_owned(), "FastMCP".to_owned()],
        course_slugs: Vec::new(),
    }
}

fn cyberdyne_stack() -> LearningPath {
    LearningPath {
        slug: "cyberdyne-stack".to_owned(),
        title: "Build Like Cyberdyne".to_owned(),
        description: "Hexagonal cores + MCP.".to_owned(),
        module_slugs: vec!["mcp-servers".to_owned()],
        estimated_time: "10w".to_owned(),
        icon: String::new(),
    }
}

#[derive(Default)]
pub struct World {
    pub sessions: Mutex<Vec<ChatSession>>,
    pub messages: Mutex<Vec<ChatMessage>>,
    pub replies: Mutex<VecDeque<Result<LlmResponse, ProviderError>>>,
    /// The provider's own output in each request.
    pub given_back: Mutex<Vec<Value>>,
    pub prompts: Mutex<Vec<String>>,
    pub files: Vec<StoredFile>,
    pub sight: &'static str,
    pub courses: Vec<Course>,
    pub enrollments: Vec<Enrollment>,
    pub modules: Vec<ModuleProgress>,
    pub finished_lessons: Vec<Uuid>,
    pub counts: LearnerCounts,
    pub notes: Vec<LessonNote>,
    pub notebook: Vec<(Note, Vec<Flashcard>)>,
    pub handoffs: Mutex<Vec<Ask>>,
    pub matlab: MatlabRun,
    pub python: PythonRun,
    pub animation: ManimRender,
    pub access: Option<WalletAccess>,
    pub search: Option<SearchError>,
    pub youtube: Option<YouTubeError>,
    pub transcript: String,
    pub videos: Vec<cyberdyne_domain::youtube::PlaylistVideo>,
    pub texts: Vec<CatalogEntry>,
    pub log: Mutex<Vec<String>>,
}

impl World {
    pub fn scripted(replies: impl IntoIterator<Item = LlmResponse>) -> Self {
        Self {
            replies: Mutex::new(replies.into_iter().map(Ok).collect()),
            ..Self::default()
        }
    }

    pub fn note(&self, entry: impl Into<String>) {
        self.log.lock().unwrap().push(entry.into());
    }

    /// What was asked since the last call.
    pub fn asked(&self) -> Vec<String> {
        std::mem::take(&mut *self.log.lock().unwrap())
    }

    pub fn session(&self) -> Uuid {
        let session = ChatSession::new(Some(USER), Utc::now());
        self.sessions.lock().unwrap().push(session.clone());
        session.id
    }

    fn next(&self, request: LlmRequest<'_>) -> Result<LlmResponse, ProviderError> {
        self.prompts
            .lock()
            .unwrap()
            .push(request.system_prompt.to_owned());
        let given_back = request.messages.iter();
        let given_back = given_back.flat_map(|message| message.provider_output.clone());
        self.given_back.lock().unwrap().push(given_back.collect());
        self.replies.lock().unwrap().pop_front().unwrap()
    }
}

pub fn says(content: &str) -> LlmResponse {
    LlmResponse {
        content: content.to_owned(),
        tokens_in: 7,
        tokens_out: 3,
        model: "fake".to_owned(),
        ..LlmResponse::default()
    }
}

pub fn call(tool: &str, arguments: Value) -> ToolCall {
    ToolCall {
        id: format!("id-{tool}"),
        name: tool.to_owned(),
        arguments_json: arguments.to_string(),
    }
}

pub fn calls(tool: &str, arguments: Value) -> LlmResponse {
    LlmResponse {
        tool_calls: vec![call(tool, arguments)],
        ..says("")
    }
}

pub fn person(email: Option<&str>, wallet: Option<&str>) -> UserProfile {
    UserProfile {
        user_id: USER,
        email: email.map(str::to_owned),
        wallet_address: wallet.map(str::to_owned),
        organization_id: None,
        is_email_verified: true,
        is_admin: false,
    }
}

pub fn sources(world: &Arc<World>) -> Sources {
    Sources {
        web_search: Some(world.clone()),
        youtube: world.clone(),
    }
}

pub fn tutor(world: &Arc<World>, user: Option<UserProfile>) -> TutorTools {
    let services = TutorServices {
        catalog: world.clone(),
        learner: world.clone(),
        handoffs: world.clone(),
        treasury: Treasury {
            chain: world.clone(),
            address: Some("0xabc".to_owned()),
            holders: 7,
        },
        access: world.clone(),
        matlab: world.clone(),
        python: world.clone(),
        meetings: world.clone(),
        documents: world.clone(),
        sources: sources(world),
    };
    TutorTools::new(services, Uuid::from_u128(9), user, Some("token".to_owned()))
}

pub fn agent(world: &Arc<World>) -> AgentTools {
    let services = AgentServices {
        learner: world.clone(),
        situations: world.clone(),
        model: world.clone(),
        recommendations: Arc::new(RecommendationsCache::new(Duration::from_secs(60))),
        sources: sources(world),
    };
    AgentTools::new(services, USER)
}

pub fn assistant<T>(world: &Arc<World>, user: Option<UserProfile>, tools: T) -> Assistant<T> {
    Assistant {
        repository: world.clone(),
        model: world.clone(),
        ingestor: ingestor(world),
        user,
        tools,
    }
}

pub fn ingestor(world: &Arc<World>) -> Ingestor {
    Ingestor {
        files: world.clone(),
        extractor: world.clone(),
        vision: world.clone(),
    }
}

/// Runs one tool and reads its answer.
pub async fn run(tools: &mut dyn Toolset, name: &str, arguments: Value) -> Value {
    serde_json::from_str(&tools.run(&call(name, arguments)).await).unwrap()
}

#[async_trait]
impl ChatRepository for World {
    async fn save_session(&self, session: &ChatSession) -> Result<(), ChatError> {
        self.sessions.lock().unwrap().push(session.clone());
        Ok(())
    }

    async fn get_session(&self, id: Uuid) -> Result<ChatSession, ChatError> {
        let sessions = self.sessions.lock().unwrap();
        let found = sessions.iter().find(|session| session.id == id).cloned();
        found.ok_or(ChatError::SessionNotFound(id))
    }

    async fn append(&self, messages: &[ChatMessage]) -> Result<(), ChatError> {
        self.messages.lock().unwrap().extend_from_slice(messages);
        Ok(())
    }

    async fn list_messages(
        &self,
        session_id: Uuid,
        limit: Option<i64>,
        before: Option<MessageKey>,
    ) -> Result<Vec<ChatMessage>, ChatError> {
        let mut found = self.messages.lock().unwrap().clone();
        found.retain(|m| m.session_id == session_id && before.is_none_or(|key| m.key() < key));
        found.sort_by_key(ChatMessage::key);
        let extra = limit.map_or(0, |limit| found.len().saturating_sub(limit as usize));
        Ok(found.split_off(extra))
    }
}

#[async_trait]
impl ChatModel for World {
    async fn complete(&self, request: LlmRequest<'_>) -> Result<LlmResponse, ProviderError> {
        self.next(request)
    }

    fn stream<'a>(
        &'a self,
        request: LlmRequest<'a>,
    ) -> BoxStream<'a, Result<LlmChunk, ProviderError>> {
        let chunks = match self.next(request) {
            Ok(answer) => {
                let words = answer.content.split_inclusive(' ').map(str::to_owned);
                let mut chunks: Vec<_> = words.map(|word| Ok(LlmChunk::Delta(word))).collect();
                chunks.push(Ok(LlmChunk::Complete(answer)));
                chunks
            }
            Err(error) => vec![Err(error)],
        };
        stream::iter(chunks).boxed()
    }
}

#[async_trait]
impl VisionModel for World {
    async fn describe_image(
        &self,
        image: &[u8],
        content_type: &str,
        _: &str,
    ) -> Result<String, ProviderError> {
        self.note(format!("see {content_type} {}", image.len()));
        Ok(self.sight.to_owned())
    }
}

/// Counts words by hash, so that texts sharing words are similar.
#[async_trait]
impl EmbeddingModel for World {
    async fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f64>>, ProviderError> {
        self.note(format!("embed {}", texts.join("|")));
        let embed = |text: &String| {
            let mut vector = vec![0.0; 512];
            for word in text.to_lowercase().split_whitespace() {
                let slot = word.bytes().fold(7, |h, b| (h * 31 + usize::from(b)) % 512);
                vector[slot] += 1.0;
            }
            vector
        };
        Ok(texts.iter().map(embed).collect())
    }
}

#[async_trait]
impl UploadedFiles for World {
    async fn read(&self, id: Uuid) -> Result<Option<StoredFile>, StorageError> {
        Ok(self.files.iter().find(|f| f.reference.id == id).cloned())
    }
}

#[async_trait]
impl TextExtractor for World {
    async fn extract(&self, data: Vec<u8>, content_type: &str) -> Result<String, ExtractionError> {
        self.note(format!("extract {content_type}"));
        Ok(String::from_utf8(data).unwrap())
    }
}

#[async_trait]
impl DocumentRenderer for World {
    async fn render_pdf(
        &self,
        markdown: String,
        _: Option<String>,
    ) -> Result<Vec<u8>, ExtractionError> {
        Ok(format!("%PDF {markdown}").into_bytes())
    }
}

#[async_trait]
impl CatalogTexts for World {
    async fn entries(&self) -> Result<Vec<CatalogEntry>, StorageError> {
        self.note("catalog texts");
        Ok(self.texts.clone())
    }
}

#[async_trait]
impl CatalogReader for World {
    async fn projects(&self) -> Result<Vec<Project>, StorageError> {
        Ok(vec![Project {
            id: "cyberstac".to_owned(),
            name: "CyberSTAC".to_owned(),
            description: "Geospatial intelligence".to_owned(),
            status: "active".to_owned(),
            icon: String::new(),
            features: Vec::new(),
            extra_features: None,
            palette: String::new(),
            full_width: false,
        }])
    }

    async fn module(&self, slug: &str) -> Result<Option<LearningModule>, StorageError> {
        Ok((slug == "mcp-servers").then(mcp_servers))
    }

    async fn paths(&self) -> Result<Vec<LearningPath>, StorageError> {
        Ok(vec![cyberdyne_stack()])
    }

    async fn product(&self, slug: &str) -> Result<Option<Product>, StorageError> {
        Ok((slug == "train").then(|| Product {
            slug: slug.to_owned(),
            kind: ProductType::Training,
            title: "Course".to_owned(),
            description_md: String::new(),
            price_cents: 29900,
            currency: "USD".to_owned(),
            duration_label: "40h".to_owned(),
            features: vec!["Video".to_owned()],
            category: String::new(),
            subcategory: None,
            image_url: String::new(),
            popular: false,
            status: ProductStatus::Available,
            stripe_price_id: None,
            linked_learning_path_slug: None,
        }))
    }

    async fn courses(
        &self,
        level: Option<CourseLevel>,
    ) -> Result<Vec<CourseSummary>, StorageError> {
        let courses = self.courses.iter();
        let courses = courses.filter(|course| level.is_none_or(|level| course.level == level));
        let summary = |course: &Course| CourseSummary {
            lesson_count: course.lessons.len() as i64,
            course: course.clone(),
        };
        Ok(courses.map(summary).collect())
    }

    async fn course(&self, slug: &str) -> Result<Option<Course>, StorageError> {
        Ok(self.courses.iter().find(|c| c.slug == slug).cloned())
    }

    async fn quiz(&self, lesson_id: Uuid) -> Result<Option<Quiz>, StorageError> {
        let options = ["3", "4"].map(|text| OptionDraft {
            text: text.to_owned(),
            is_correct: text == "4",
        });
        let draft = QuizDraft {
            passing_score: 70,
            questions: vec![QuestionDraft {
                prompt: "2 + 2 = ?".to_owned(),
                explanation: "It is 4, the correct option.".to_owned(),
                options: options.to_vec(),
            }],
        };
        Ok((lesson_id == LESSON).then(|| Quiz::new(lesson_id, draft).unwrap()))
    }

    async fn blog_posts(
        &self,
        _: Option<&str>,
        _: Option<&str>,
    ) -> Result<(Vec<Post>, i64), StorageError> {
        Ok((self.blog_post("hello").await?.into_iter().collect(), 1))
    }

    async fn blog_post(&self, slug: &str) -> Result<Option<Post>, StorageError> {
        let draft = PostDraft {
            title: "Hello".to_owned(),
            body_md: "# Hello".to_owned(),
            excerpt: "x".to_owned(),
            tags: vec!["intro".to_owned()],
            ..PostDraft::default()
        };
        let mut post = Post::new(draft, Utc::now()).unwrap();
        post.publish(Utc::now()).unwrap();
        Ok((slug == "hello").then_some(post))
    }
}

#[async_trait]
impl LearnerRecords for World {
    async fn enroll(
        &self,
        user_id: Uuid,
        path_slug: &str,
    ) -> Result<Option<Enrollment>, StorageError> {
        if path_slug != cyberdyne_stack().slug {
            return Ok(None);
        }
        self.note(format!("enroll {user_id} {path_slug}"));
        Ok(Some(Enrollment::new(user_id, path_slug, Utc::now())))
    }

    async fn enrollments(&self, user_id: Uuid) -> Result<Vec<Enrollment>, StorageError> {
        self.note(format!("enrollments {user_id}"));
        Ok(self.enrollments.clone())
    }

    async fn certificates(&self, _: Uuid) -> Result<Vec<Certificate>, StorageError> {
        Ok(Vec::new())
    }

    async fn module_progress(&self, _: Uuid) -> Result<Vec<ModuleProgress>, StorageError> {
        Ok(self.modules.clone())
    }

    async fn report_progress(
        &self,
        _: Uuid,
        module_slug: &str,
        percent: i32,
    ) -> Result<(), StorageError> {
        self.note(format!("progress {module_slug} {percent}"));
        Ok(())
    }

    async fn path(
        &self,
        path_slug: &str,
    ) -> Result<Option<(LearningPath, Vec<LearningModule>)>, StorageError> {
        let path = cyberdyne_stack();
        Ok((path_slug == path.slug).then(|| (path, vec![mcp_servers()])))
    }

    async fn course_progress(
        &self,
        user_id: Uuid,
        slug: &str,
    ) -> Result<Option<CourseProgress>, StorageError> {
        self.note(format!("progress of {user_id}"));
        let Some(course) = self.courses.iter().find(|course| course.slug == slug) else {
            return Ok(None);
        };
        let name = |lesson: &Lesson| LessonName {
            id: lesson.id,
            title: lesson.title.clone(),
        };
        let outline = CourseOutline {
            id: course.id,
            slug: course.slug.clone(),
            lessons: course.lessons.iter().map(name).collect(),
        };
        let finished = self.finished_lessons.iter();
        let rows: Vec<_> = finished
            .map(|id| LessonProgress::new(USER, course.id, *id, 100, Utc::now()).unwrap())
            .collect();
        Ok(Some(CourseProgress::new(outline, &rows)))
    }

    async fn started_courses(&self, user_id: Uuid) -> Result<Vec<StartedCourse>, StorageError> {
        self.note(format!("started courses {user_id}"));
        let started = self.courses.iter().filter_map(|course| {
            let mut lessons = course.lessons.iter();
            lessons
                .any(|lesson| self.finished_lessons.contains(&lesson.id))
                .then(|| StartedCourse {
                    slug: course.slug.clone(),
                    completion: Completion {
                        total: course.lessons.len() as i64,
                        completed: 1,
                    },
                })
        });
        Ok(started.collect())
    }

    async fn counts(&self, _: Uuid) -> Result<LearnerCounts, StorageError> {
        Ok(self.counts.clone())
    }

    async fn lesson_notes(
        &self,
        user_id: Uuid,
        course_slug: Option<&str>,
    ) -> Result<LessonNotePage, StorageError> {
        self.note(format!("notes {user_id} {course_slug:?}"));
        let mut items = self.notes.clone();
        items.retain(|note| course_slug.is_none_or(|slug| slug == note.course_slug));
        Ok(LessonNotePage {
            items,
            next_cursor: None,
        })
    }

    async fn notebook(
        &self,
        _: Uuid,
        filter: NotebookFilter,
        _: DateTime<Utc>,
    ) -> Result<NotebookPage, StorageError> {
        self.note(format!(
            "notebook {:?} {:?} {}",
            filter.kind, filter.query, filter.due
        ));
        Ok(NotebookPage {
            notes: self.notebook.clone(),
            next_cursor: None,
        })
    }
}

#[async_trait]
impl HandoffDesk for World {
    async fn submit(&self, ask: &Ask) -> Result<(), StorageError> {
        self.handoffs.lock().unwrap().push(ask.clone());
        Ok(())
    }
}

#[async_trait]
impl DemandRegistry for World {
    async fn record(&self, request: &CourseRequest) -> Result<(), StorageError> {
        let (user_id, details) = (request.user_id, &request.details);
        self.note(format!(
            "demand {user_id} {} {}",
            details.source, details.topic
        ));
        Ok(())
    }
}

#[async_trait]
impl AccessReader for World {
    async fn read_access(&self, address: &str) -> Result<WalletAccess, AccessError> {
        self.note(format!("access {address}"));
        let access = self.access.clone();
        Ok(access.unwrap_or_else(|| WalletAccess::none(address)))
    }
}

#[async_trait]
impl ChainReader for World {
    async fn read_snapshot(&self, address: &str) -> Result<TreasurySnapshot, TreasuryError> {
        Ok(TreasurySnapshot {
            treasury_address: address.to_owned(),
            chain_id: 8453,
            snapshot_at: Utc::now(),
            token_balances: vec![TokenBalance {
                symbol: "ETH".to_owned(),
                name: "Ether".to_owned(),
                address: String::new(),
                balance: dec!(0.5),
                usd_value: dec!(1234.5),
                change_24h_pct: dec!(-1.2),
                icon: String::new(),
            }],
            aave_positions: Vec::new(),
            uniswap_positions: Vec::new(),
        })
    }
}

#[async_trait]
impl SituationReader for World {
    async fn situation(&self, user_id: Uuid) -> Result<Situation, StorageError> {
        self.note(format!("situation {user_id}"));
        let candidate = Candidate {
            slug: "dsp".to_owned(),
            title: "DSP".to_owned(),
            level: Level::Beginner,
            is_mandatory: false,
            sort_order: 0,
        };
        Ok(Situation {
            courses: vec![candidate],
            ..Situation::default()
        })
    }
}

#[async_trait]
impl MatlabEngine for World {
    async fn run(&self, input: MatlabSource<'_>) -> Result<MatlabRun, ExecutionError> {
        self.note(format!("repl {} {:?}", input.session_id, input.bearer));
        Ok(self.matlab.clone())
    }

    async fn plot(&self, input: MatlabSource<'_>) -> Result<MatlabRun, ExecutionError> {
        self.note(format!("plot {}", input.session_id));
        Ok(MatlabRun {
            ok: true,
            artifacts: vec!["figure_1.png".to_owned(), "data.mat".to_owned()],
            ..MatlabRun::default()
        })
    }

    async fn check(&self, _: MatlabSource<'_>) -> Result<MatlabCheck, ExecutionError> {
        Ok(MatlabCheck {
            diagnostics: vec![Diagnostic {
                severity: "error".to_owned(),
                message: "bad".to_owned(),
                line: Some(1),
                col: None,
            }],
            ..MatlabCheck::default()
        })
    }

    async fn codegen(
        &self,
        _: MatlabSource<'_>,
        target: &str,
    ) -> Result<MatlabCodegen, ExecutionError> {
        Ok(MatlabCodegen {
            ok: true,
            language: target.to_owned(),
            code: "int main(){}".to_owned(),
            ..MatlabCodegen::default()
        })
    }
}

#[async_trait]
impl PythonSandbox for World {
    async fn create_session(&self, bearer: Option<&str>) -> Result<String, ExecutionError> {
        self.note(format!("session {bearer:?}"));
        Ok("issued".to_owned())
    }

    async fn execute(
        &self,
        code: &str,
        session_id: &str,
        _: Option<&str>,
    ) -> Result<PythonRun, ExecutionError> {
        self.note(format!("execute {session_id} {code}"));
        Ok(PythonRun {
            session_id: session_id.to_owned(),
            ..self.python.clone()
        })
    }

    async fn upload_file(
        &self,
        file: WorkspaceFile,
        session_id: &str,
        _: Option<&str>,
    ) -> Result<String, ExecutionError> {
        let content = String::from_utf8(file.content).unwrap();
        let (name, kind) = (&file.filename, file.content_type);
        self.note(format!("upload {session_id} {name} {kind} {content}"));
        Ok(file.filename)
    }

    async fn render_manim(
        &self,
        scene: ManimScene<'_>,
        session_id: &str,
        _: Option<&str>,
    ) -> Result<ManimRender, ExecutionError> {
        let (name, quality) = (scene.scene, scene.quality);
        self.note(format!("render {session_id} {name} {quality}"));
        Ok(self.animation.clone())
    }
}

#[async_trait]
impl Meetings for World {
    async fn ask(&self, question: &str, bearer: Option<&str>) -> Result<String, MeetingsError> {
        self.note(format!("ask {question} {bearer:?}"));
        Ok("We agreed.".to_owned())
    }

    async fn list(&self, _: Option<&str>) -> Result<Vec<MeetingSummary>, MeetingsError> {
        Ok(vec![MeetingSummary {
            id: "m1".to_owned(),
            headline: "Sync".to_owned(),
            status: "ready".to_owned(),
            created_at: "2026".to_owned(),
        }])
    }

    async fn get(&self, id: &str, _: Option<&str>) -> Result<Option<MeetingDetail>, MeetingsError> {
        Ok((id == "m1").then(|| MeetingDetail {
            id: id.to_owned(),
            headline: "Sync".to_owned(),
            r#abstract: "Short".to_owned(),
            bullets: vec!["a".to_owned()],
            transcript: "Hello all".to_owned(),
            status: "ready".to_owned(),
            created_at: "2026".to_owned(),
            word_count: 2,
            duration_seconds: Some(12.5),
        }))
    }
}

#[async_trait]
impl WebSearch for World {
    async fn search(&self, query: &str, count: i64) -> Result<SearchResponse, SearchError> {
        self.note(format!("search {query} {count}"));
        if let Some(error) = &self.search {
            return Err(error.clone());
        }
        Ok(SearchResponse {
            query: query.to_owned(),
            results: vec![SearchResult {
                position: 1,
                title: "T".to_owned(),
                url: "https://t.example".to_owned(),
                snippet: "S".to_owned(),
                source: "t".to_owned(),
            }],
            answer: Some("A".to_owned()),
        })
    }
}

#[async_trait]
impl YouTubeContent for World {
    async fn fetch_transcript(
        &self,
        video_id: &str,
        language: &str,
    ) -> Result<VideoTranscript, YouTubeError> {
        self.note(format!("transcript {video_id} {language}"));
        if let Some(error) = &self.youtube {
            return Err(error.clone());
        }
        Ok(VideoTranscript {
            video_id: video_id.to_owned(),
            language: language.to_owned(),
            text: self.transcript.clone(),
        })
    }

    async fn fetch_playlist(&self, playlist_id: &str) -> Result<Playlist, YouTubeError> {
        self.note(format!("playlist {playlist_id}"));
        if let Some(error) = &self.youtube {
            return Err(error.clone());
        }
        Ok(Playlist {
            playlist_id: playlist_id.to_owned(),
            title: "PL".to_owned(),
            channel: None,
            videos: self.videos.clone(),
        })
    }
}

pub fn course(slug: &str, level: CourseLevel) -> Course {
    let draft = CourseDraft {
        title: "Intro to MCP".to_owned(),
        description: "MCP basics".to_owned(),
        level,
        slug: Some(slug.to_owned()),
        mandatory: false,
        sort_order: 0,
    };
    let mut course = Course::new(draft, Utc::now()).unwrap();
    let lesson = LessonDraft {
        title: "What is MCP".to_owned(),
        lesson_type: LessonType::Text,
        content_url: None,
        text_body: Some("A protocol.".to_owned()),
        duration: None,
        sort_order: 0,
    };
    let mut lesson = Lesson::new(course.id, lesson, Utc::now()).unwrap();
    lesson.id = LESSON;
    course.lessons.push(lesson);
    course
}

pub fn lesson_note(course_slug: &str, body: &str) -> LessonNote {
    let draft = LessonNoteDraft {
        id: None,
        course_slug: course_slug.to_owned(),
        lesson_id: "l1".to_owned(),
        quote: None,
        body: body.to_owned(),
    };
    LessonNote::new(USER, draft, Utc::now()).unwrap()
}

/// `{"error": reason}`, as tools refuse.
pub fn error(reason: &str) -> Value {
    json!({ "error": reason })
}
