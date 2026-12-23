## 1. Backend

- [x] 1.1 Owner check on chat and agent sessions
- [x] 1.2 Webhook verifier selection, delayed payments, refunds, license email failure
- [x] 1.3 Turnstile without a secret refuses every token
- [x] 1.4 Refused input answers 4xx
- [x] 1.5 Academy restore pairs quizzes with their own lessons
- [x] 1.6 A regression test for each

## 2. Frontend

- [x] 2.1 Start a new conversation when the stored one no longer opens

## 3. Operations

- [x] 3.1 `FORWARDED_ALLOW_IPS` in Compose, docs
- [ ] 3.2 Subscribe the Stripe endpoint to the `async_payment_*` events

## 4. Rust port

- [x] 4.1 The same behaviour in `backend-rs`, proven by the differential harness
