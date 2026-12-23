-- Schema and reference rows as left by the Python backend's last Alembic revision (202606260030).
-- Databases already at that revision adopt this migration without running it.
CREATE TABLE public.activity_events (
    id uuid NOT NULL,
    user_id uuid NOT NULL,
    kind character varying(32) NOT NULL,
    ref character varying(128),
    occurred_at timestamp with time zone NOT NULL
);
CREATE TABLE public.ask_events (
    id uuid NOT NULL,
    ask_id uuid NOT NULL,
    kind character varying(32) NOT NULL,
    by_user_id uuid,
    payload json NOT NULL,
    at timestamp with time zone NOT NULL
);
CREATE TABLE public.asks (
    id uuid NOT NULL,
    channel character varying(64) NOT NULL,
    name character varying(128) NOT NULL,
    email character varying(256) NOT NULL,
    body text NOT NULL,
    product_slug character varying(64),
    source_url character varying(512),
    status character varying(32) NOT NULL,
    owner_user_id uuid,
    notes_md text DEFAULT ''::text NOT NULL,
    created_at timestamp with time zone NOT NULL
);
CREATE TABLE public.blog_categories (
    slug character varying(64) NOT NULL,
    name character varying(128) NOT NULL,
    palette character varying(32) DEFAULT 'blue'::character varying NOT NULL
);
CREATE TABLE public.blog_posts (
    id uuid NOT NULL,
    slug character varying(128) NOT NULL,
    title character varying(256) NOT NULL,
    body_md text NOT NULL,
    excerpt text DEFAULT ''::text NOT NULL,
    category_slug character varying(64),
    author_user_id uuid,
    status character varying(16) DEFAULT 'draft'::character varying NOT NULL,
    tags json NOT NULL,
    created_at timestamp with time zone NOT NULL,
    published_at timestamp with time zone,
    updated_at timestamp with time zone
);
CREATE TABLE public.categories (
    id uuid NOT NULL,
    slug character varying(64) NOT NULL,
    name character varying(128) NOT NULL,
    icon character varying(16) DEFAULT ''::character varying NOT NULL,
    sort_order integer DEFAULT 0 NOT NULL,
    created_at timestamp with time zone NOT NULL,
    updated_at timestamp with time zone,
    parent_id uuid
);
CREATE TABLE public.certificates (
    id uuid NOT NULL,
    user_id uuid NOT NULL,
    path_slug character varying(64) NOT NULL,
    issued_at timestamp with time zone NOT NULL,
    verification_hash character varying(128) NOT NULL,
    signed_payload text NOT NULL
);
CREATE TABLE public.chat_messages (
    id uuid NOT NULL,
    session_id uuid NOT NULL,
    role character varying(16) NOT NULL,
    content text DEFAULT ''::text NOT NULL,
    tool_calls json NOT NULL,
    tool_call_id character varying(64),
    tokens_in integer DEFAULT 0 NOT NULL,
    tokens_out integer DEFAULT 0 NOT NULL,
    model character varying(64),
    created_at timestamp with time zone NOT NULL,
    attachments json
);
CREATE TABLE public.chat_sessions (
    id uuid NOT NULL,
    user_id uuid,
    created_at timestamp with time zone NOT NULL,
    last_message_at timestamp with time zone
);
CREATE TABLE public.concepts (
    id uuid NOT NULL,
    slug character varying(96) NOT NULL,
    title character varying(160) NOT NULL,
    domain character varying(64) NOT NULL,
    summary text NOT NULL,
    formula text,
    related_lesson_ids json NOT NULL,
    related_course_slugs json NOT NULL,
    created_at timestamp with time zone NOT NULL,
    updated_at timestamp with time zone
);
CREATE TABLE public.contact_methods (
    id character varying(64) NOT NULL,
    name character varying(64) NOT NULL,
    icon character varying(16) NOT NULL,
    description text NOT NULL,
    action character varying(64) NOT NULL,
    link character varying(512) NOT NULL,
    brand_solid character varying(16) NOT NULL,
    brand_hover character varying(16) NOT NULL,
    brand_rgb character varying(32) NOT NULL,
    tagline character varying(128) NOT NULL,
    sort_order integer DEFAULT 0 NOT NULL
);
CREATE TABLE public.content_pages (
    slug character varying(64) NOT NULL,
    payload json NOT NULL,
    updated_at timestamp with time zone
);
CREATE TABLE public.course_certificates (
    id uuid NOT NULL,
    user_id uuid NOT NULL,
    course_slug character varying(128) NOT NULL,
    issued_at timestamp with time zone NOT NULL,
    verification_hash character varying(128) NOT NULL,
    signed_payload text NOT NULL
);
CREATE TABLE public.course_requests (
    id uuid NOT NULL,
    user_id uuid NOT NULL,
    topic character varying(256) NOT NULL,
    topic_key character varying(256) NOT NULL,
    subject character varying(128),
    source character varying(16) NOT NULL,
    source_question_text text,
    course_id character varying(128),
    lesson_id character varying(128),
    created_at timestamp with time zone NOT NULL
);
CREATE TABLE public.course_translations (
    id uuid NOT NULL,
    course_id uuid NOT NULL,
    language character varying(8) NOT NULL,
    title text NOT NULL,
    description text DEFAULT ''::text NOT NULL,
    source_hash character varying(64) NOT NULL
);
CREATE TABLE public.courses (
    id uuid NOT NULL,
    slug character varying(128) NOT NULL,
    title character varying(256) NOT NULL,
    description text DEFAULT ''::text NOT NULL,
    level character varying(32) NOT NULL,
    status character varying(16) DEFAULT 'draft'::character varying NOT NULL,
    mandatory boolean DEFAULT false NOT NULL,
    sort_order integer DEFAULT 0 NOT NULL,
    created_at timestamp with time zone NOT NULL,
    published_at timestamp with time zone,
    updated_at timestamp with time zone,
    due_at timestamp with time zone,
    category_id uuid
);
CREATE TABLE public.enrollments (
    id uuid NOT NULL,
    user_id uuid NOT NULL,
    path_slug character varying(64) NOT NULL,
    started_at timestamp with time zone NOT NULL,
    status character varying(32) DEFAULT 'active'::character varying NOT NULL,
    due_at timestamp with time zone
);
CREATE TABLE public.favorites (
    id uuid NOT NULL,
    user_id uuid NOT NULL,
    type character varying(16) NOT NULL,
    ref character varying(128) NOT NULL,
    added_at timestamp with time zone NOT NULL
);
CREATE TABLE public.feedback (
    id uuid NOT NULL,
    user_id uuid NOT NULL,
    kind character varying(16) NOT NULL,
    status character varying(16) NOT NULL,
    message text NOT NULL,
    course_id character varying(128),
    lesson_id character varying(128),
    app_version character varying(64),
    platform character varying(32),
    created_at timestamp with time zone NOT NULL,
    updated_at timestamp with time zone NOT NULL
);
CREATE TABLE public.learning_module_translations (
    id uuid NOT NULL,
    module_slug character varying(64) NOT NULL,
    language character varying(8) NOT NULL,
    title text DEFAULT ''::text NOT NULL,
    description text DEFAULT ''::text NOT NULL
);
CREATE TABLE public.learning_modules (
    slug character varying(64) NOT NULL,
    title character varying(128) NOT NULL,
    category character varying(64) NOT NULL,
    description text NOT NULL,
    level character varying(32) NOT NULL,
    duration character varying(32) NOT NULL,
    icon character varying(16) NOT NULL,
    topics json NOT NULL,
    sort_order integer DEFAULT 0 NOT NULL,
    course_slugs json DEFAULT '[]'::json NOT NULL
);
CREATE TABLE public.learning_path_translations (
    id uuid NOT NULL,
    path_slug character varying(64) NOT NULL,
    language character varying(8) NOT NULL,
    title text DEFAULT ''::text NOT NULL,
    description text DEFAULT ''::text NOT NULL
);
CREATE TABLE public.learning_paths (
    slug character varying(64) NOT NULL,
    title character varying(128) NOT NULL,
    description text NOT NULL,
    module_slugs json NOT NULL,
    estimated_time character varying(64) NOT NULL,
    icon character varying(16) NOT NULL,
    sort_order integer DEFAULT 0 NOT NULL
);
CREATE TABLE public.lesson_notes (
    id uuid NOT NULL,
    user_id uuid NOT NULL,
    course_slug character varying(128) NOT NULL,
    lesson_id character varying(128) NOT NULL,
    quote text,
    body text NOT NULL,
    created_at timestamp with time zone NOT NULL,
    updated_at timestamp with time zone
);
CREATE TABLE public.lesson_progress (
    id uuid NOT NULL,
    user_id uuid NOT NULL,
    course_id uuid NOT NULL,
    lesson_id uuid NOT NULL,
    percent integer DEFAULT 0 NOT NULL,
    started_at timestamp with time zone NOT NULL,
    completed_at timestamp with time zone,
    updated_at timestamp with time zone
);
CREATE TABLE public.lesson_translations (
    id uuid NOT NULL,
    lesson_id uuid NOT NULL,
    language character varying(8) NOT NULL,
    title text NOT NULL,
    text_body text,
    source_hash character varying(64) NOT NULL
);
CREATE TABLE public.lessons (
    id uuid NOT NULL,
    course_id uuid NOT NULL,
    title character varying(256) NOT NULL,
    lesson_type character varying(16) NOT NULL,
    content_url text,
    text_body text,
    duration character varying(32),
    sort_order integer DEFAULT 0 NOT NULL,
    created_at timestamp with time zone NOT NULL,
    updated_at timestamp with time zone
);
CREATE TABLE public.marketplace_licenses (
    id uuid NOT NULL,
    order_id uuid NOT NULL,
    user_id uuid NOT NULL,
    product_slug character varying(64) NOT NULL,
    key_hash character varying(128) NOT NULL,
    issued_at timestamp with time zone NOT NULL,
    expires_at timestamp with time zone,
    revoked_at timestamp with time zone
);
CREATE TABLE public.marketplace_orders (
    id uuid NOT NULL,
    user_id uuid NOT NULL,
    product_slug character varying(64) NOT NULL,
    amount_cents integer NOT NULL,
    currency character varying(8) NOT NULL,
    stripe_checkout_session_id character varying(128) NOT NULL,
    stripe_payment_intent_id character varying(128),
    status character varying(16) DEFAULT 'pending'::character varying NOT NULL,
    created_at timestamp with time zone NOT NULL,
    paid_at timestamp with time zone
);
CREATE TABLE public.marketplace_products (
    slug character varying(64) NOT NULL,
    type character varying(16) NOT NULL,
    title character varying(256) NOT NULL,
    description_md text NOT NULL,
    price_cents integer DEFAULT 0 NOT NULL,
    currency character varying(8) DEFAULT 'USD'::character varying NOT NULL,
    duration_label character varying(64) DEFAULT ''::character varying NOT NULL,
    features json NOT NULL,
    category character varying(64) NOT NULL,
    subcategory character varying(64),
    image_url character varying(512) DEFAULT ''::character varying NOT NULL,
    popular boolean DEFAULT false NOT NULL,
    status character varying(32) DEFAULT 'available'::character varying NOT NULL,
    stripe_price_id character varying(64),
    linked_learning_path_slug character varying(64),
    sort_order integer DEFAULT 0 NOT NULL
);
CREATE TABLE public.module_progress (
    id uuid NOT NULL,
    user_id uuid NOT NULL,
    module_slug character varying(64) NOT NULL,
    percent integer DEFAULT 0 NOT NULL,
    started_at timestamp with time zone NOT NULL,
    completed_at timestamp with time zone,
    updated_at timestamp with time zone
);
CREATE TABLE public.notebook_flashcards (
    id uuid NOT NULL,
    note_id uuid NOT NULL,
    question text NOT NULL,
    answer text NOT NULL,
    created_at timestamp with time zone NOT NULL
);
CREATE TABLE public.notebook_notes (
    id uuid NOT NULL,
    user_id uuid NOT NULL,
    title character varying(200) NOT NULL,
    type character varying(16) NOT NULL,
    body text NOT NULL,
    course_slug character varying(128),
    lesson_id uuid,
    code text,
    language character varying(32),
    run_result json,
    plot_refs json NOT NULL,
    tags json NOT NULL,
    created_at timestamp with time zone NOT NULL,
    updated_at timestamp with time zone,
    reviewed_at timestamp with time zone,
    next_review_at timestamp with time zone,
    review_interval_days integer DEFAULT 0 NOT NULL,
    ai_summary text
);
CREATE TABLE public.projects (
    id character varying(64) NOT NULL,
    name character varying(128) NOT NULL,
    icon character varying(16) NOT NULL,
    description text NOT NULL,
    features json NOT NULL,
    extra_features json,
    palette character varying(32) NOT NULL,
    status character varying(32) NOT NULL,
    full_width boolean DEFAULT false NOT NULL,
    sort_order integer DEFAULT 0 NOT NULL
);
CREATE TABLE public.quiz_attempts (
    id uuid NOT NULL,
    user_id uuid NOT NULL,
    quiz_id uuid NOT NULL,
    lesson_id uuid NOT NULL,
    score integer NOT NULL,
    passed boolean NOT NULL,
    attempt_number integer NOT NULL,
    answers json NOT NULL,
    submitted_at timestamp with time zone NOT NULL
);
CREATE TABLE public.quiz_option_translations (
    id uuid NOT NULL,
    option_id uuid NOT NULL,
    language character varying(8) NOT NULL,
    text text NOT NULL,
    source_hash character varying(64) NOT NULL
);
CREATE TABLE public.quiz_options (
    id uuid NOT NULL,
    question_id uuid NOT NULL,
    text text NOT NULL,
    is_correct boolean DEFAULT false NOT NULL,
    sort_order integer DEFAULT 0 NOT NULL
);
CREATE TABLE public.quiz_question_translations (
    id uuid NOT NULL,
    question_id uuid NOT NULL,
    language character varying(8) NOT NULL,
    prompt text NOT NULL,
    explanation text DEFAULT ''::text NOT NULL,
    source_hash character varying(64) NOT NULL
);
CREATE TABLE public.quiz_questions (
    id uuid NOT NULL,
    quiz_id uuid NOT NULL,
    prompt text NOT NULL,
    explanation text DEFAULT ''::text NOT NULL,
    sort_order integer DEFAULT 0 NOT NULL
);
CREATE TABLE public.quizzes (
    id uuid NOT NULL,
    lesson_id uuid NOT NULL,
    passing_score integer DEFAULT 70 NOT NULL,
    created_at timestamp with time zone NOT NULL,
    updated_at timestamp with time zone
);
CREATE TABLE public.recent_views (
    id uuid NOT NULL,
    user_id uuid NOT NULL,
    type character varying(16) NOT NULL,
    ref character varying(128) NOT NULL,
    viewed_at timestamp with time zone NOT NULL
);
CREATE TABLE public.resource_groups (
    id character varying(64) NOT NULL,
    icon character varying(16) NOT NULL,
    title character varying(128) NOT NULL,
    links json NOT NULL,
    sort_order integer DEFAULT 0 NOT NULL
);
CREATE TABLE public.service_sections (
    id character varying(64) NOT NULL,
    icon character varying(16) NOT NULL,
    title character varying(128) NOT NULL,
    intro text NOT NULL,
    bullets json NOT NULL,
    palette character varying(32) NOT NULL,
    full_width boolean DEFAULT false NOT NULL,
    sort_order integer DEFAULT 0 NOT NULL
);
CREATE TABLE public.stripe_webhook_events (
    stripe_event_id character varying(128) NOT NULL,
    type character varying(64) NOT NULL,
    payload json NOT NULL,
    processed_at timestamp with time zone NOT NULL
);
CREATE TABLE public.team_members (
    id character varying(64) NOT NULL,
    name character varying(128) NOT NULL,
    title character varying(128) NOT NULL,
    image_url character varying(256) NOT NULL,
    bio text NOT NULL,
    palette character varying(32) NOT NULL,
    tags json NOT NULL,
    sort_order integer DEFAULT 0 NOT NULL
);
CREATE TABLE public.translation_jobs (
    id uuid NOT NULL,
    course_slug character varying(128) NOT NULL,
    language character varying(8) NOT NULL,
    status character varying(16) DEFAULT 'pending'::character varying NOT NULL,
    attempts integer DEFAULT 0 NOT NULL,
    error text,
    created_at timestamp with time zone NOT NULL,
    updated_at timestamp with time zone NOT NULL
);
CREATE TABLE public.uploads (
    id uuid NOT NULL,
    original_filename character varying(256) NOT NULL,
    stored_filename character varying(128) NOT NULL,
    category character varying(32) NOT NULL,
    content_type character varying(128) NOT NULL,
    size_bytes integer NOT NULL,
    relative_path text NOT NULL,
    url text NOT NULL,
    uploaded_by uuid,
    created_at timestamp with time zone NOT NULL
);
CREATE TABLE public.usage_counters (
    id uuid NOT NULL,
    user_id uuid NOT NULL,
    meter character varying(32) NOT NULL,
    period_key character varying(16) NOT NULL,
    count integer DEFAULT 0 NOT NULL
);
CREATE TABLE public.user_achievements (
    id uuid NOT NULL,
    user_id uuid NOT NULL,
    key character varying(64) NOT NULL,
    earned_at timestamp with time zone NOT NULL
);
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('d166e4ad-3ff5-420c-ada7-bd902f11587b', 'mathematics', 'Mathematics', '➗', 6, '2026-12-23 13:40:00.393113+00', NULL, NULL);
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('176f1950-5895-449c-9c06-7d197df5816a', 'programming', 'Programming', '🧑‍💻', 0, '2026-12-23 13:40:00.399174+00', NULL, NULL);
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('c73329b2-dc88-42d3-ab8e-5da64ba3281d', 'software-systems', 'Software & Systems', '🧰', 1, '2026-12-23 13:40:00.399174+00', NULL, NULL);
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('663704ba-bdf2-45f2-865a-c58b1cd5f6ed', 'ai-data', 'AI & Data', '🧠', 2, '2026-12-23 13:40:00.399174+00', NULL, NULL);
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('9320bfd2-07f8-489f-afcc-84d2e3d33d81', 'engineering-robotics', 'Engineering & Robotics', '🔬', 3, '2026-12-23 13:40:00.399174+00', NULL, NULL);
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('6a501d9a-9460-443e-9712-85933f7f2182', 'web3', 'Web3', '⛓️', 4, '2026-12-23 13:40:00.399174+00', NULL, NULL);
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('67998769-6445-42d0-940e-8afbdf7ca867', 'foundations', 'Foundations', '🎯', 0, '2026-12-23 13:40:00.393113+00', NULL, '176f1950-5895-449c-9c06-7d197df5816a');
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('610eb714-7fb6-4cc1-9a7e-b890d2907153', 'languages', 'Languages', '💻', 1, '2026-12-23 13:40:00.393113+00', NULL, '176f1950-5895-449c-9c06-7d197df5816a');
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('0736f8cb-a69f-4847-b6e6-3ded31982fed', 'web-development', 'Web Development', '🌍', 11, '2026-12-23 13:40:00.393113+00', NULL, '176f1950-5895-449c-9c06-7d197df5816a');
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('9fc33c9d-4a8c-4478-b2a0-642786fecc1b', 'algorithms', 'Algorithms', '🧮', 9, '2026-12-23 13:40:00.393113+00', NULL, '176f1950-5895-449c-9c06-7d197df5816a');
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('54ad6b10-adcc-4799-aea7-4c0e32eb4d41', 'software-engineering', 'Software Engineering', '🧰', 10, '2026-12-23 13:40:00.393113+00', NULL, 'c73329b2-dc88-42d3-ab8e-5da64ba3281d');
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('8e2b025d-7e42-4ba1-bc35-d68bdcf04c4a', 'devops', 'DevOps', '⚙️', 3, '2026-12-23 13:40:00.393113+00', NULL, 'c73329b2-dc88-42d3-ab8e-5da64ba3281d');
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('98557c9e-dbaf-4134-9707-db646f0925df', 'databases', 'Databases', '🗄️', 2, '2026-12-23 13:40:00.393113+00', NULL, 'c73329b2-dc88-42d3-ab8e-5da64ba3281d');
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('71d10062-561a-4670-a97e-c33be760aac5', 'operating-systems', 'Operating Systems', '🖥️', 16, '2026-12-23 13:40:00.393113+00', NULL, 'c73329b2-dc88-42d3-ab8e-5da64ba3281d');
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('c407f240-46b9-4423-895b-6a20c3d92ea5', 'networking', 'Networking', '🌐', 17, '2026-12-23 13:40:00.393113+00', NULL, 'c73329b2-dc88-42d3-ab8e-5da64ba3281d');
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('02e58f84-b0a2-48d6-be6e-ba6fa834d3f9', 'system-design', 'System Design', '🏗️', 12, '2026-12-23 13:40:00.393113+00', NULL, 'c73329b2-dc88-42d3-ab8e-5da64ba3281d');
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('397fb25a-500f-4d2d-96b7-c3eb398bf860', 'distributed-systems', 'Distributed Systems', '🕸️', 13, '2026-12-23 13:40:00.393113+00', NULL, 'c73329b2-dc88-42d3-ab8e-5da64ba3281d');
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('0256f91d-034e-47a7-a3ea-f8c5a6e865c5', 'concurrency-parallelism', 'Concurrency & Parallelism', '⚡', 15, '2026-12-23 13:40:00.393113+00', NULL, 'c73329b2-dc88-42d3-ab8e-5da64ba3281d');
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('78cdb0b3-ea40-40cb-a305-6ec54b4759f9', 'cybersecurity', 'Cybersecurity', '🔒', 18, '2026-12-23 13:40:00.393113+00', NULL, 'c73329b2-dc88-42d3-ab8e-5da64ba3281d');
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('43693fdc-9502-4272-b854-228696acddf7', 'ai-machine-learning', 'AI / Machine Learning', '🧠', 7, '2026-12-23 13:40:00.393113+00', NULL, '663704ba-bdf2-45f2-865a-c58b1cd5f6ed');
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('ec5d48c6-3c5d-46d3-8d2e-9372017674ec', 'data-engineering', 'Data Engineering', '🏭', 14, '2026-12-23 13:40:00.393113+00', NULL, '663704ba-bdf2-45f2-865a-c58b1cd5f6ed');
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('e4006528-b775-4b4f-b721-4f533ebc2c28', 'physics', 'Physics', '⚛️', 5, '2026-12-23 13:40:00.393113+00', NULL, '9320bfd2-07f8-489f-afcc-84d2e3d33d81');
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('b1275a54-3b5e-4be7-97c9-d7199102b31d', 'computer-architecture', 'Computer Architecture', '🏛️', 19, '2026-12-23 13:40:00.393113+00', NULL, '9320bfd2-07f8-489f-afcc-84d2e3d33d81');
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('11f29c8a-7ca8-4604-925f-5d08f4ec7e52', 'electronic-engineering', 'Electronic Engineering', '🔌', 20, '2026-12-23 13:40:00.393113+00', NULL, '9320bfd2-07f8-489f-afcc-84d2e3d33d81');
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('93103e95-e4c1-4a40-87fd-5223c7ed8e92', 'robotics', 'Robotics', '🤖', 8, '2026-12-23 13:40:00.393113+00', NULL, '9320bfd2-07f8-489f-afcc-84d2e3d33d81');
INSERT INTO public.categories (id, slug, name, icon, sort_order, created_at, updated_at, parent_id) VALUES ('35256b5c-a96d-42b6-b7c5-4ddcc1a9184c', 'blockchain', 'Blockchain', '⛓️', 4, '2026-12-23 13:40:00.393113+00', NULL, '6a501d9a-9460-443e-9712-85933f7f2182');
INSERT INTO public.contact_methods (id, name, icon, description, action, link, brand_solid, brand_hover, brand_rgb, tagline, sort_order) VALUES ('whatsapp', 'WhatsApp', '💬', 'Quickest path to a human. Project enquiries, contracts, and quick technical questions.', 'Start Chatting', 'https://wa.me/1234567890?text=Hello%20Cyberdyne%20Team', '#25d366', '#128c7e', '37, 211, 102', 'Usually responds within hours', 10);
INSERT INTO public.contact_methods (id, name, icon, description, action, link, brand_solid, brand_hover, brand_rgb, tagline, sort_order) VALUES ('discord', 'Discord', '🎮', 'Our open community — builders, researchers, and the curious. Drop in, lurk, ask questions.', 'Join Server', 'https://discord.gg/cyberdyne', '#5865f2', '#4752c4', '88, 101, 242', 'Community channel', 20);
INSERT INTO public.contact_methods (id, name, icon, description, action, link, brand_solid, brand_hover, brand_rgb, tagline, sort_order) VALUES ('github', 'GitHub', '🛠️', 'Source for everything we ship. Open an issue, send a PR, or just browse the stack.', 'Visit Org', 'https://github.com/CyberdyneCorp', '#1f2937', '#000000', '31, 41, 55', 'Open source, by default', 30);
INSERT INTO public.content_pages (slug, payload, updated_at) VALUES ('cyberdyne', '{"hero_tagline": "Open infrastructure for the next internet \u2014 built in the open, funded by yield, owned by the builders shipping it.", "intro_lead": "Cyberdyne is an independent builder collective shipping production-grade open infrastructure across geospatial intelligence, AI knowledge systems, identity, developer tooling, DeFi, and games. Every project is open by default, hexagonal at its core, and designed to outlive any single vendor.", "intro_bullets": ["Eighteen projects \u00b7 one stack \u00b7 zero vendor lock-in", "Hexagonal architecture, strict typing, real coverage gates", "A DAO underneath that turns DeFi yield into builder runway"], "domains": [{"id": "geospatial", "name": "Geospatial Intelligence", "icon": "\ud83c\udf0d", "palette": "green", "tagline": "A 25-layer 3D dashboard, a STAC catalog with native MCP, parametric-insurance workbench, RF planning, OpenFOAM CFD, and a Python SDK that unifies ten satellite product managers.", "projects": ["CyberSpace", "CyberSTAC", "CyberGeoPy"], "status": "shipping"}, {"id": "ai-knowledge", "name": "AI Knowledge Systems", "icon": "\ud83e\udde0", "palette": "purple", "tagline": "AI-native company operating system, REST + MCP knowledge backends, and an open collection of Claude skills \u2014 built so agents can act, not just answer.", "projects": ["OrgPilot", "Obsidian MCP Server", "Claude Skills"], "status": "active"}, {"id": "identity", "name": "Identity & Platform", "icon": "\ud83d\udd10", "palette": "red", "tagline": "The identity backbone every Cyberdyne service plugs into \u2014 OAuth, wallet sign-in, sandboxed user hooks, on-chain IAM. One JWT key, one admin surface.", "projects": ["CyberdyneAuth"], "status": "live"}, {"id": "defi-games", "name": "DeFi \u00b7 Games \u00b7 Apps", "icon": "\ud83c\udfae", "palette": "blue", "tagline": "From AI-powered DeFi life-planning to a mobile Action-RTS earning real on-chain yield, to surf-school bookings and warehouse computer vision \u2014 the apps the rest of the stack exists to support.", "projects": ["CyberdyneDAO", "YieldPath", "Terraform", "Surf4Me", "Vision Factory"], "status": "active"}, {"id": "dev-tools", "name": "Developer Tooling", "icon": "\u2699\ufe0f", "palette": "orange", "tagline": "A real LLVM + MLIR compiler for MATLAB that emits synthesizable SystemVerilog, a SwiftUI IDE that drives it, and a cloud HDL simulator with visual circuit design.", "projects": ["Matlab Compiler", "MatForge IDE", "HDL Backend Simulator"], "status": "active"}], "beliefs": [{"title": "Built in the open", "description": "Every project ships open-source, with hexagonal boundaries enforced on every PR. No closed black boxes; no per-call SaaS taxes."}, {"title": "Production-grade by default", "description": "Real coverage gates, not vibes. CyberRAG ships at >95% coverage. CyberDocExtractor at 97%. CyberdyneAuth at >83%. The numbers are public."}, {"title": "No vendor lock-in", "description": "Hexagonal cores mean any adapter can be swapped. Pick MongoDB or pgstac. Pick OpenAI or local models. Pick AAVE or Uniswap. The seams are stable; the implementations are yours."}, {"title": "Funded by yield, not speculation", "description": "The DAO treasury sits in diversified DeFi. Yield covers infra and ops; surplus pays builder dividends. Software is the product; the token is the funding mechanism."}], "target_users": [{"name": "Builders", "description": "Open infra and SDKs to ship on, with no monthly bill at the bottom"}, {"name": "Sovereign-AI buyers", "description": "DFIs, parametric insurers, ministries \u2014 domain-specific, data-sovereign software"}, {"name": "Data & ML teams", "description": "Production geospatial, knowledge graphs, and document pipelines off the shelf"}, {"name": "Token holders", "description": "Governance + real yield tied to real software, not narratives"}], "tokenomics_rows": [{"allocation": "Community & Airdrops", "percentage": "35%", "vesting": "Linear 24 mo (1 mo cliff)"}, {"allocation": "DAO Treasury", "percentage": "25%", "vesting": "Unlock via governance"}, {"allocation": "Strategic Investors", "percentage": "15%", "vesting": "12 mo cliff + 24 mo linear"}, {"allocation": "Team & Founders", "percentage": "15%", "vesting": "12 mo cliff + 24 mo linear"}, {"allocation": "Liquidity Reserve", "percentage": "10%", "vesting": "DAO-governed provisioning"}], "token_utility_points": ["Governance voting on treasury & roadmap", "Stake for monthly dividends in stablecoin", "Access to premium app tiers & priority builds", "Discounts on marketplace datasets & compute", "LP staking incentives"], "example_economics": [{"label": "Treasury", "value": "$40,000"}, {"label": "Yield", "value": "4\u20136%/mo \u2192 $1.6k\u2013$2.4k"}, {"label": "Infra & ops", "value": "~$500/mo"}, {"label": "Builder dividends", "value": "~$550/mo + $550 reinvested"}], "roadmap_phases": [{"id": "phase-1", "title": "Phase 1 \u00b7 Foundations", "subtitle": "Identity, doc pipeline, RAG backbone", "status": "shipped", "color": "green", "items": [{"icon": "\u2713", "text": "CyberdyneAuth live on Coolify \u2014 OAuth, wallet sign-in, sandboxed hooks"}, {"icon": "\u2713", "text": "CyberDocExtractor on PyPI \u2014 9 adapters, 447 tests at 97%"}, {"icon": "\u2713", "text": "CyberRAG REST + MCP \u2014 245+ tests, >95% coverage"}]}, {"id": "phase-2", "title": "Phase 2 \u00b7 Geospatial Cluster", "subtitle": "The flagship bet", "status": "shipping", "color": "blue", "items": [{"icon": "\u25c6", "text": "CyberSpace dashboard \u2014 25 layers across 7 sections, multi-tenant RLS"}, {"icon": "\u25c6", "text": "CyberSTAC v0.4.x \u2014 dual backend (MongoDB / pgstac), REST + MCP"}, {"icon": "\u25c6", "text": "CyberGeoPy \u2014 ten product managers, EUDR pipeline, parametric payouts"}, {"icon": "\u25c6", "text": "EUDR Compliance-as-a-Service productisation"}]}, {"id": "phase-3", "title": "Phase 3 \u00b7 DAO + Dividends", "subtitle": "Yield meets shipping software", "status": "active", "color": "purple", "items": [{"icon": "\u25b8", "text": "CBY token mint + treasury deployment on Base"}, {"icon": "\u25b8", "text": "Diversified DeFi positions \u2014 AAVE, Uniswap, covered loans"}, {"icon": "\u25b8", "text": "First builder dividend round to stakers"}]}, {"id": "phase-4", "title": "Phase 4 \u00b7 Apps & Games", "subtitle": "Where the stack meets users", "status": "active", "color": "orange", "items": [{"icon": "\u25b8", "text": "Terraform Game closed beta on Base"}, {"icon": "\u25b8", "text": "YieldPath public launch \u2014 AI DeFi life planner"}, {"icon": "\u25b8", "text": "Surf4Me marketplace expansion (iOS + Android live)"}]}, {"id": "phase-5", "title": "Phase 5 \u00b7 Sovereign Scale", "subtitle": "Global South & regulated buyers", "status": "planned", "color": "red", "items": [{"icon": "\u25cb", "text": "Sovereign-AI deployments for DFIs, ministries, insurers"}, {"icon": "\u25cb", "text": "Marketplace for datasets, training modules, compute"}, {"icon": "\u25cb", "text": "Community programs & bounties at scale"}]}], "closing_headline": "Infrastructure that doesn\u2019t cost \u2014 it yields.", "closing_body": "Eighteen projects. One open stack. Zero vendor lock-in. Build with us, earn with us, own with us."}', NULL);
INSERT INTO public.content_pages (slug, payload, updated_at) VALUES ('services-meta', '{"hero_subtitle": "Production-grade software end-to-end \u2014 strategy, full-stack engineering, AI, geospatial intelligence, blockchain, and the open infrastructure to run it.", "workflow_steps": [{"title": "Discover", "description": "Find the smallest valuable slice."}, {"title": "Architect", "description": "Pick ports & adapters before the first PR."}, {"title": "Build", "description": "Tests, telemetry, and CI from day zero."}, {"title": "Ship", "description": "To users, not staging."}, {"title": "Measure", "description": "What moved (or didn''t) and why."}, {"title": "Govern", "description": "DAO rituals and clear economics, when it''s time."}], "why_points": [{"title": "Production proof", "description": "18 projects shipping. Coverage gates at 83\u201397%. Tests in the thousands."}, {"title": "Open by default", "description": "Every project hexagonal, open-source, swappable at the seams \u2014 no vendor lock-in."}, {"title": "Full stack, one collective", "description": "Strategy, mobile, backend, AI, geospatial, and Web3 \u2014 one team, one taste."}, {"title": "Yield-powered economics", "description": "For clients who want ops funded by DeFi yield, not per-seat SaaS taxes."}], "cta_headline": "Ready to Build?", "cta_body": "Whether it''s a regulated geospatial system, an AI-native operating system, or a DeFi-funded platform \u2014 let''s scope the first valuable slice.", "cta_pills": ["Strategy", "Engineering", "AI", "Geospatial", "Web3"]}', NULL);
INSERT INTO public.content_pages (slug, payload, updated_at) VALUES ('contact-meta', '{"headline": "Let''s talk", "body": "Whether it''s a contract, a collaboration, or a research partnership \u2014 pick the channel that fits. We read everything that lands."}', NULL);
INSERT INTO public.learning_modules (slug, title, category, description, level, duration, icon, topics, sort_order, course_slugs) VALUES ('blockchain-basics', 'Blockchain Fundamentals', 'Blockchain', 'Distributed ledgers, consensus, cryptographic hashing — the substrate every Web3 system stands on.', 'Beginner', '45 min', '🔗', '["Distributed Ledgers", "Consensus Mechanisms", "Cryptographic Hashing", "Blocks & Transactions"]', 10, '[]');
INSERT INTO public.learning_modules (slug, title, category, description, level, duration, icon, topics, sort_order, course_slugs) VALUES ('smart-contracts', 'Smart Contracts Deep Dive', 'Development', 'Solidity, security patterns, gas optimization, and the test discipline that keeps mainnet deploys boring.', 'Intermediate', '1h 30min', '📜', '["Solidity Basics", "Contract Security", "Gas Optimization", "Foundry & Hardhat"]', 20, '[]');
INSERT INTO public.learning_modules (slug, title, category, description, level, duration, icon, topics, sort_order, course_slugs) VALUES ('hexagonal-architecture', 'Hexagonal Architecture in Production', 'Architecture', 'Ports & adapters, dependency inversion, and how to enforce them with import-linter so the boundaries actually hold over time.', 'Intermediate', '1h 30min', '⬡', '["Ports & Adapters", "Dependency Inversion", "Import-Linter Contracts", "Use Cases & UoW"]', 30, '[]');
INSERT INTO public.learning_modules (slug, title, category, description, level, duration, icon, topics, sort_order, course_slugs) VALUES ('mcp-servers', 'MCP Servers & Agent Backends', 'Development', 'Model Context Protocol — give an LLM agent first-class access to the same use cases your REST API serves.', 'Intermediate', '1h 15min', '🔌', '["MCP Protocol", "FastMCP & FastAPI", "Dual REST + MCP Surfaces", "Tool Design"]', 40, '[]');
INSERT INTO public.learning_modules (slug, title, category, description, level, duration, icon, topics, sort_order, course_slugs) VALUES ('rag-knowledge-graphs', 'Knowledge Graphs & RAG', 'AI', 'Beyond flat-chunk RAG — entity-relation graphs on pgvector + Apache AGE, multi-hop queries, multi-tenant workspaces.', 'Advanced', '2h', '🧠', '["LightRAG Engine", "pgvector + AGE", "Multi-hop Queries", "Multi-tenant Workspaces"]', 50, '[]');
INSERT INTO public.learning_modules (slug, title, category, description, level, duration, icon, topics, sort_order, course_slugs) VALUES ('geospatial-ai', 'Geospatial AI Foundations', 'Geospatial', 'STAC catalogs, lazy xarray + Dask loading, spectral indices, parametric payouts, and EUDR compliance pipelines.', 'Advanced', '2h 30min', '🌍', '["STAC + pgstac", "xarray + Dask", "Spectral Indices", "Parametric Insurance"]', 60, '[]');
INSERT INTO public.learning_modules (slug, title, category, description, level, duration, icon, topics, sort_order, course_slugs) VALUES ('dao-governance', 'DAO Governance & Structure', 'Governance', 'Token-based voting, proposal systems, treasury management — and when to graduate from Snapshot to a sovereign chain.', 'Intermediate', '1h 15min', '🏛️', '["Token-based Voting", "Proposal Systems", "Treasury Management", "Community Rituals"]', 70, '[]');
INSERT INTO public.learning_modules (slug, title, category, description, level, duration, icon, topics, sort_order, course_slugs) VALUES ('defi-protocols', 'DeFi Protocols & Yield Farming', 'DeFi', 'AMM design, liquidity provision, yield strategies, and the risk model behind a yield-powered treasury.', 'Advanced', '2h', '💰', '["AMM Design", "Liquidity Mining", "Yield Strategies", "Risk & Covered Loans"]', 80, '[]');
INSERT INTO public.learning_modules (slug, title, category, description, level, duration, icon, topics, sort_order, course_slugs) VALUES ('web3-development', 'Web3 Frontend Development', 'Development', 'Modern Web3 apps with SvelteKit + TypeScript, Web3Auth social login, WalletConnect, and the Cyberdyne component library.', 'Intermediate', '2h 30min', '🌐', '["SvelteKit + TypeScript", "Web3Auth / WalletConnect", "IPFS + Provenance", "@cyberdynecorp/svelte-ui-core"]', 90, '[]');
INSERT INTO public.learning_modules (slug, title, category, description, level, duration, icon, topics, sort_order, course_slugs) VALUES ('tokenomics', 'Tokenomics & Economic Models', 'Economics', 'Distribution, incentive design, and how to keep a token tied to real product value instead of speculation.', 'Advanced', '1h 45min', '🎯', '["Token Distribution", "Incentive Design", "Inflation Models", "Value Accrual"]', 100, '[]');
INSERT INTO public.learning_modules (slug, title, category, description, level, duration, icon, topics, sort_order, course_slugs) VALUES ('cosmos-sdk', 'Cosmos SDK & IBC', 'Infrastructure', 'Build sovereign chains with the Cosmos SDK, integrate IBC, and design governance modules built for throughput.', 'Advanced', '3h', '🌌', '["Tendermint Consensus", "Module Development", "IBC Protocol", "Chain Governance"]', 110, '[]');
INSERT INTO public.learning_modules (slug, title, category, description, level, duration, icon, topics, sort_order, course_slugs) VALUES ('cybersecurity-web3', 'Web3 Security & Sandboxing', 'Security', 'Smart-contract audits, wallet security, and sandboxing user code with real OS isolation — subprocess + netns + egress allowlist.', 'Intermediate', '1h 30min', '🛡️', '["Contract Audits", "Wallet Security", "OS Sandboxing", "Bridge Vulnerabilities"]', 120, '[]');
INSERT INTO public.learning_paths (slug, title, description, module_slugs, estimated_time, icon, sort_order) VALUES ('blockchain-developer', 'Blockchain Developer', 'From cryptography fundamentals to shipping audited smart contracts on mainnet.', '["blockchain-basics", "smart-contracts", "web3-development", "cybersecurity-web3"]', '8–12 weeks', '👨‍💻', 10);
INSERT INTO public.learning_paths (slug, title, description, module_slugs, estimated_time, icon, sort_order) VALUES ('cyberdyne-stack', 'Build Like Cyberdyne', 'The exact architecture behind our production services — hexagonal cores, MCP backends, knowledge graphs.', '["hexagonal-architecture", "mcp-servers", "rag-knowledge-graphs", "cybersecurity-web3"]', '10–14 weeks', '⚡', 20);
INSERT INTO public.learning_paths (slug, title, description, module_slugs, estimated_time, icon, sort_order) VALUES ('sovereign-ai', 'Sovereign Geospatial AI', 'For teams building regulated geospatial software — DFIs, parametric insurers, EUDR compliance.', '["hexagonal-architecture", "mcp-servers", "geospatial-ai", "cybersecurity-web3"]', '12–16 weeks', '🛰️', 30);
INSERT INTO public.learning_paths (slug, title, description, module_slugs, estimated_time, icon, sort_order) VALUES ('dao-operator', 'DAO Operator', 'Design, deploy, and govern DAOs that pay their own bills via DeFi yield.', '["blockchain-basics", "dao-governance", "tokenomics", "defi-protocols"]', '6–8 weeks', '🏛️', 40);
INSERT INTO public.learning_paths (slug, title, description, module_slugs, estimated_time, icon, sort_order) VALUES ('defi-specialist', 'DeFi Specialist', 'Master AMMs, liquidity strategies, and yield farming — including the risk side most courses skip.', '["blockchain-basics", "smart-contracts", "defi-protocols", "tokenomics"]', '10–14 weeks', '💎', 50);
INSERT INTO public.marketplace_products (slug, type, title, description_md, price_cents, currency, duration_label, features, category, subcategory, image_url, popular, status, stripe_price_id, linked_learning_path_slug, sort_order) VALUES ('frontend-webapp', 'service', 'Custom Web Application', 'Full-stack web application development with modern React/Svelte frontend, responsive design, and seamless user experience.', 500000, 'USD', '4-8 weeks', '["React/Svelte/Vue", "Responsive Design", "TypeScript", "Tailwind CSS", "Component Library"]', 'Services', 'Frontend', '', true, 'available', NULL, NULL, 10);
INSERT INTO public.marketplace_products (slug, type, title, description_md, price_cents, currency, duration_label, features, category, subcategory, image_url, popular, status, stripe_price_id, linked_learning_path_slug, sort_order) VALUES ('frontend-dapp', 'service', 'Web3 dApp Frontend', 'Modern decentralized application frontend with wallet integration, smart contract interaction, and Web3 UX patterns.', 750000, 'USD', '6-10 weeks', '["Wallet Integration", "Smart Contract UI", "Web3 Libraries", "IPFS Storage", "MetaMask Support"]', 'Services', 'Frontend', '', true, 'available', NULL, NULL, 20);
INSERT INTO public.marketplace_products (slug, type, title, description_md, price_cents, currency, duration_label, features, category, subcategory, image_url, popular, status, stripe_price_id, linked_learning_path_slug, sort_order) VALUES ('frontend-dashboard', 'service', 'Analytics Dashboard', 'Custom analytics dashboard with real-time data visualization, charts, and comprehensive reporting features.', 400000, 'USD', '3-6 weeks', '["Chart.js/D3.js", "Real-time Updates", "Data Export", "Custom Widgets", "Mobile Responsive"]', 'Services', 'Frontend', '', false, 'available', NULL, NULL, 30);
INSERT INTO public.marketplace_products (slug, type, title, description_md, price_cents, currency, duration_label, features, category, subcategory, image_url, popular, status, stripe_price_id, linked_learning_path_slug, sort_order) VALUES ('backend-api', 'service', 'REST API Development', 'Scalable REST API with authentication, database integration, and comprehensive documentation.', 600000, 'USD', '4-8 weeks', '["Node.js/Python", "Database Design", "Authentication", "API Documentation", "Testing Suite"]', 'Services', 'Backend', '', true, 'available', NULL, NULL, 40);
INSERT INTO public.marketplace_products (slug, type, title, description_md, price_cents, currency, duration_label, features, category, subcategory, image_url, popular, status, stripe_price_id, linked_learning_path_slug, sort_order) VALUES ('backend-blockchain', 'service', 'Blockchain Backend', 'Custom blockchain integration with smart contract deployment, indexing, and Web3 infrastructure.', 850000, 'USD', '6-12 weeks', '["Smart Contracts", "Web3 Integration", "Blockchain Indexing", "IPFS Backend", "Event Listeners"]', 'Services', 'Backend', '', true, 'available', NULL, NULL, 50);
INSERT INTO public.marketplace_products (slug, type, title, description_md, price_cents, currency, duration_label, features, category, subcategory, image_url, popular, status, stripe_price_id, linked_learning_path_slug, sort_order) VALUES ('backend-microservices', 'service', 'Microservices Architecture', 'Scalable microservices architecture with containerization, load balancing, and monitoring.', 1200000, 'USD', '8-16 weeks', '["Docker/Kubernetes", "Service Mesh", "Load Balancing", "Monitoring", "CI/CD Pipeline"]', 'Services', 'Backend', '', false, 'available', NULL, NULL, 60);
INSERT INTO public.marketplace_products (slug, type, title, description_md, price_cents, currency, duration_label, features, category, subcategory, image_url, popular, status, stripe_price_id, linked_learning_path_slug, sort_order) VALUES ('training-web3-basics', 'training', 'Web3 Development Fundamentals', 'Comprehensive course covering blockchain basics, smart contracts, and dApp development from scratch.', 29900, 'USD', '40 hours', '["Video Lectures", "Hands-on Projects", "Code Examples", "Certificate", "Community Access"]', 'Training Material', NULL, '', true, 'available', 'price_placeholder_training_web3_basics', 'blockchain-developer', 100);
INSERT INTO public.marketplace_products (slug, type, title, description_md, price_cents, currency, duration_label, features, category, subcategory, image_url, popular, status, stripe_price_id, linked_learning_path_slug, sort_order) VALUES ('training-solidity-advanced', 'training', 'Advanced Solidity Programming', 'Deep dive into Solidity optimization, security patterns, and complex smart contract architecture.', 39900, 'USD', '60 hours', '["Advanced Patterns", "Security Auditing", "Gas Optimization", "Testing Frameworks", "Real Projects"]', 'Training Material', NULL, '', true, 'available', 'price_placeholder_training_solidity_advanced', 'blockchain-developer', 110);
INSERT INTO public.marketplace_products (slug, type, title, description_md, price_cents, currency, duration_label, features, category, subcategory, image_url, popular, status, stripe_price_id, linked_learning_path_slug, sort_order) VALUES ('training-defi-protocols', 'training', 'DeFi Protocol Development', 'Learn to build DeFi protocols including AMMs, lending platforms, and yield farming contracts.', 49900, 'USD', '80 hours', '["AMM Development", "Lending Protocols", "Yield Strategies", "Tokenomics", "Live Deployment"]', 'Training Material', NULL, '', false, 'available', 'price_placeholder_training_defi_protocols', 'defi-specialist', 120);
INSERT INTO public.marketplace_products (slug, type, title, description_md, price_cents, currency, duration_label, features, category, subcategory, image_url, popular, status, stripe_price_id, linked_learning_path_slug, sort_order) VALUES ('training-dao-governance', 'training', 'DAO Governance & Operations', 'Complete guide to DAO creation, governance mechanisms, and community management strategies.', 34900, 'USD', '50 hours', '["Governance Design", "Token Models", "Voting Systems", "Treasury Management", "Case Studies"]', 'Training Material', NULL, '', false, 'available', 'price_placeholder_training_dao_governance', 'dao-operator', 130);
INSERT INTO public.marketplace_products (slug, type, title, description_md, price_cents, currency, duration_label, features, category, subcategory, image_url, popular, status, stripe_price_id, linked_learning_path_slug, sort_order) VALUES ('license-trade4me', 'license', 'Trade4Me License', 'Advanced algorithmic trading platform with AI-powered market analysis and automated execution strategies.', 249900, 'USD', '1 year', '["AI Trading Algorithms", "Market Analysis", "Risk Management", "Portfolio Optimization", "API Access"]', 'Licenses', NULL, '', true, 'available', 'price_placeholder_license_trade4me', NULL, 200);
INSERT INTO public.marketplace_products (slug, type, title, description_md, price_cents, currency, duration_label, features, category, subcategory, image_url, popular, status, stripe_price_id, linked_learning_path_slug, sort_order) VALUES ('license-liquidity4me', 'license', 'Liquidity4Me License', 'DeFi liquidity management platform with yield optimization, impermanent loss protection, and automated rebalancing.', 199900, 'USD', '1 year', '["Yield Optimization", "LP Management", "Risk Analysis", "Auto-rebalancing", "Multi-chain Support"]', 'Licenses', NULL, '', true, 'available', 'price_placeholder_license_liquidity4me', NULL, 210);
INSERT INTO public.marketplace_products (slug, type, title, description_md, price_cents, currency, duration_label, features, category, subcategory, image_url, popular, status, stripe_price_id, linked_learning_path_slug, sort_order) VALUES ('license-study4me', 'license', 'Study4Me License', 'AI-powered learning platform with personalized curricula, progress tracking, and skill assessment for Web3 education.', 79900, 'USD', '1 year', '["Personalized Learning", "Progress Tracking", "Skill Assessment", "Certification", "Mentor Access"]', 'Licenses', NULL, '', false, 'beta', 'price_placeholder_license_study4me', NULL, 220);
INSERT INTO public.marketplace_products (slug, type, title, description_md, price_cents, currency, duration_label, features, category, subcategory, image_url, popular, status, stripe_price_id, linked_learning_path_slug, sort_order) VALUES ('license-surf4me', 'license', 'Surf4Me License', 'Intelligent Web3 navigation and discovery platform with curated content, trend analysis, and research tools.', 59900, 'USD', '1 year', '["Content Curation", "Trend Analysis", "Research Tools", "Bookmark Management", "Team Collaboration"]', 'Licenses', NULL, '', false, 'coming_soon', 'price_placeholder_license_surf4me', NULL, 230);
INSERT INTO public.projects (id, name, icon, description, features, extra_features, palette, status, full_width, sort_order) VALUES ('cyberspace', 'CyberSpace', '🌍', 'Four-pillar 3D geospatial platform combining a real-time dashboard, agricultural parametric-insurance workbench, RF coverage & link planning, and OpenFOAM wind + structural FSI simulation — with a single conversational AI agent across all of it.', '["25 toggleable layers across 7 sections", "Multi-tenant insurance portfolios + parametric triggers", "ITM & ITU-R P.1812-7 RF planning", "OpenFOAM CFD + Calculix FEA"]', '["Live S1 / S3 / S5P satellite cross-checks", "JRC / UN GDACS hazard alerts", "AIS, OpenSky and Celestrak feeds", "EUDR-ready polygon analysis"]', 'green', 'live', true, 10);
INSERT INTO public.projects (id, name, icon, description, features, extra_features, palette, status, full_width, sort_order) VALUES ('cyberdynedao', 'CyberdyneDAO', '🖥️', 'Retro-terminal Web3 platform for DAO operations. SvelteKit on Base with Web3Auth social login, WalletConnect, and NFT-gated access — wrapped in a green-phosphor cyberpunk shell.', '["Six-tier NFT-based access control", "IPFS + USDC training-materials contract", "Real-time on-chain balance & permissions", "Draggable retro window UI"]', 'null', 'blue', 'active', false, 20);
INSERT INTO public.projects (id, name, icon, description, features, extra_features, palette, status, full_width, sort_order) VALUES ('cyberdyneauth', 'CyberdyneAuth', '🔐', 'Centralized identity backbone for the Cyberdyne stack. FastAPI microservice issuing short-lived JWTs over httpOnly cookies (browsers) and Bearer tokens (services).', '["Google + Microsoft OAuth + EIP-4361 wallet sign-in", "Sandboxed user hooks (subprocess + netns)", "NFT-gated access & on-chain IAM", "143+ tests, >83% coverage"]', 'null', 'red', 'live', false, 30);
INSERT INTO public.projects (id, name, icon, description, features, extra_features, palette, status, full_width, sort_order) VALUES ('cyberstac', 'CyberSTAC', '📡', 'STAC-compliant catalog server for satellite and drone imagery, exposing both a standards REST API and a first-class MCP surface so LLM agents can query the catalog natively.', '["REST + MCP dual interface", "Dual backend: MongoDB or pgstac", "bbox / datetime / CQL2 filters", "Hexagonal + MVVM SvelteKit frontend"]', 'null', 'purple', 'active', false, 40);
INSERT INTO public.projects (id, name, icon, description, features, extra_features, palette, status, full_width, sort_order) VALUES ('cybergeopy', 'CyberGeoPy', '🗺️', 'Geospatial processing engine of the Cyberdyne stack. Python library unifying ten satellite product managers, spectral indices, SAR primitives, anomaly detection, parametric payouts, and EUDR compliance.', '["Sentinel-1/2/3/5P + Landsat + VIIRS + SMAP + ERA5", "Pure-Python SAR (coherence, interferogram, unwrap)", "Climatology baseline + anomaly engine", "EUDR pipeline with TRACES-ready DDS payload"]', 'null', 'orange', 'development', false, 50);
INSERT INTO public.projects (id, name, icon, description, features, extra_features, palette, status, full_width, sort_order) VALUES ('orgpilot', 'OrgPilot', '🧭', 'AI-native company operating system. Connects people, projects, tasks, code, AI agents, and treasury under one governance layer — answers not just "what tasks exist?" but "who should do this, what is blocked, should capital move?"', '["270+ REST endpoints, 50+ MCP tools", "Company digital twin (skills, capacity, roles)", "PM intelligence & overload detection", "2000+ backend tests"]', 'null', 'blue', 'active', false, 60);
INSERT INTO public.projects (id, name, icon, description, features, extra_features, palette, status, full_width, sort_order) VALUES ('yieldpath', 'YieldPath', '📊', 'AI-powered DeFi life planner. Monitors LPs, lending, and staking positions, optimizes yields, and projects your path to financial independence — all in natural language.', '["DeFi LP / lending / staking monitoring", "Automated yield optimization", "FIRE-planning simulations", "Natural-language AI chat"]', 'null', 'green', 'planning', false, 70);
INSERT INTO public.projects (id, name, icon, description, features, extra_features, palette, status, full_width, sort_order) VALUES ('terraform-game', 'Terraform', '🤖', 'Mobile Action-RTS where you pilot a bipedal robot rebuilding a post-apocalyptic Earth, defending against insectoid swarms, and earning real DeFi yield via AAVE and Uniswap on Base.', '["Unity3D URP \u2014 iPad / iPhone first", "USDC economy (no proprietary token)", "AAVE V3 supply + Uniswap V3 LP fees", "Cute-anime low-poly art"]', 'null', 'purple', 'design', false, 80);
INSERT INTO public.projects (id, name, icon, description, features, extra_features, palette, status, full_width, sort_order) VALUES ('matlab-compiler', 'Matlab Compiler', '⚙️', 'Real LLVM + MLIR compiler stack for MATLAB. Treats MATLAB as a source language and lowers through progressive MLIR passes — emit portable C/C++/Python/TS, synthesizable SystemVerilog, Verilog-A, or JIT in-process.', '["322-program regression corpus", "Modular ~36k-LoC runtime, no BLAS/LAPACK shipped", "6 toolbox surfaces: Signal, Control, Comms, RF, Antenna, Propagation", "DAP debug server + .mflow flowchart I/O"]', 'null', 'orange', 'active', false, 90);
INSERT INTO public.projects (id, name, icon, description, features, extra_features, palette, status, full_width, sort_order) VALUES ('matforge-ide', 'MatForge IDE', '💻', 'SwiftUI macOS IDE for the matlab_llvm toolchain. Editor, REPL, full DAP debugger, visual .mflow flowchart editor, mflowLink signal-flow modeling, and mStateflow state-charts in one window.', '["Conditional / log / hit-count breakpoints", "Simulink-style signal-flow modeling", "State-chart authoring with TeX annotations", "\u226597% test coverage on logic core"]', 'null', 'red', 'development', false, 100);
INSERT INTO public.projects (id, name, icon, description, features, extra_features, palette, status, full_width, sort_order) VALUES ('hdl-simulator', 'HDL Backend Simulator', '🔌', 'Cloud-ready HDL simulation platform + visual digital-circuit designer. REST API for compiling and simulating VHDL/Verilog (GHDL + Icarus + Yosys); SvelteKit frontend (DigiSim) for drag-and-drop circuit design.', '["VHDL / Verilog / SystemVerilog", "VCD + GHW waveforms, Yosys netlists", "18 component types, 50-level undo/redo", "Webhook callbacks on job completion"]', 'null', 'blue', 'active', false, 110);
INSERT INTO public.projects (id, name, icon, description, features, extra_features, palette, status, full_width, sort_order) VALUES ('vision-factory', 'Vision Factory', '👁️', 'Computer-vision pipeline validating that warehouse operators deposit items in the correct bin slot. Hybrid YOLOv8 + ByteTrack + SAM2 architecture, built for Mercado Livre.', '["~30 FPS real-time detection", "SAM2 precision masks at the critical ROI", "~40% less compute via hybrid scheduling", "Edge-deployable: Jetson + TensorRT"]', 'null', 'green', 'active', false, 120);
INSERT INTO public.projects (id, name, icon, description, features, extra_features, palette, status, full_width, sort_order) VALUES ('surf4me', 'Surf4Me', '🏄', 'Multi-platform marketplace connecting surfers with instructors, photographers, gear rentals, and accommodations. Five user types share one ecosystem.', '["SwiftUI (iOS) + Jetpack Compose (Android)", "Web3Auth wallet login", "Live surf + marine conditions", "Location-based discovery & bookings"]', 'null', 'purple', 'active', false, 130);
INSERT INTO public.projects (id, name, icon, description, features, extra_features, palette, status, full_width, sort_order) VALUES ('obsidian-mcp', 'Obsidian MCP Server', '🧠', 'Dual REST + MCP backend giving AI agents structured access to Obsidian vaults — semantic search via pgvector, knowledge graph via Apache AGE, and user-defined typed tables.', '["Vault ingestion from ZIP + wiki-link parsing", "pgvector + OpenAI embedding semantic search", "Graph queries: backlinks, shortest path, hubs, orphans", "CSV-importable structured tables"]', 'null', 'orange', 'active', false, 140);
INSERT INTO public.projects (id, name, icon, description, features, extra_features, palette, status, full_width, sort_order) VALUES ('claude-skills', 'Claude Skills', '⚡', 'Open collection of custom skills extending Claude Code — daily journaling, image / PDF / JSON tooling, NotebookLM automation, PostgreSQL exploration, Obsidian sync, and more.', '["Drop-in skills for Claude Code", "Workflow automation (journal, study, bookmarks)", "Data tooling (PG, JSON, CSV, PDF, image)", "Open source \u2014 leonardoaraujosantos/my_ai_skills"]', 'null', 'red', 'active', false, 150);
INSERT INTO public.resource_groups (id, icon, title, links, sort_order) VALUES ('cyberdyne', '🛠️', 'Cyberdyne', '[{"label": "CyberdyneCorp on GitHub", "href": "https://github.com/CyberdyneCorp", "disabled": false}, {"label": "Svelte UI Core (component library)", "href": "https://cyberdynecorp.github.io/", "disabled": false}, {"label": "CyberDocExtractor on PyPI", "href": "https://pypi.org/project/cyberdocextractor/", "disabled": false}]', 10);
INSERT INTO public.resource_groups (id, icon, title, links, sort_order) VALUES ('protocols', '📚', 'Protocols & Specs', '[{"label": "Model Context Protocol (MCP)", "href": "https://modelcontextprotocol.io/", "disabled": false}, {"label": "STAC \u2014 SpatioTemporal Asset Catalog", "href": "https://stacspec.org/", "disabled": false}, {"label": "EIP-4361 (Sign-In With Ethereum)", "href": "https://eips.ethereum.org/EIPS/eip-4361", "disabled": false}, {"label": "Cosmos SDK Docs", "href": "https://docs.cosmos.network/", "disabled": false}, {"label": "Solidity Documentation", "href": "https://docs.soliditylang.org/", "disabled": false}]', 20);
INSERT INTO public.resource_groups (id, icon, title, links, sort_order) VALUES ('tools', '⚙️', 'Tools', '[{"label": "FastMCP", "href": "https://github.com/jlowin/fastmcp", "disabled": false}, {"label": "LightRAG", "href": "https://github.com/HKUDS/LightRAG", "disabled": false}, {"label": "Foundry (smart-contract toolkit)", "href": "https://book.getfoundry.sh/", "disabled": false}, {"label": "Hardhat", "href": "https://hardhat.org/", "disabled": false}, {"label": "Web3Auth", "href": "https://web3auth.io/", "disabled": false}]', 30);
INSERT INTO public.resource_groups (id, icon, title, links, sort_order) VALUES ('communities', '🌐', 'Communities', '[{"label": "Cyberdyne Discord (coming soon)", "href": "#", "disabled": true}, {"label": "Developer Forum (coming soon)", "href": "#", "disabled": true}, {"label": "Weekly Dev Calls (coming soon)", "href": "#", "disabled": true}]', 40);
INSERT INTO public.service_sections (id, icon, title, intro, bullets, palette, full_width, sort_order) VALUES ('geospatial-sovereign', '🌍', 'Geospatial & Sovereign AI', 'Domain-specific AI on real satellite data — built for regulated buyers: insurers, ministries, development finance, EUDR-affected exporters.', '[{"title": "3D dashboards", "description": "25 toggleable layers, multi-tenant RLS, agent-driven workflows."}, {"title": "STAC catalogs with native MCP", "description": "dual backend (MongoDB / pgstac), CQL2 filters, agent-first discovery."}, {"title": "Parametric insurance", "description": "climatology baseline + anomaly engine + step / linear / sigmoid payouts."}, {"title": "EUDR pipelines", "description": "polygon \u2192 JRC + Hansen + WDPA \u2192 TRACES-ready DDS payload."}, {"title": "SAR primitives", "description": "pure-Python coherence, interferogram, unwrap_phase \u2014 no SNAP / GAMMA dependency."}, {"title": "RF planning", "description": "ITM, ITU-R P.1812-7, sector plans, link budgets, GeoJSON / KML export."}]', 'green', true, 10);
INSERT INTO public.service_sections (id, icon, title, intro, bullets, palette, full_width, sort_order) VALUES ('strategy', '🎯', 'Strategy & Discovery', 'Turn an idea into a buildable plan — architecture decided before the first commit.', '[{"title": "Product strategy & PRDs", "description": "scoped for full-stack delivery, not slideware."}, {"title": "Architecture review", "description": "hexagonal cores, ports & adapters, tested at the seams."}, {"title": "Tokenomics & DAO design", "description": "yield-powered models where DeFi pays the ops bill."}, {"title": "Roadmap fit", "description": "phased, governance-aware, Cosmos-SDK + IBC when scale demands it."}]', 'purple', false, 20);
INSERT INTO public.service_sections (id, icon, title, intro, bullets, palette, full_width, sort_order) VALUES ('frontend', '🎨', 'Frontend Engineering', 'Fast, portable frontends on the same component library already shipping in production.', '[{"title": "Web apps", "description": "Svelte + TypeScript + Tailwind, MVVM end-to-end."}, {"title": "Mobile", "description": "SwiftUI (iOS) + Kotlin / Jetpack Compose (Android)."}, {"title": "Design system", "description": "@cyberdynecorp/svelte-ui-core \u2014 retro chrome and crypto primitives included."}, {"title": "Accessibility & type-safety", "description": "svelte-check clean, a11y-tested on every PR."}]', 'blue', false, 30);
INSERT INTO public.service_sections (id, icon, title, intro, bullets, palette, full_width, sort_order) VALUES ('backend', '⚡', 'Backend, Data & DevOps', 'Hexagonal cores, real coverage gates, predictable releases.', '[{"title": "APIs", "description": "FastAPI, Go, Rust \u2014 import-linter contracts enforce architecture on every PR."}, {"title": "REST + MCP dual surfaces", "description": "the same use cases serve agents and apps."}, {"title": "PostgreSQL stack", "description": "pgvector + Apache AGE for knowledge graphs; pgstac for spatial."}, {"title": "Ops", "description": "Coolify-first deploys, containers, structlog + Prometheus + Sentry."}]', 'orange', false, 40);
INSERT INTO public.service_sections (id, icon, title, intro, bullets, palette, full_width, sort_order) VALUES ('ai', '🧠', 'AI & Knowledge Systems', 'From RAG to agents — production, not demos.', '[{"title": "Knowledge graphs", "description": "LightRAG-backed, multi-tenant from day one."}, {"title": "Document ingestion", "description": "nine adapters, automatic fallback, LLM image enrichment, 97% coverage."}, {"title": "LLM ops", "description": "hosted (OpenRouter, Anthropic, OpenAI) or self-hosted (Ollama, vLLM)."}, {"title": "MCP servers", "description": "first-class agent access to your data \u2014 same use cases over HTTP."}]', 'red', false, 50);
INSERT INTO public.service_sections (id, icon, title, intro, bullets, palette, full_width, sort_order) VALUES ('blockchain', '⛓️', 'Blockchain & On-Chain Apps', 'Credible Web3 that survives mainnet.', '[{"title": "EVM smart contracts", "description": "Solidity with oracles, tested release flows, audited."}, {"title": "Wallet auth", "description": "EIP-4361, Web3Auth social login, WalletConnect (50+ wallets)."}, {"title": "Chain focus", "description": "Base + Arbitrum for cost/perf, USDC-native economies."}, {"title": "NFT-tier IAM", "description": "on-chain Identity / Policy / Group contracts, dynamic permissions."}, {"title": "DeFi treasury", "description": "AAVE supply, Uniswap LPs, covered loans \u2014 proven, not theorized."}, {"title": "DAO at scale", "description": "Cosmos-SDK + IBC when governance throughput needs to scale."}]', 'blue', false, 60);
INSERT INTO public.service_sections (id, icon, title, intro, bullets, palette, full_width, sort_order) VALUES ('security', '🔒', 'Security & Reliability', 'Trust is a feature — and we test it like one.', '[{"title": "Sandboxed user code", "description": "real subprocess + Linux netns + egress allowlist (the model in CyberdyneAuth)."}, {"title": "Hardened parsers", "description": "XXE defenses, size caps, sanitization, fuzzing on untrusted input."}, {"title": "SLA-style support", "description": "incident response, patch windows, monthly ops reviews."}, {"title": "Least-privilege everywhere", "description": "secrets hygiene, threat modeling, audit trails."}]', 'purple', false, 70);
INSERT INTO public.team_members (id, name, title, image_url, bio, palette, tags, sort_order) VALUES ('giounona', 'Giounona Tzanidou', 'International Researcher', '/assets/team/Giounona.webp', 'Drives everything math-and-AI at Cyberdyne — from training pipelines to research collaborations.', 'purple', '["Mathematics", "Artificial Intelligence", "Machine Learning", "Research"]', 10);
INSERT INTO public.team_members (id, name, title, image_url, bio, palette, tags, sort_order) VALUES ('bruno', 'Bruno Jessen', 'Code Wizard', '/assets/team/Bruno.webp', 'Programs in everything. If it compiles or runs on-chain, Bruno has shipped a version of it.', 'green', '["C++", "Java", "Python", "Solidity", "Rust", "Go", "Verilog"]', 20);
INSERT INTO public.team_members (id, name, title, image_url, bio, palette, tags, sort_order) VALUES ('rafael', 'Rafael Serpa', 'Creative Artist', '/assets/team/Rafael.webp', 'Visual creativity, 3D, and game design — the look and feel behind everything user-facing.', 'orange', '["3D Modeling", "Texturing", "Concept Art", "Game Design"]', 30);
INSERT INTO public.team_members (id, name, title, image_url, bio, palette, tags, sort_order) VALUES ('leonardo', 'Leonardo Araujo', 'Full-Stack Researcher', '/assets/team/Leonardo.webp', 'Does everything and isn''t great at any of it. ML researcher / engineer who also loves surfing and financial markets.', 'blue', '["Machine Learning", "Python", "Solidity", "C++", "C#", "Verilog", "\ud83c\udfc4 Surfing", "\ud83d\udcc8 Finance"]', 40);
ALTER TABLE ONLY public.activity_events
    ADD CONSTRAINT activity_events_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.ask_events
    ADD CONSTRAINT ask_events_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.asks
    ADD CONSTRAINT asks_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.blog_categories
    ADD CONSTRAINT blog_categories_pkey PRIMARY KEY (slug);
