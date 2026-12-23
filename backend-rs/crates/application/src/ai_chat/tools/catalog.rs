//! Tools over content anyone may read.

use cyberdyne_domain::ai_chat::toolbox::ToolFailure;
use cyberdyne_domain::blog::Post;
use cyberdyne_domain::courses::{CourseLevel, CourseSummary};
use cyberdyne_domain::quizzes::Quiz;
use cyberdyne_domain::text::{iso_timestamp, lenient_uuid};
use rust_decimal::Decimal;
use serde_json::{Value, json};

use super::{Treasury, TutorTools};
use crate::ai_chat::tooling::{Arguments, ToolOutcome, refusal};
use crate::dao_treasury;

const NO_SEMANTIC_SEARCH: &str = "Semantic knowledge search is not configured in this environment. \
Use lookup_module / lookup_product / list_projects for exact-slug lookups.";

fn not_found(field: &str, value: &str) -> ToolOutcome {
    Ok(json!({"error": "not_found", field: value}))
}

fn published_at(post: &Post) -> Option<String> {
    post.published_at.as_ref().map(iso_timestamp)
}

/// Decimals are told as floats. Parsing the text rounds correctly, unlike `Decimal::to_f64`.
fn float(value: Decimal) -> Option<f64> {
    value.to_string().parse().ok()
}

fn course_summary(
    CourseSummary {
        course,
        lesson_count,
    }: &CourseSummary,
) -> Value {
    json!({
        "slug": course.slug,
        "title": course.title,
        "level": course.level.as_str(),
        "description": course.description,
        "mandatory": course.mandatory,
        "lesson_count": lesson_count,
    })
}

/// Which options are right is left out, so that the model cannot give them away.
fn quiz_view(quiz: &Quiz) -> Value {
    let questions: Vec<Value> = quiz
        .questions
        .iter()
        .map(|question| {
            let options: Vec<Value> = question
                .options
                .iter()
                .map(|option| json!({"id": option.id, "text": option.text}))
                .collect();
            json!({"id": question.id, "prompt": question.prompt, "options": options})
        })
        .collect();
    json!({
        "lesson_id": quiz.lesson_id,
        "passing_score": quiz.passing_score,
        "questions": questions,
    })
}

impl TutorTools {
    pub(super) async fn catalog_tool(
        &self,
        tool: &str,
        arguments: &Arguments,
    ) -> Option<ToolOutcome> {
        Some(match tool {
            "list_projects" => self.list_projects().await,
            "lookup_module" => self.lookup_module(arguments).await,
            "list_paths" => self.list_paths().await,
            "lookup_product" => self.lookup_product(arguments).await,
            "search_cyberdyne_knowledge" => search_knowledge(arguments),
            "list_blog_posts" => self.list_blog_posts(arguments).await,
            "lookup_blog_post" => self.lookup_blog_post(arguments).await,
            "list_courses" => self.list_courses(arguments).await,
            "get_course" => self.get_course(arguments).await,
            "get_lesson_quiz" => self.get_lesson_quiz(arguments).await,
            "get_dao_treasury" => self.get_dao_treasury().await,
            _ => return None,
        })
    }

    async fn list_projects(&self) -> ToolOutcome {
        let projects = self.services.catalog.projects().await?;
        Ok(projects
            .iter()
            .map(|p| {
                json!({
                    "id": p.id,
                    "name": p.name,
                    "description": p.description,
                    "status": p.status,
                })
            })
            .collect())
    }

    async fn lookup_module(&self, arguments: &Arguments) -> ToolOutcome {
        if let Some(slug) = arguments.get("slug")?.filter(|slug| !slug.is_string()) {
            return Ok(json!({"error": "not_found", "slug": slug}));
        }
        let slug = arguments.text("slug")?;
        let Some(module) = self.services.catalog.module(slug).await? else {
            return not_found("slug", slug);
        };
        Ok(json!({
            "slug": module.slug,
            "title": module.title,
            "category": module.category,
            "level": module.level,
            "duration": module.duration,
            "description": module.description,
            "topics": module.topics,
        }))
    }

    async fn list_paths(&self) -> ToolOutcome {
        let paths = self.services.catalog.paths().await?;
        Ok(paths
            .iter()
            .map(|path| {
                json!({
                    "slug": path.slug,
                    "title": path.title,
                    "description": path.description,
                    "estimated_time": path.estimated_time,
                    "module_slugs": path.module_slugs,
                })
            })
            .collect())
    }

    async fn lookup_product(&self, arguments: &Arguments) -> ToolOutcome {
        let slug = arguments.text("slug")?;
        let Some(product) = self.services.catalog.product(slug).await? else {
            return not_found("slug", slug);
        };
        Ok(json!({
            "slug": product.slug,
            "type": product.kind.as_str(),
            "title": product.title,
            "price_cents": product.price_cents,
            "currency": product.currency,
            "duration_label": product.duration_label,
            "features": product.features,
            "is_purchasable": product.is_purchasable(),
        }))
    }

