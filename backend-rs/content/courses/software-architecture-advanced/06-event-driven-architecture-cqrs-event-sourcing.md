# Event-driven architecture, CQRS & event sourcing

**Event-driven architecture (EDA)** decouples components by having them
communicate through **events** - "something happened" messages - rather than
direct calls. Producers emit events; consumers react, without the producer
knowing who is listening.

## Events and messaging

```mermaid
flowchart LR
  ORDER["Order Service"] -->|OrderPlaced| BROKER["Message Broker<br/>(Kafka / RabbitMQ)"]
  BROKER --> INV["Inventory Service"]
  BROKER --> MAIL["Email Service"]
  BROKER --> ANALYTICS["Analytics Service"]
```

One `OrderPlaced` event fans out to inventory, email, and analytics. Adding a new
consumer requires **no change** to the order service - the hallmark of loose
coupling.

```mermaid
sequenceDiagram
  participant O as Order Service
  participant B as Broker
  participant I as Inventory
  participant E as Email
  O->>B: publish OrderPlaced(id, items)
  B-->>I: OrderPlaced
  B-->>E: OrderPlaced
  I->>I: reserve stock
  E->>E: send confirmation
```

## Commands vs. events

- **Command** - an *intent*, directed at one handler: `PlaceOrder` ("please do
  this"). May be rejected.
- **Event** - a *fact*, broadcast to many: `OrderPlaced` ("this happened"). Past
  tense, immutable.

## CQRS — Command Query Responsibility Segregation

**CQRS** splits the **write** model (commands that change state) from the
**read** model (queries optimised for display). Each can be modelled and scaled
independently.

```mermaid
flowchart LR
  CMD["Command<br/>(PlaceOrder)"] --> WM["Write Model<br/>(domain, validation)"]
  WM --> STORE[("Write store")]
  WM -->|events| PROJ["Projector"]
  PROJ --> RM[("Read store<br/>(denormalised views)")]
  QRY["Query<br/>(GET /orders)"] --> RM
```

The write side enforces invariants; events update one or more **read models**
shaped exactly for their queries (no joins at read time).

## Event sourcing

Instead of storing current state, **event sourcing** stores the **sequence of
events** and derives state by replaying them. The event log is the source of
truth.

```mermaid
stateDiagram-v2
  [*] --> Empty
  Empty --> Placed : OrderPlaced
  Placed --> Paid : OrderPaid
  Paid --> Shipped : OrderShipped
  Shipped --> [*]
  note right of Paid
    Current state = fold(events).
    Full history is retained.
  end note
```

```python
def replay(events: list[Event]) -> OrderState:
    state = OrderState.empty()
    for event in events:           # fold events into current state
        state = state.apply(event)
    return state
```

Benefits: a complete audit trail, time-travel/debugging, and natural fit with
CQRS projections. Costs: eventual consistency, schema/versioning of events, and
more moving parts.

> **Practical insight:** EDA, CQRS, and event sourcing are **separable** - adopt
> the smallest that solves your problem. Plain events for decoupling are cheap;
> CQRS is worth it when read and write needs truly diverge; event sourcing is the
> heaviest and only pays off when the audit log or temporal queries are
> first-class requirements. Mind **eventual consistency** at every step.

**Next:** making architecture legible - documenting it.
