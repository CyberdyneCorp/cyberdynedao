# Layered (n-tier) architecture

**Layered architecture** (a.k.a. *n-tier*) organises a system into horizontal
layers, each with a clear responsibility, where each layer depends only on the
one **below** it. It is the most common starting architecture - and the default
for many web apps.

## The classic layers

```mermaid
flowchart TD
  P["Presentation Layer<br/>(UI / controllers / API)"]
  A["Application Layer<br/>(use cases / orchestration)"]
  D["Domain / Business Layer<br/>(rules, entities)"]
  I["Infrastructure / Data Layer<br/>(database, external services)"]
  P --> A
  A --> D
  D --> I
```

- **Presentation** - talks to the outside world (HTTP, CLI, UI).
- **Application** - orchestrates use cases; thin coordination logic.
- **Domain** - the business rules and entities; the heart of the system.
- **Infrastructure** - databases, message queues, third-party APIs.

The **dependency direction** is downward: presentation may call application,
application calls domain, domain uses infrastructure. Higher layers never reach
*up*.

## A request flowing through the layers

```mermaid
sequenceDiagram
  participant UI as Controller (Presentation)
  participant APP as OrderUseCase (Application)
  participant DOM as Order (Domain)
  participant REPO as OrderRepository (Infra)
  UI->>APP: placeOrder(cmd)
  APP->>DOM: Order.create(...)
  DOM-->>APP: order (valid)
  APP->>REPO: save(order)
  REPO-->>APP: ok
  APP-->>UI: OrderId
```

## Open vs. closed layers

A **closed** layer must be passed through (the default - it gives isolation). An
**open** layer may be bypassed (e.g. a shared "services" layer). Closing layers
maximises isolation; opening them trades isolation for fewer hops.

## Strengths and weaknesses

```mermaid
mindmap
  root((Layered))
    Pros
      Simple & familiar
      Clear separation
      Easy to staff by layer
    Cons
      Can become a "layered monolith"
      Changes ripple top to bottom
      Risk of an anemic domain
      Performance: many hops
```

A common smell is the **"sinkhole anti-pattern"**: requests pass straight through
layers that add no value (a controller that just forwards to a repository). If a
layer only delegates, question whether it earns its place.

> **Practical insight:** layered architecture is a fine default, but watch the
> dependency on the database. If your domain layer imports your ORM, business
> rules get coupled to infrastructure. The Advanced course's hexagonal/clean
> styles invert that dependency to keep the domain pure.

**Next:** the pattern that organised the first interactive UIs - MVC.