ALTER TABLE ONLY public.blog_posts
    ADD CONSTRAINT blog_posts_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.blog_posts
    ADD CONSTRAINT blog_posts_slug_key UNIQUE (slug);
ALTER TABLE ONLY public.categories
    ADD CONSTRAINT categories_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.categories
    ADD CONSTRAINT categories_slug_key UNIQUE (slug);
ALTER TABLE ONLY public.certificates
    ADD CONSTRAINT certificates_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.chat_messages
    ADD CONSTRAINT chat_messages_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.chat_sessions
    ADD CONSTRAINT chat_sessions_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.concepts
    ADD CONSTRAINT concepts_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.contact_methods
    ADD CONSTRAINT contact_methods_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.content_pages
    ADD CONSTRAINT content_pages_pkey PRIMARY KEY (slug);
ALTER TABLE ONLY public.course_certificates
    ADD CONSTRAINT course_certificates_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.course_requests
    ADD CONSTRAINT course_requests_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.course_translations
    ADD CONSTRAINT course_translations_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.courses
    ADD CONSTRAINT courses_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.courses
    ADD CONSTRAINT courses_slug_key UNIQUE (slug);
ALTER TABLE ONLY public.enrollments
    ADD CONSTRAINT enrollments_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.favorites
    ADD CONSTRAINT favorites_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.feedback
    ADD CONSTRAINT feedback_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.learning_module_translations
    ADD CONSTRAINT learning_module_translations_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.learning_modules
    ADD CONSTRAINT learning_modules_pkey PRIMARY KEY (slug);
