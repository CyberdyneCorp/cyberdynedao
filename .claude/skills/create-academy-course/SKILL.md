---
name: create-academy-course
description: Author a new Cyberdyne Academy course end-to-end — version-controlled content files following the house lesson pattern (direct explanation + mermaid diagram + checkpoint quiz per lesson, comprehensive final quiz), wire it into a learning track, ship it, and translate it to pt-BR / es / fr. Use when the user asks to "create a course", "add a course to a learning track/path", "author academy content", or "turn this video/playlist/topic into a course".
---

# Create an Academy Course

Creates a course as **version-controlled seed content** (the source of truth), registers it, ships it through PR → auto-deploy, wires it into a learning track, and translates it. Everything below reflects how the live system actually behaves — follow it in order.

## Architecture (30 seconds)

- **Courses** live as data files: `backend-rs/content/courses/<slug>/` holds `course.toml` (metadata, lesson order, quizzes) and one Markdown file per lesson body. `backend-rs/content/courses.toml` lists the slugs in seed order. Every deploy applies them idempotently (`SEED_ACADEMY_ON_BOOT=true`) via title-matched, non-destructive reconciliation.
- **Learning tracks** (`learning_paths`) contain **modules**; a module bundles courses via `courseSlugs`. Tracks/modules are authored **live via the admin API** (never seed data) by `cyberdyne-server apply-track` from a file in `backend-rs/content/tracks/`.
- **Translations** are DB rows produced by an in-app LLM job — never hand-written into seeds. Supported: `en` (source), `pt-BR`, `es`, `fr`.

## Step 1 — Author the content files

Copy `templates/course.toml` (in this skill directory) to `backend-rs/content/courses/<slug>/course.toml`, fill it in, and write each `body` it names as a Markdown file beside it (`NN-<title-in-kebab-case>.md`, NN = position of the lesson, from 00).

**The house course pattern** (enforced by tests):

1. `Welcome` text lesson → its checkpoint quiz
2. Optional part/section intro text lessons → each followed by its checkpoint quiz
3. Content lessons, each **immediately followed** by a `quiz` lesson titled `Quiz: <lesson title>`:
   - **text** lesson: easy, direct explanation in markdown — short paragraphs, bold key concepts, one ` ```mermaid ` diagram illustrating the lesson's structure or flow
   - **video** lesson: `type = "video"` with `content_url` and `body` — the body renders **below the player** and must carry `## Summary` (complete prose, grounded ONLY in the video content), `## Main ideas` (bold-keyed bullets), `## Mindmap` (mermaid mindmap). Get transcripts with the `youtube-playlist` skill (`youtube_cc.py`)
4. Final `quiz` lesson `Check your knowledge` — 8–12 questions spanning the whole course. It must be the **last** lesson.

**Hard rules (violating these breaks production):**

- Every quiz has 1-15 questions, each with 2-6 options and **exactly one** `correct = true`. One bad file **stops the whole seed**, so no course is updated. The content tests load every file and catch this; keep them passing.
- **Lesson titles are reconciliation keys.** Renaming a shipped title creates a duplicate lesson; removing one leaves an orphan live (delete it via `DELETE /api/v1/admin/courses/{slug}/lessons/{id}` after deploy). Pick titles once.
- Avoid en dashes (`–`) and curly quotes in new content. Use `-` and straight quotes; em dash `—` is fine. Nothing checks this.
- Mermaid must follow the constrained grammar or it renders as an error box:
  - `mindmap`: header line `mindmap`, then `  root((Short Title))`, branches at 4 spaces, leaves at 6; every node ≤5 words, ASCII letters/digits/spaces/hyphens ONLY (no punctuation)
  - `graph`/`flowchart`: always quote labels `A["Label"]`, no `<br/>`, no `()&%;#` inside labels, ASCII node IDs
- `text`/`code` lessons require a non-empty body; `video` requires `content_url` (body optional).
- Levels: `Beginner` | `Intermediate` | `Advanced`. Slug: kebab-case, stable forever.

## Step 2 — Register + update tests

1. `backend-rs/content/courses.toml`: append the slug.
2. `backend-rs/content/categories.toml`: if no rule matches the slug, add it to a rule, or the course has no category.
3. `backend-rs/crates/adapters/tests/`:
   - `data/course_slugs.txt`: add the slug
   - `academy_content.rs`: bump the number of courses in `the_courses_are_the_expected_ones`
   - guard the shape: list the course in `courses_of_the_house_pattern` (19 lessons: a welcome and eight lessons, each with a quiz, and the final quiz) and bump its count, or in `courses_built_on_videos` with its number of lessons and videos

