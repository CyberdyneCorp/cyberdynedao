## Why

Porting the backend to Rust meant reading every use case closely, and that turned
up places where the service was too lenient or answered `500` to input it should
have refused.

## What Changes

- **Chat sessions**: a signed-in user's session opens for that user only. The web
  client starts a new conversation when its stored one no longer opens.
- **Stripe webhook**: a missing signing secret refuses events outside `local` and
  `ci`; delayed payments are fulfilled once paid; partial refunds keep the
  license; a license email that cannot be sent makes Stripe retry.
- **Captcha**: Turnstile without a secret refuses every token.
- **Rate limits**: Compose sets `FORWARDED_ALLOW_IPS`, so limits count visitors
  rather than the reverse proxy.
- **Refused input**: blank course, lesson and blog titles and unknown notebook
  types answer `422`, a quiz for an unknown lesson or an unknown license `404`,
  and a lesson-note id in use by someone else `409`.
- **Academy restore**: a quiz lesson without a quiz no longer shifts the later
  quizzes onto the wrong lessons.

## Impact

- **Operations**: the Stripe endpoint must also send
  `checkout.session.async_payment_succeeded` and
  `checkout.session.async_payment_failed`. No migration.
- **Clients**: a stored session id of another account answers `404`.
- **Rust port**: `backend-rs` behaves the same, and reads `FORWARDED_ALLOW_IPS`
  as uvicorn does.