ALTER TABLE ONLY public.learning_path_translations
    ADD CONSTRAINT learning_path_translations_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.learning_paths
    ADD CONSTRAINT learning_paths_pkey PRIMARY KEY (slug);
ALTER TABLE ONLY public.lesson_notes
    ADD CONSTRAINT lesson_notes_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.lesson_progress
    ADD CONSTRAINT lesson_progress_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.lesson_translations
    ADD CONSTRAINT lesson_translations_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.lessons
    ADD CONSTRAINT lessons_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.marketplace_licenses
    ADD CONSTRAINT marketplace_licenses_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.marketplace_orders
    ADD CONSTRAINT marketplace_orders_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.marketplace_orders
    ADD CONSTRAINT marketplace_orders_stripe_checkout_session_id_key UNIQUE (stripe_checkout_session_id);
ALTER TABLE ONLY public.marketplace_products
    ADD CONSTRAINT marketplace_products_pkey PRIMARY KEY (slug);
ALTER TABLE ONLY public.module_progress
    ADD CONSTRAINT module_progress_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.notebook_flashcards
    ADD CONSTRAINT notebook_flashcards_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.notebook_notes
    ADD CONSTRAINT notebook_notes_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.projects
    ADD CONSTRAINT projects_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.quiz_attempts
    ADD CONSTRAINT quiz_attempts_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.quiz_option_translations
    ADD CONSTRAINT quiz_option_translations_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.quiz_options
    ADD CONSTRAINT quiz_options_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.quiz_question_translations
    ADD CONSTRAINT quiz_question_translations_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.quiz_questions
    ADD CONSTRAINT quiz_questions_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.quizzes
    ADD CONSTRAINT quizzes_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.recent_views
    ADD CONSTRAINT recent_views_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.resource_groups
    ADD CONSTRAINT resource_groups_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.service_sections
    ADD CONSTRAINT service_sections_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.stripe_webhook_events
    ADD CONSTRAINT stripe_webhook_events_pkey PRIMARY KEY (stripe_event_id);
