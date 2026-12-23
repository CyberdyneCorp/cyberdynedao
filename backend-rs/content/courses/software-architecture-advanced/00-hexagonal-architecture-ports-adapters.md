# Hexagonal architecture (Ports & Adapters)

**Hexagonal architecture** (Alistair Cockburn's *Ports and Adapters*) puts the
application core at the centre and pushes every external concern - UI, database,
message bus - to the edges, where they plug in through **ports** and **adapters**.
The goal: the core knows nothing about the outside world.

## Ports and adapters

- **Port** - an interface defined by the core describing *what it needs* or
  *what it offers*. Technology-agnostic.
- **Adapter** - a concrete implementation of a port that speaks a specific
  technology (HTTP, SQL, Kafka).

Two kinds:

- **Driving (primary) adapters** - they *call into* the core (a REST controller,
  a CLI, a test). They use **inbound ports** (use-case interfaces).
- **Driven (secondary) adapters** - the core *calls out to* them (a database, an
  email service). They implement **outbound ports**.

```mermaid
flowchart LR
  subgraph Driving["Driving side (primary)"]
    REST["REST Controller"]
    CLI["CLI"]
    TEST["Test harness"]
  end
  subgraph Core["Application Core (domain + use cases)"]
    INPORT(["inbound port:<br/>PlaceOrder"])
    APP["Use cases + Domain"]
    OUTPORT(["outbound port:<br/>OrderRepository, Mailer"])
  end
  subgraph Driven["Driven side (secondary)"]
    DB["SQL Adapter"]
    SMTP["SMTP Adapter"]
  end
  REST --> INPORT
  CLI --> INPORT
  TEST --> INPORT
  INPORT --> APP
  APP --> OUTPORT
  OUTPORT --> DB
  OUTPORT --> SMTP
```

## The dependency rule

All dependencies point **inward**, toward the core. The core depends on
**nothing** external - adapters depend on the core's ports, never the reverse.

```mermaid
flowchart TD
  ADAPTERS["Adapters (HTTP, SQL, SMTP)"] --> PORTS["Ports (interfaces)"]
  PORTS --> CORE["Core (domain + use cases)"]
```

In code, the outbound port lives with the core; the adapter implements it:

```python
# core/ports.py - owned by the application core
class OrderRepository(Protocol):
    def save(self, order: "Order") -> None: ...


# adapters/sql.py - infrastructure, depends inward on the port
class SqlOrderRepository:           # implements OrderRepository
    def save(self, order: "Order") -> None:
        ...                          # talk to the database here
```

## Why it pays off

```mermaid
sequenceDiagram
  participant T as Test (driving adapter)
  participant UC as PlaceOrder (core)
  participant FAKE as InMemoryRepo (driven adapter)
  T->>UC: placeOrder(cmd)
  UC->>FAKE: save(order)
  FAKE-->>UC: ok
  UC-->>T: OrderId
```

Because the core only knows ports, you can run it with a **fake** repository in
tests, a **SQL** one in production, and a **REST** or **CLI** driver on top -
swapping technology without touching a line of business logic.

> **Practical insight:** the litmus test for hexagonal done right - can you delete
> the web framework and the database and still compile and unit-test the core? If
> an `import` of your ORM or HTTP library appears inside the domain, a dependency
> is pointing the wrong way.

**Next:** the same idea, layered in rings - Clean and Onion architecture.
