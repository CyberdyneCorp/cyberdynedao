## 1. Foundation
- [x] 1.1 Export seed content and prove an exact round trip
- [x] 1.2 Generate the baseline migration and prove it replays identically
- [x] 1.3 Workspace, settings, errors, unit of work, auth, health, CORS, media
- [x] 1.4 Migration adoption, seed command, health-check command
- [x] 1.5 Differential harness against the Python service

## 2. Contexts (domain, use cases, repository, routes, ported tests)
- [x] 2.1 content, leads, blog, concepts, feedback, course demand
- [x] 2.2 courses, categories, progress, certificates, uploads
- [x] 2.3 academy translation and its worker
- [x] 2.4 learning paths, gating, deadlines, certificates
- [x] 2.5 quizzes, quota, analytics, achievements, activity, skills, recommendations
- [x] 2.6 notebook, lesson notes, bookmarks
- [x] 2.7 marketplace, DAO treasury, wallet access
- [x] 2.8 AI chat, agent chat, course finder, code, web search, YouTube
- [x] 2.9 command-line tools (translate, backup, learning-path helpers)

## 3. Operations
- [x] 3.1 Sentry, structured logs, production adapter guardrail
- [x] 3.2 Dockerfile, CI, local tasks
- [x] 3.3 Rehearse the container with the seed on boot

## 4. Cutover
- [x] 4.1 All 141 operations match in the differential harness
- [x] 4.2 Memory and latency measured against the Python baseline
- [ ] 4.3 Rehearse migration on a copy of the production database
- [x] 4.4 Switch compose, docs and authoring skills
- [ ] 4.7 Remove `backend/`, its CI job and the comparison tools, once a rollback is no longer wanted
- [ ] 4.5 Compare live YouTube answers from the production network (`tools/youtube_expected.py`)
- [x] 4.6 Fix the defects kept for comparison, as in `session-and-payment-guards`
