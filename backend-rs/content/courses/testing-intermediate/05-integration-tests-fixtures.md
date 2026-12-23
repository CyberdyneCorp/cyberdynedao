# Integration tests & fixtures

Unit tests prove pieces work; **integration tests** prove they work *together* —
your code with a real database, two services over HTTP, the ORM against an
actual schema. They catch the bugs that live in the seams: wrong SQL, mismatched
serialisation, misconfigured wiring.

The challenge is **managing external state** reliably:

- **Fixtures** — set up the needed state before a test and tear it down after,
  so every test starts clean and independent.
- **Test databases** — a real-but-disposable DB: spin one up (often in a
  container), run migrations, seed data, and **roll back or recreate** between
  tests so they don't pollute each other. (An in-memory SQLite is a fast stand-in
  for many cases.)
- **Test containers** — programmatically start real dependencies (Postgres,
  Redis, Kafka) in Docker for the test run, then throw them away.

Keep them honest and maintainable:

- **Isolation** — each test owns its data; never depend on another test's
  leftovers or on run order.
- **Realistic but bounded** — test the real integration, but a *few* well-chosen
  scenarios, not the whole matrix (that's the pyramid — keep these fewer than
  unit tests).
- **Clean up always** — use fixtures' teardown so a failing test doesn't leave
  state that breaks the next one.

Integration tests are slower and more fragile than unit tests, so invest in them
deliberately — enough to trust your wiring, not so many that the suite crawls.