ALTER TABLE ONLY public.team_members
    ADD CONSTRAINT team_members_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.translation_jobs
    ADD CONSTRAINT translation_jobs_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.uploads
    ADD CONSTRAINT uploads_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.uploads
    ADD CONSTRAINT uploads_stored_filename_key UNIQUE (stored_filename);
ALTER TABLE ONLY public.certificates
    ADD CONSTRAINT uq_cert_user_path UNIQUE (user_id, path_slug);
ALTER TABLE ONLY public.concepts
    ADD CONSTRAINT uq_concepts_slug UNIQUE (slug);
ALTER TABLE ONLY public.course_certificates
    ADD CONSTRAINT uq_course_cert_user_course UNIQUE (user_id, course_slug);
ALTER TABLE ONLY public.course_translations
    ADD CONSTRAINT uq_course_tr_course_lang UNIQUE (course_id, language);
ALTER TABLE ONLY public.enrollments
    ADD CONSTRAINT uq_enrollment_user_path UNIQUE (user_id, path_slug);
ALTER TABLE ONLY public.favorites
    ADD CONSTRAINT uq_favorite_user_type_ref UNIQUE (user_id, type, ref);
ALTER TABLE ONLY public.learning_module_translations
    ADD CONSTRAINT uq_learning_module_tr UNIQUE (module_slug, language);
