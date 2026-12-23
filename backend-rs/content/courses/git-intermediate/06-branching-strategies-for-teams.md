# Branching strategies for teams

How a team uses branches shapes how smoothly it ships. The main approaches:

**GitHub Flow** (simple, most common) — `main` is always deployable. Branch per
change → PR → review → merge → deploy. Short-lived branches, continuous
delivery. Great default for web apps and small/medium teams.

**Trunk-Based Development** — everyone integrates to `main` (trunk) very
frequently (at least daily), often behind **feature flags** for unfinished work.
Minimises long-lived branches and merge hell; pairs with strong CI. Favoured by
high-velocity orgs.

**Git Flow** — structured branches: `main` (releases), `develop` (integration),
plus `feature/*`, `release/*`, `hotfix/*`. Powerful for scheduled releases and
multiple supported versions, but heavyweight — often overkill for continuous web
deployment.

The trends that matter regardless of model:

- **Short-lived branches** — the longer a branch lives, the worse the merge.
- **Small, frequent PRs** — easier to review, faster to ship.
- **Protected `main`** — require PR review + green CI before merge.
- **Keep `main` releasable** — never leave it broken.

Pick the lightest model that fits your release cadence; complexity should serve
the team, not the other way around.
