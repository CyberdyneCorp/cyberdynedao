## Context

141 operations, about 35k lines of logic, 369k lines of seed content, 1282 tests. Python
tests import Python internals, so they cannot run against another implementation.

## Decisions

1. **Side by side, then cut over.** Rust lives in `backend-rs/`; Python is the reference
   until every operation matches. Nothing deployed changes before cutover.
2. **Workspace crates are the layers.** `domain` <- `application` <- `adapters` / `http`
   <- `server`. The compiler replaces `import-linter`.
3. **Parity has two proofs.** Each Python test is ported to Rust, and a differential
   harness sends the same requests to both services on identical databases and compares
   status, headers that clients use, and body.
4. **One unit of work per request.** Repositories share a lazily opened transaction that is
   committed by the handler and rolled back on drop, as `session_scope` does today.
5. **Empty is not unset.** Compose passes unset secrets as `""`. Python then builds the real
   adapter, which fails closed. Treating `""` as unset would select mocks, so secrets
   keep `Some("")`.
6. **Seed content is data**, read only by the seed command and never held by the server.
7. **Baseline migration.** `0001_baseline.sql` is the dump of a database built by Alembic.
   At `202606260030` it is recorded as applied; at any other Alembic revision the service
   refuses to migrate.
8. **Validation comes from the contract.** Requests are checked against the embedded OpenAPI
   document by one module, which reproduces FastAPI's 422 bodies for every operation. 3523
   recorded cases prove it.

## Accepted differences

- Malformed JSON is still a 422 `json_invalid`, but the parser's wording and position differ,
  and an anonymous caller of a protected route gets 401 first.
- Request bodies over 64 MiB are refused; Python had no limit.
- A course deadline sent without an offset is taken as UTC, where Python answers 500 or uses its
  host's zone. One sent with another offset is answered in UTC.
- `/media` files carry `Last-Modified` but no `ETag`.
- A wrong method on a literal path such as `/courses/me` can answer 405 where Python matched
  `/courses/{slug}`.
- Redirects of paths with a trailing slash are relative. Python names `http://` behind the proxy.
- Failures of YouTube and web search answer 503 where Python sometimes answers 500, and their texts
  are shorter.
- Text extracted from PDF and XLSX attachments differs in blank lines and trailing blanks.
- `SENTRY_PROFILES_SAMPLE_RATE` is accepted and has no effect: the Rust SDK integration does not
  profile.
- The SMTP server's certificate is verified on STARTTLS. A relay with a self-signed one fails.

## Deliberate fixes

- Simultaneous requests cannot pass a quota together, lose a quiz attempt or award one
  certificate twice.
- A refused upload batch leaves no files behind.
- Licence e-mails are sent after the order is committed, and payment payloads are not logged.
- On shutdown, unfinished translation jobs return to the queue.
- `academy-backup restore` gives each quiz to its own lesson. Python shifts quizzes when a quiz
  lesson has none.

## Defects kept, to fix after cutover

Kept so that both services can be compared. Each fix needs a regression test. Some requests that
deserve a 4xx answer 500: an unknown notebook `type`, a blank course, lesson or post title, a quiz
for an unknown lesson.

## Risks

- **YouTube:** `yt-dlp` and `youtube-transcript-api` track an unstable private API and have
  no maintained Rust equivalent. The adapter matched Python on live transcripts and playlists,
  but must be compared again from the production network, and will need upkeep.
- **PDF output** cannot be byte-identical to ReportLab. Text and layout are compared instead.
- **PDF text extraction** may space words differently from `pypdf`.
- **New courses added to Python during the port** must be re-exported with
  `backend-rs/tools/export_seed.py`; `--check` detects drift.
