# Component, package & dependency diagrams

Class diagrams zoom into objects; **component** and **package** diagrams zoom
out to the building blocks of a system and the **dependencies** between them -
which is where architecture lives or dies.

## Package diagrams

A **package** groups related types. The arrows show *who depends on whom* - and
the golden rule is **no cycles**.

```mermaid
flowchart TD
  WEB["web<br/>(controllers)"] --> APP["application<br/>(use cases)"]
  APP --> DOMAIN["domain<br/>(entities, rules)"]
  APP --> PORTS["domain.ports<br/>(interfaces)"]
  INFRA["infrastructure<br/>(db, http)"] --> PORTS
  INFRA --> DOMAIN
```

Note that `infrastructure` depends on the **ports** (interfaces) defined near the
domain - it does *not* point the other way. That is the Dependency Inversion
Principle applied at the package level.

## Components and their interfaces

A **component** is a deployable/replaceable unit that exposes **provided**
interfaces and consumes **required** ones (the "lollipop and socket").

```mermaid
flowchart LR
  subgraph OrderSvc["OrderService (component)"]
    OP(["provides: OrdersAPI"])
    OR(["requires: Payments"])
  end
  subgraph PaySvc["PaymentService (component)"]
    PP(["provides: Payments"])
  end
  OR --> PP
  CLIENT["Web Client"] --> OP
```

`OrderService` *requires* `Payments`, which `PaymentService` *provides*. Wiring
the requirement to a provider is the system's composition.

## The Dependency Inversion Principle, structurally

The trick that keeps dependencies pointing the "right" way: high-level modules
and low-level modules **both** depend on an abstraction owned by the high-level
side.

```mermaid
classDiagram
  class BillingService {
    +charge() void
  }
  class PaymentPort {
    <<interface>>
    +pay(amount) Receipt
  }
  class StripeAdapter {
    +pay(amount) Receipt
  }
  BillingService --> PaymentPort : depends on
  PaymentPort <|.. StripeAdapter : implemented by
```

Without DIP, `BillingService` would point at `StripeAdapter` (a hard dependency
on a vendor). With DIP, the arrow flips: the adapter depends on *our* interface.

## Managing dependencies

- **Acyclic** - dependencies form a DAG; cycles make modules un-shippable
  independently and hard to test.
- **Stable abstractions** - things many others depend on should be abstract and
  change rarely.
- **Direction** - point dependencies toward stability and toward your domain.

```mermaid
flowchart LR
  UNSTABLE["volatile detail<br/>(adapters, frameworks)"] --> STABLE["stable abstraction<br/>(domain, ports)"]
```

> **Practical insight:** dependency direction *is* architecture. Tools like
> import-linter (Python) or ArchUnit (Java) can fail your build if a forbidden
> arrow appears - encoding the rules so they cannot rot. If you draw one diagram
> for a codebase, draw the package dependency graph.

**Next:** modelling the business itself - Domain-Driven Design.
