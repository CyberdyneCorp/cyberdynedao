# Running tests in CI; flaky tests

Tests only protect you if they **run automatically**. **Continuous Integration
(CI)** executes your suite on every push and pull request: check out the code,
install deps, run lint + type-check + tests (+ coverage), and **block the merge**
if anything fails. Pair it with **branch protection** so red code can't reach
`main`. This is the authoritative gate from your Git course — the safety net the
whole team relies on.

CI essentials:

- **Fast feedback** — keep the suite quick (parallelise, cache deps); a 40-minute
  suite gets ignored or bypassed.
- **Deterministic environment** — pin dependency versions and a clean container
  so "works on my machine" disappears.
- **Clear reports** — surface exactly which test failed and why.

**The flaky-test plague.** A *flaky* test passes and fails without code changes —
usually from timing (sleeps, real clocks), test interdependence (shared state,
order), randomness, or network calls. Flakies are corrosive: people start
re-running until green and **stop trusting the suite**, so real failures get
ignored. Treatment:

- **Quarantine** the flaky test (mark it, stop it blocking) and **fix the root
  cause** — inject the clock, control randomness with a seed, remove shared
  state, mock the network.
- **Never** "fix" flakiness with a blanket retry that hides a real race.

A trustworthy CI suite is one where **red always means broken**. Protect that
signal fiercely — it's the foundation of shipping confidently.