## Step 3 — Track file

Copy `templates/add-course-to-track.toml` to `backend-rs/content/tracks/add-<course>.toml`. `apply-track` is idempotent and:

1. creates the module bundling the course (exists → kept)
2. appends the module to the track named by `extends` (skipped if present), keeping the live order
3. upserts the **hand-authored module translations for pt-BR, es and fr** (module title/description only — course content is translated by the job in Step 5)

The test `every_track_file_is_valid` covers new files by itself: known levels, bundled courses that exist, and no module in two files.

Existing track slugs: `computer-engineering`, `mechanical-foundations`, `mechatronics-robotics`, `generative-design-ai`, `life-sciences-foundations`, `bioinformatics-omics`, `drug-design-ai` (list live ones with `GET /api/v1/learning/paths`).

## Step 4 — Quality gate + ship

```bash
cd backend-rs
cargo test -p cyberdyne-adapters --test academy_content
cargo test -p cyberdyne-server tracks
```

Branch → commit → PR (descriptive body, no AI mentions) → wait for the Quality gate check → squash-merge. **Merging to main auto-deploys on Coolify** and the boot seed provisions + publishes the course. Watch the deploy: `GET $COOLIFY_CYBERDYNE_URL/api/v1/deployments` (see the `coolify-dao-deploy-api` memory; the coolify skill's `deploy` subcommand is stale — trigger manually with `GET /api/v1/deploy?uuid=<app-uuid>` if no auto-deploy appears).

## Step 5 — Live apply (needs admin auth)

Admin endpoints need a user token with editor/admin. No credentials are stored anywhere — ask the user (a test editor account may be noted in the `academy-admin-live-apply-auth` memory; try it first).

```bash
# 1. wire the track (module + path membership + module translations)
ACADEMY_EMAIL=... ACADEMY_PASSWORD=... ACADEMY_INSECURE_TLS=1 \
  cargo run -p cyberdyne-server -- apply-track content/tracks/add-<course>.toml   # from backend-rs/

# 2. translate the course content (durable in-app job, one call per language)
for lang in pt-BR es fr; do
  curl -sk -X POST "https://dao.backend.coolify.cyberdynecorp.ai/api/v1/admin/courses/<slug>/translations/$lang" \
    -H "Authorization: Bearer $TOKEN"    # → 202 {"status":"started"}
done

# 3. poll until done (job statuses: running → done | failed)
curl -sk ".../api/v1/admin/courses/<slug>/translations" -H "Authorization: Bearer $TOKEN"
```

The translator is markdown-aware and preserves fenced code blocks, so mermaid diagrams survive translation intact. Jobs are incremental (source-hash keyed): re-running after content edits only translates what changed.

## Step 6 — Verify live

```bash
# course published with the right structure (auth => full bodies; anonymous only gets the first lesson)
curl -sk "https://dao.backend.coolify.cyberdynecorp.ai/api/v1/courses/<slug>" -H "Authorization: Bearer $TOKEN"
# track membership
curl -sk "https://dao.backend.coolify.cyberdynecorp.ai/api/v1/learning/paths" | jq '.[] | select(.slug=="<track>") | .moduleSlugs'
# translated titles
curl -sk "https://dao.backend.coolify.cyberdynecorp.ai/api/v1/courses/<slug>?lang=pt-BR" -H "Authorization: Bearer $TOKEN"
```

Check ordering (every content lesson followed by its quiz, final quiz last), video `contentUrl`s, and that translated bodies keep `##` sections and ` ```mermaid ` blocks.

## Hosts & auth reference

| What | Where |
| --- | --- |
| Courses/learning API | `https://dao.backend.coolify.cyberdynecorp.ai` (NOT `api.backend...`) |
| Auth login | `POST https://auth.backend.coolify.cyberdynecorp.ai/api/v1/auth/login` `{email,password}` → `access_token` |
| TLS | self-signed for some trust stores → `ACADEMY_INSECURE_TLS=1` / `curl -k` |
| `apply-track` env | `ACADEMY_TOKEN` or `ACADEMY_EMAIL`+`ACADEMY_PASSWORD`; `ACADEMY_API_BASE`, `ACADEMY_AUTH_BASE` |

## Scaling content authoring

For large courses (10+ lessons from transcripts/sources), fan out subagents — one per batch of lessons — each writing an isolated JSON fragment to the scratchpad (`{"<key>": {"body_md": …, "questions": [...]}}`), then assemble the content files deterministically yourself and validate every fragment (sections present, mermaid grammar regexes, exactly-one-correct-option) before generating. Never let agents touch shared files or the repo.
