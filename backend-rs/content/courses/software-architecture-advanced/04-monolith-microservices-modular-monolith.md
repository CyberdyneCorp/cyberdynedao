# Monolith, microservices & modular monolith

A central architectural decision is **how to slice a system into deployable
units**. The spectrum runs from a single monolith to many fine-grained
microservices, with the **modular monolith** as a pragmatic middle ground.

## The three shapes

```mermaid
flowchart LR
  subgraph Monolith
    M["One deployable<br/>(all modules, one DB)"]
  end
  subgraph Modular["Modular Monolith"]
    A["Module A"] --- B["Module B"] --- C["Module C"]
    note1["One deployable,<br/>strong internal boundaries"]
  end
  subgraph Micro["Microservices"]
    S1["Service A<br/>+ own DB"]
    S2["Service B<br/>+ own DB"]
    S3["Service C<br/>+ own DB"]
  end
```

- **Monolith** - one codebase, one deployable, usually one database. Simple to
  build, test, and deploy; can become a tangled "big ball of mud" without
  internal discipline.
- **Modular monolith** - still one deployable, but with **enforced module
  boundaries** (separate schemas, no reaching across internals). Most of the
  clarity of microservices without the distributed-systems cost.
- **Microservices** - many independently deployable services, each owning its
  data, communicating over the network. Independent scaling and deployment, at
  the price of operational and data complexity.

## Finding service boundaries

Boundaries should follow **bounded contexts** (DDD), not technical layers. A
service that owns a coherent slice of the business is autonomous; one split by
layer ("the database service") couples everyone.

```mermaid
flowchart TD
  DDD["Bounded contexts<br/>(business capabilities)"] --> GOOD["Good service boundary:<br/>owns its data & rules"]
  LAYER["Technical layers<br/>(UI / logic / data)"] --> BAD["Bad service boundary:<br/>chatty, shared DB, coupled"]
```

## The trade-off, made concrete

```mermaid
flowchart LR
  MONO["Monolith"] -->|simpler ops,<br/>harder to scale teams| MID["Modular Monolith"]
  MID -->|extract a module<br/>when a real need appears| MICRO["Microservices"]
  MICRO -->|independent deploy/scale,<br/>distributed complexity| MONO
```

Microservices add network latency, partial failure, distributed transactions,
and deployment overhead. They pay off when teams must deploy and scale
**independently** - not as a default.

> **Practical insight:** start with a **modular monolith**. Keep the modules so
> well-separated (own schema, communicate through interfaces) that you *could*
> extract one into a service when a concrete need arises - independent scaling, a
> separate team, a different release cadence. Distribute reluctantly: the network
> is not free.

**Next:** loosely coupling services through events - event-driven architecture.
