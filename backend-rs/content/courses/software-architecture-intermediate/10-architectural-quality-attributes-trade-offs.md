# Architectural quality attributes & trade-offs

Architecture is the art of **trade-offs**. You cannot maximise everything at
once, so you decide which **quality attributes** (the "-ilities") matter most for
*this* system, and accept the costs that buys.

## The main quality attributes

```mermaid
mindmap
  root((Quality attributes))
    Performance
      Latency
      Throughput
    Scalability
      Vertical
      Horizontal
    Maintainability
      Modularity
      Readability
    Testability
      Isolation
      Determinism
    Reliability
      Availability
      Fault tolerance
    Security
      Confidentiality
      Integrity
```

- **Scalability** - handle more load. *Vertical* = bigger machine; *horizontal* =
  more machines (needs statelessness).
- **Maintainability** - cheap to change; driven by modularity and low coupling.
- **Testability** - components run in isolation; favoured by dependency inversion.
- **Performance** - latency and throughput under load.

## The trade-offs are real

Improving one attribute often costs another:

```mermaid
flowchart LR
  CACHE["Add caching"] -->|improves| PERF["Performance"]
  CACHE -->|hurts| FRESH["Consistency / freshness"]
  MICRO["Split into microservices"] -->|improves| SCALE["Scalability & autonomy"]
  MICRO -->|hurts| SIMPLE["Operational simplicity"]
  ABSTRACT["More abstraction layers"] -->|improves| FLEX["Flexibility / testability"]
  ABSTRACT -->|hurts| PERF2["Raw performance & simplicity"]
```

There is no free lunch: caching trades freshness for speed; microservices trade
operational simplicity for scalability; abstraction trades raw performance for
flexibility.

## A simple way to decide: scenarios

Make quality attributes **measurable** with scenarios, then evaluate options
against them:

- *"The checkout page must respond in under 300 ms at the 95th percentile with
  1,000 concurrent users."* (performance + scalability)
- *"A new payment provider can be added without changing the order code."*
  (modifiability)

```mermaid
flowchart TD
  SCN["Quality scenario<br/>(measurable)"] --> OPT1["Option A"]
  SCN --> OPT2["Option B"]
  OPT1 --> EVAL["Evaluate cost & risk"]
  OPT2 --> EVAL
  EVAL --> DECIDE["Decide & record (ADR)"]
```

This is the heart of methods like **ATAM** (Architecture Tradeoff Analysis
Method): surface the scenarios, find where attributes conflict, and choose
consciously.

> **Practical insight:** write the top three or four quality attributes down and
> rank them - they drive every structural choice. A design that is "scalable,
> simple, flexible, and fast" with no ranking is a wish, not an architecture.
> When you pick, record *why* (an ADR) so the trade-off is not relitigated monthly.

**Next:** the Advanced course - hexagonal, clean architecture, microservices,
event-driven systems, documentation, and evolution.