ALTER TABLE ONLY public.learning_path_translations
    ADD CONSTRAINT uq_learning_path_tr UNIQUE (path_slug, language);
ALTER TABLE ONLY public.lesson_progress
    ADD CONSTRAINT uq_lesson_progress_user_lesson UNIQUE (user_id, lesson_id);
ALTER TABLE ONLY public.lesson_translations
    ADD CONSTRAINT uq_lesson_tr_lesson_lang UNIQUE (lesson_id, language);
ALTER TABLE ONLY public.module_progress
    ADD CONSTRAINT uq_progress_user_module UNIQUE (user_id, module_slug);
ALTER TABLE ONLY public.quiz_option_translations
    ADD CONSTRAINT uq_quiz_option_tr_option_lang UNIQUE (option_id, language);
ALTER TABLE ONLY public.quiz_question_translations
    ADD CONSTRAINT uq_quiz_question_tr_question_lang UNIQUE (question_id, language);
ALTER TABLE ONLY public.quizzes
    ADD CONSTRAINT uq_quizzes_lesson_id UNIQUE (lesson_id);
ALTER TABLE ONLY public.recent_views
    ADD CONSTRAINT uq_recent_user_type_ref UNIQUE (user_id, type, ref);
ALTER TABLE ONLY public.translation_jobs
    ADD CONSTRAINT uq_translation_jobs_slug_lang UNIQUE (course_slug, language);
