# Design principles & best practices

Patterns and diagrams help, but a handful of **principles** do the heavy lifting
of keeping code maintainable. Master these and most "good design" follows.

## SOLID

Five object-oriented principles (Robert C. Martin):

- **S** - Single Responsibility: a class should have one reason to change.
- **O** - Open/Closed: open for extension, closed for modification.
- **L** - Liskov Substitution: subtypes must be usable wherever the base type is.
- **I** - Interface Segregation: many small interfaces beat one fat one.
- **D** - Dependency Inversion: depend on abstractions, not concretions.

```mermaid
flowchart TD
  S["S - Single Responsibility"]
  O["O - Open/Closed"]
  L["L - Liskov Substitution"]
  I["I - Interface Segregation"]
  D["D - Dependency Inversion"]
  S --> GOAL["Maintainable,<br/>extensible OO design"]
  O --> GOAL
  L --> GOAL
  I --> GOAL
  D --> GOAL
```

**Dependency Inversion** in a class diagram - the high-level policy depends on an
abstraction, and the detail implements it:

```mermaid
classDiagram
  class ReportService {
    +generate() void
  }
  class Storage {
    <<interface>>
    +save(data) void
  }
  class S3Storage {
    +save(data) void
  }
  ReportService --> Storage : depends on abstraction
  Storage <|.. S3Storage : implements
```

```python
class Storage(Protocol):
    def save(self, data: bytes) -> None: ...


class ReportService:
    def __init__(self, storage: Storage):   # inject the abstraction
        self._storage = storage

    def generate(self) -> None:
        self._storage.save(b"...")
```

`ReportService` never names `S3Storage` - so you can swap in a local or in-memory
store (great for tests) without touching it.

## DRY, KISS, YAGNI

- **DRY** - Don't Repeat Yourself: one authoritative place for each piece of
  knowledge.
- **KISS** - Keep It Simple: prefer the simplest thing that works.
- **YAGNI** - You Aren't Gonna Need It: don't build for imagined futures.

These pull against each other - over-applying DRY can add coupling; YAGNI keeps
you from over-engineering. Balance is the skill.

## Separation of concerns

Each part of the system should address **one concern** (UI, business rules,
persistence). This is the seed of layered, MVC, and hexagonal architectures.

## Coupling and cohesion

- **Coupling** - how much modules depend on each other. Aim for **loose**.
- **Cohesion** - how related the things inside a module are. Aim for **high**.

```mermaid
flowchart LR
  subgraph Bad["High coupling, low cohesion"]
    A1["Module A"] <--> B1["Module B"]
    A1 <--> C1["Module C"]
    B1 <--> C1
  end
  subgraph Good["Loose coupling, high cohesion"]
    A2["Module A"] --> IFACE["interface"]
    B2["Module B"] --> IFACE
  end
```

The goal: **loose coupling, high cohesion**. Modules that change together live
together; modules that change for different reasons stay apart.

> **Practical insight:** when a change forces edits in many unrelated places, you
> have a coupling/cohesion problem - not a tooling one. Apply Single
> Responsibility and Dependency Inversion to break the knot.

**Next:** the first structural pattern - layered (n-tier) architecture.
