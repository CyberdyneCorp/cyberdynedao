# Documenting architecture — C4, ADRs & 4+1

An architecture that lives only in someone's head is a liability. Three
lightweight, complementary tools keep it **legible**: the **C4 model** (a set of
zoom levels for diagrams), **ADRs** (records of decisions), and the **4+1 view
model** (multiple viewpoints).

## The C4 model: four levels of zoom

C4 (Simon Brown) gives diagrams a consistent zoom: **C**ontext -> **C**ontainer
-> **C**omponent -> **C**ode. You draw only the levels you need.

```mermaid
flowchart TD
  L1["1. System Context<br/>(system + users + external systems)"] --> L2["2. Container<br/>(apps, services, DBs)"]
  L2 --> L3["3. Component<br/>(major parts inside a container)"]
  L3 --> L4["4. Code<br/>(classes - usually skip, use UML)"]
```

A **System Context** diagram - the highest zoom, for any stakeholder:

```mermaid
C4Context
  title System Context - Online Shop
  Person(customer, "Customer", "Buys products")
  System(shop, "Online Shop", "Lets customers browse and order")
  System_Ext(payment, "Payment Gateway", "Processes card payments")
  System_Ext(email, "Email Provider", "Sends transactional email")
  Rel(customer, shop, "Browses & orders")
  Rel(shop, payment, "Charges via", "HTTPS")
  Rel(shop, email, "Sends mail via", "SMTP")
```

Zoom one level in - the **Container** view shows the deployable pieces:

```mermaid
flowchart TD
  CUST(["Customer"]) --> SPA["Single-Page App<br/>(browser)"]
  SPA --> API["API Application<br/>(service)"]
  API --> DB[("Database")]
  API --> PAY["Payment Gateway (ext)"]
```

## ADRs: Architecture Decision Records

An **ADR** is a short markdown file capturing one significant decision: its
**context**, the **decision**, and the **consequences**. They are numbered,
immutable, and committed with the code.

```mermaid
stateDiagram-v2
  [*] --> Proposed
  Proposed --> Accepted : team agrees
  Proposed --> Rejected
  Accepted --> Deprecated : better option found
  Deprecated --> Superseded : ADR-NNN replaces it
  Superseded --> [*]
```

A typical ADR template:

```text
# ADR 0007: Use a message broker for order events
## Status: Accepted
## Context
Order events must reach inventory, email, and analytics without coupling.
## Decision
Publish domain events to Kafka; consumers subscribe independently.
## Consequences
+ New consumers need no change to the order service.
- We accept eventual consistency and broker operational cost.
```

## The 4+1 view model

One diagram cannot serve every stakeholder. Kruchten's **4+1** describes a system
from multiple **views**, tied together by **scenarios** (use cases - the "+1").

```mermaid
mindmap
  root((4+1 views))
    Logical
      classes, responsibilities
    Process
      concurrency, runtime
    Development
      modules, packages
    Physical
      deployment, nodes
    Scenarios
      use cases tie it together
```

> **Practical insight:** favour **lightweight, living** docs over a 100-page
> document nobody reads. A C4 context + container diagram and a folder of ADRs
> usually tells a newcomer 90% of what they need - and because ADRs record *why*,
> they stop teams from relitigating settled decisions.

**Next:** keeping architecture healthy over time - evolution and anti-patterns.