ALTER TABLE ONLY public.usage_counters
    ADD CONSTRAINT uq_usage_user_meter_period UNIQUE (user_id, meter, period_key);
ALTER TABLE ONLY public.user_achievements
    ADD CONSTRAINT uq_user_achievement_user_key UNIQUE (user_id, key);
ALTER TABLE ONLY public.usage_counters
    ADD CONSTRAINT usage_counters_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.user_achievements
    ADD CONSTRAINT user_achievements_pkey PRIMARY KEY (id);
CREATE INDEX ix_activity_events_user_id ON public.activity_events USING btree (user_id);
CREATE INDEX ix_activity_events_user_occurred ON public.activity_events USING btree (user_id, occurred_at);
CREATE INDEX ix_ask_events_ask_id ON public.ask_events USING btree (ask_id);
CREATE INDEX ix_asks_channel ON public.asks USING btree (channel);
CREATE INDEX ix_asks_created_at ON public.asks USING btree (created_at);
CREATE INDEX ix_asks_status ON public.asks USING btree (status);
CREATE INDEX ix_blog_posts_category_slug ON public.blog_posts USING btree (category_slug);
CREATE INDEX ix_blog_posts_published_at ON public.blog_posts USING btree (published_at);
CREATE UNIQUE INDEX ix_blog_posts_slug ON public.blog_posts USING btree (slug);
CREATE INDEX ix_blog_posts_status ON public.blog_posts USING btree (status);
CREATE INDEX ix_categories_parent_id ON public.categories USING btree (parent_id);
CREATE UNIQUE INDEX ix_categories_slug ON public.categories USING btree (slug);
CREATE INDEX ix_certificates_user_id ON public.certificates USING btree (user_id);
CREATE INDEX ix_chat_messages_created_at ON public.chat_messages USING btree (created_at);
CREATE INDEX ix_chat_messages_session_id ON public.chat_messages USING btree (session_id);
CREATE INDEX ix_chat_sessions_user_id ON public.chat_sessions USING btree (user_id);
CREATE INDEX ix_concepts_domain ON public.concepts USING btree (domain);
CREATE INDEX ix_concepts_slug ON public.concepts USING btree (slug);
CREATE INDEX ix_course_certificates_user_id ON public.course_certificates USING btree (user_id);
CREATE INDEX ix_course_requests_created_at ON public.course_requests USING btree (created_at);
CREATE INDEX ix_course_requests_topic_key ON public.course_requests USING btree (topic_key);
CREATE INDEX ix_course_requests_user_id ON public.course_requests USING btree (user_id);
CREATE INDEX ix_course_translations_course_lang ON public.course_translations USING btree (course_id, language);
CREATE INDEX ix_courses_category_id ON public.courses USING btree (category_id);
CREATE INDEX ix_courses_level ON public.courses USING btree (level);
CREATE UNIQUE INDEX ix_courses_slug ON public.courses USING btree (slug);
CREATE INDEX ix_courses_status ON public.courses USING btree (status);
CREATE INDEX ix_enrollments_path_slug ON public.enrollments USING btree (path_slug);
CREATE INDEX ix_enrollments_user_id ON public.enrollments USING btree (user_id);
CREATE INDEX ix_favorites_user_id ON public.favorites USING btree (user_id);
CREATE INDEX ix_feedback_created_at ON public.feedback USING btree (created_at);
CREATE INDEX ix_feedback_kind_status ON public.feedback USING btree (kind, status);
CREATE INDEX ix_feedback_user_id ON public.feedback USING btree (user_id);
CREATE INDEX ix_lesson_notes_user_course_created ON public.lesson_notes USING btree (user_id, course_slug, created_at);
CREATE INDEX ix_lesson_notes_user_id ON public.lesson_notes USING btree (user_id);
CREATE INDEX ix_lesson_notes_user_lesson ON public.lesson_notes USING btree (user_id, lesson_id);
CREATE INDEX ix_lesson_progress_user_course ON public.lesson_progress USING btree (user_id, course_id);
CREATE INDEX ix_lesson_translations_lesson_lang ON public.lesson_translations USING btree (lesson_id, language);
CREATE INDEX ix_lessons_course_id ON public.lessons USING btree (course_id);
CREATE INDEX ix_marketplace_licenses_order_id ON public.marketplace_licenses USING btree (order_id);
CREATE INDEX ix_marketplace_licenses_user_id ON public.marketplace_licenses USING btree (user_id);
CREATE INDEX ix_marketplace_orders_payment_intent ON public.marketplace_orders USING btree (stripe_payment_intent_id);
CREATE INDEX ix_marketplace_orders_product_slug ON public.marketplace_orders USING btree (product_slug);
CREATE INDEX ix_marketplace_orders_session_id ON public.marketplace_orders USING btree (stripe_checkout_session_id);
CREATE INDEX ix_marketplace_orders_user_id ON public.marketplace_orders USING btree (user_id);
CREATE INDEX ix_marketplace_products_category ON public.marketplace_products USING btree (category);
CREATE INDEX ix_marketplace_products_type ON public.marketplace_products USING btree (type);
CREATE INDEX ix_module_progress_user_id ON public.module_progress USING btree (user_id);
CREATE INDEX ix_notebook_flashcards_note_id ON public.notebook_flashcards USING btree (note_id);
CREATE INDEX ix_notebook_notes_user_created ON public.notebook_notes USING btree (user_id, created_at);
CREATE INDEX ix_notebook_notes_user_id ON public.notebook_notes USING btree (user_id);
CREATE INDEX ix_notebook_notes_user_next_review ON public.notebook_notes USING btree (user_id, next_review_at);
CREATE INDEX ix_quiz_attempts_user_quiz ON public.quiz_attempts USING btree (user_id, quiz_id);
CREATE INDEX ix_quiz_option_tr_option_lang ON public.quiz_option_translations USING btree (option_id, language);
CREATE INDEX ix_quiz_options_question_id ON public.quiz_options USING btree (question_id);
CREATE INDEX ix_quiz_question_tr_question_lang ON public.quiz_question_translations USING btree (question_id, language);
CREATE INDEX ix_quiz_questions_quiz_id ON public.quiz_questions USING btree (quiz_id);
CREATE INDEX ix_quizzes_lesson_id ON public.quizzes USING btree (lesson_id);
CREATE INDEX ix_recent_views_user_id ON public.recent_views USING btree (user_id);
CREATE INDEX ix_recent_views_viewed_at ON public.recent_views USING btree (viewed_at);
CREATE INDEX ix_translation_jobs_status_created ON public.translation_jobs USING btree (status, created_at);
CREATE INDEX ix_uploads_category ON public.uploads USING btree (category);
CREATE INDEX ix_uploads_uploaded_by ON public.uploads USING btree (uploaded_by);
CREATE INDEX ix_usage_counters_user_id ON public.usage_counters USING btree (user_id);
CREATE INDEX ix_user_achievements_user_id ON public.user_achievements USING btree (user_id);
ALTER TABLE ONLY public.ask_events
    ADD CONSTRAINT ask_events_ask_id_fkey FOREIGN KEY (ask_id) REFERENCES public.asks(id) ON DELETE CASCADE;
