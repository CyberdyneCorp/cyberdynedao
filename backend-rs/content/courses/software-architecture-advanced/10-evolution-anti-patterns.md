# Evolution & anti-patterns

Architecture is never "done" - it **evolves** with the system. The job is to keep
it healthy as requirements change, recognise **anti-patterns** before they
metastasise, and refactor deliberately toward a better structure.

## Common anti-patterns

```mermaid
mindmap
  root((Anti-patterns))
    Big Ball of Mud
      no clear structure
      everything coupled
    Spaghetti
      tangled control flow
    God Object
      one class does everything
    Sinkhole layers
      layers that only delegate
    Distributed monolith
      microservices that must deploy together
```

- **Big Ball of Mud** - the most common architecture: no discernible structure,
  pervasive coupling, every change risky. Usually the result of *no* deliberate
  architecture plus time pressure.
- **God Object** - one class/module that knows and does everything (violates
  Single Responsibility).
- **Distributed Monolith** - microservices so coupled they must be deployed
  together: all the cost of distribution, none of the autonomy.

## Why entropy wins by default

```mermaid
flowchart LR
  PRESSURE["Deadline pressure"] --> SHORTCUT["Take a shortcut"]
  SHORTCUT --> COUPLE["Coupling creeps in"]
  COUPLE --> HARDER["Changes get harder"]
  HARDER --> PRESSURE
```

Without active care, structure decays - each shortcut makes the next change
harder, which invites the next shortcut. Breaking the loop requires deliberate,
continuous refactoring.

## Fitness functions: automating architectural goals

A **fitness function** is an automated test that an architectural characteristic
holds - so a violation fails the build instead of rotting quietly.

```mermaid
flowchart TD
  RULE["Architectural rule<br/>(e.g. 'domain must not import infrastructure')"] --> FF["Fitness function<br/>(automated test in CI)"]
  FF --> PASS["Passes -> merge"]
  FF --> FAIL["Fails -> block the PR"]
```

```python
# A dependency fitness function (pytest + a tool like import-linter / pytestarch)
def test_domain_does_not_depend_on_infrastructure():
    violations = imports_from("app.domain", into="app.infrastructure")
    assert violations == [], f"domain leaks into infra: {violations}"
```

Fitness functions can also guard performance budgets, cyclic-dependency rules,
and layering - turning "we agreed not to do X" into something the CI enforces.

## Refactoring toward better architecture

You rarely rewrite; you **evolve** in safe steps, often via the **Strangler Fig**
pattern - grow the new structure around the old, redirect piece by piece, then
remove the old.

```mermaid
sequenceDiagram
  participant C as Client
  participant F as Facade / Router
  participant OLD as Legacy module
  participant NEW as New module
  C->>F: request
  F->>OLD: route (still legacy)
  Note over F,NEW: migrate one capability
  C->>F: request
  F->>NEW: route (now migrated)
  Note over OLD: shrink, then delete
```

## Trade-off analysis as a habit

Every evolution is a trade-off. Make them **explicit**: state the quality
attributes in tension, the options, and the chosen path - then record it as an
ADR.

```mermaid
flowchart LR
  FORCES["Competing forces<br/>(speed vs flexibility, ...)"] --> OPTIONS["Enumerate options"]
  OPTIONS --> SCORE["Score against ranked<br/>quality attributes"]
  SCORE --> CHOOSE["Choose & record (ADR)"]
  CHOOSE --> REVISIT["Revisit as context changes"]
```

> **Practical insight:** you do not fix a Big Ball of Mud with a rewrite - you
> establish boundaries inside it (a seam), add a fitness function so the boundary
> cannot be re-crossed, and strangle the worst parts incrementally. Architecture
> stays healthy through small, enforced, continuous decisions - not heroics.

**Next:** the final check - prove what you have learned across the whole track.