    async fn list_blog_posts(&self, arguments: &Arguments) -> ToolOutcome {
        let category = arguments.optional_text("category")?;
        let tag = arguments.optional_text("tag")?;
        let (posts, total) = self.services.catalog.blog_posts(category, tag).await?;
        let posts: Vec<Value> = posts
            .iter()
            .map(|post| {
                json!({
                    "slug": post.slug,
                    "title": post.title,
                    "excerpt": post.excerpt,
                    "category": post.category_slug,
                    "tags": post.tags,
                    "published_at": published_at(post),
                })
            })
            .collect();
        Ok(json!({"total": total, "posts": posts}))
    }

    async fn lookup_blog_post(&self, arguments: &Arguments) -> ToolOutcome {
        let slug = arguments.text("slug")?;
        let Some(post) = self.services.catalog.blog_post(slug).await? else {
            return not_found("slug", slug);
        };
        Ok(json!({
            "slug": post.slug,
            "title": post.title,
            "body_md": post.body_md,
            "category": post.category_slug,
            "tags": post.tags,
            "published_at": published_at(&post),
        }))
    }

    async fn list_courses(&self, arguments: &Arguments) -> ToolOutcome {
        let asked = arguments.optional_text("level")?;
        let level = asked.and_then(CourseLevel::parse);
        if asked.is_some() && level.is_none() {
            return Ok(json!({"error": "invalid_level", "level": asked}));
        }
        let courses = self.services.catalog.courses(level).await?;
        Ok(courses.iter().map(course_summary).collect())
    }

    async fn get_course(&self, arguments: &Arguments) -> ToolOutcome {
        let slug = arguments.text("slug")?;
        if slug.trim().is_empty() {
            return refusal("missing_slug");
        }
        let Some(course) = self.services.catalog.course(slug).await? else {
            return not_found("slug", slug);
        };
        let lessons: Vec<Value> = course
            .lessons
            .iter()
            .map(|lesson| {
                json!({
                    "id": lesson.id,
                    "title": lesson.title,
                    "type": lesson.lesson_type.as_str(),
                    "duration": lesson.duration,
                })
            })
            .collect();
        Ok(json!({
            "slug": course.slug,
            "title": course.title,
            "level": course.level.as_str(),
            "description": course.description,
            "lessons": lessons,
        }))
    }

    async fn get_lesson_quiz(&self, arguments: &Arguments) -> ToolOutcome {
        let asked = arguments.loose_text("lesson_id")?;
        let Some(lesson_id) = lenient_uuid(&asked) else {
            return refusal("invalid_lesson_id");
        };
        match self.services.catalog.quiz(lesson_id).await? {
            Some(quiz) => Ok(quiz_view(&quiz)),
            None => not_found("lesson_id", &asked),
        }
    }

    async fn get_dao_treasury(&self) -> ToolOutcome {
        let Treasury {
            chain,
            address,
            holders,
        } = &self.services.treasury;
        let overview = dao_treasury::overview(chain.as_ref(), address.as_deref(), *holders).await;
        let overview = overview.map_err(|error| ToolFailure(error.to_string()))?;
        let treasury = &overview.snapshot;
        let tokens: Vec<Value> = treasury
            .token_balances
            .iter()
            .map(|token| {
                json!({
                    "symbol": token.symbol,
                    "balance": float(token.balance),
                    "usd_value": float(token.usd_value),
                    "change_24h_pct": float(token.change_24h_pct),
                })
            })
            .collect();
        let aave: Vec<Value> = treasury
            .aave_positions
            .iter()
            .map(|position| {
                json!({
                    "symbol": position.symbol,
                    "supply_apy": float(position.supply_apy),
                    "borrow_apy": float(position.borrow_apy),
                    "usd_value_supplied": float(position.usd_value_supplied),
                    "usd_value_borrowed": float(position.usd_value_borrowed),
                })
            })
            .collect();
        let uniswap: Vec<Value> = treasury
            .uniswap_positions
            .iter()
            .map(|position| {
                json!({
                    "pair": format!("{}/{}", position.token0_symbol, position.token1_symbol),
                    "fee_tier_bps": position.fee_tier_bps,
                    "in_range": position.in_range,
                    "usd_value": float(position.usd_value),
                    "uncollected_fees_usd": float(position.uncollected_fees_usd),
                })
            })
            .collect();
        Ok(json!({
            "treasury_address": treasury.treasury_address,
            "chain_id": treasury.chain_id,
            "total_usd_value": float(treasury.total_usd_value()),
            "holders": overview.holders,
            "token_balances": tokens,
            "aave_positions": aave,
            "uniswap_positions": uniswap,
        }))
    }
}

/// No index exists yet; the model is told which tools to use instead.
fn search_knowledge(arguments: &Arguments) -> ToolOutcome {
    if arguments.text("query")?.trim().is_empty() {
        return refusal("empty_query");
    }
    Ok(json!({ "summary": NO_SEMANTIC_SEARCH }))
}