ALTER TABLE ONLY public.blog_posts
    ADD CONSTRAINT blog_posts_category_slug_fkey FOREIGN KEY (category_slug) REFERENCES public.blog_categories(slug) ON DELETE SET NULL;
ALTER TABLE ONLY public.course_translations
    ADD CONSTRAINT course_translations_course_id_fkey FOREIGN KEY (course_id) REFERENCES public.courses(id) ON DELETE CASCADE;
ALTER TABLE ONLY public.categories
    ADD CONSTRAINT fk_categories_parent FOREIGN KEY (parent_id) REFERENCES public.categories(id) ON DELETE SET NULL;
ALTER TABLE ONLY public.courses
    ADD CONSTRAINT fk_courses_category FOREIGN KEY (category_id) REFERENCES public.categories(id) ON DELETE SET NULL;
ALTER TABLE ONLY public.learning_module_translations
    ADD CONSTRAINT learning_module_translations_module_slug_fkey FOREIGN KEY (module_slug) REFERENCES public.learning_modules(slug) ON DELETE CASCADE;
ALTER TABLE ONLY public.learning_path_translations
    ADD CONSTRAINT learning_path_translations_path_slug_fkey FOREIGN KEY (path_slug) REFERENCES public.learning_paths(slug) ON DELETE CASCADE;
ALTER TABLE ONLY public.lesson_progress
    ADD CONSTRAINT lesson_progress_course_id_fkey FOREIGN KEY (course_id) REFERENCES public.courses(id) ON DELETE CASCADE;
ALTER TABLE ONLY public.lesson_progress
    ADD CONSTRAINT lesson_progress_lesson_id_fkey FOREIGN KEY (lesson_id) REFERENCES public.lessons(id) ON DELETE CASCADE;
ALTER TABLE ONLY public.lesson_translations
    ADD CONSTRAINT lesson_translations_lesson_id_fkey FOREIGN KEY (lesson_id) REFERENCES public.lessons(id) ON DELETE CASCADE;
ALTER TABLE ONLY public.lessons
    ADD CONSTRAINT lessons_course_id_fkey FOREIGN KEY (course_id) REFERENCES public.courses(id) ON DELETE CASCADE;
ALTER TABLE ONLY public.notebook_flashcards
    ADD CONSTRAINT notebook_flashcards_note_id_fkey FOREIGN KEY (note_id) REFERENCES public.notebook_notes(id) ON DELETE CASCADE;
ALTER TABLE ONLY public.quiz_attempts
    ADD CONSTRAINT quiz_attempts_quiz_id_fkey FOREIGN KEY (quiz_id) REFERENCES public.quizzes(id) ON DELETE CASCADE;
ALTER TABLE ONLY public.quiz_option_translations
    ADD CONSTRAINT quiz_option_translations_option_id_fkey FOREIGN KEY (option_id) REFERENCES public.quiz_options(id) ON DELETE CASCADE;
ALTER TABLE ONLY public.quiz_options
    ADD CONSTRAINT quiz_options_question_id_fkey FOREIGN KEY (question_id) REFERENCES public.quiz_questions(id) ON DELETE CASCADE;
ALTER TABLE ONLY public.quiz_question_translations
    ADD CONSTRAINT quiz_question_translations_question_id_fkey FOREIGN KEY (question_id) REFERENCES public.quiz_questions(id) ON DELETE CASCADE;
ALTER TABLE ONLY public.quiz_questions
    ADD CONSTRAINT quiz_questions_quiz_id_fkey FOREIGN KEY (quiz_id) REFERENCES public.quizzes(id) ON DELETE CASCADE;
ALTER TABLE ONLY public.quizzes
    ADD CONSTRAINT quizzes_lesson_id_fkey FOREIGN KEY (lesson_id) REFERENCES public.lessons(id) ON DELETE CASCADE;
