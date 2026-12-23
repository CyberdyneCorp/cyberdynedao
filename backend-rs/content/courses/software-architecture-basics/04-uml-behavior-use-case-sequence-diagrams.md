# UML behavior — use-case & sequence diagrams

Class diagrams show *structure*; **behavioural** diagrams show *what the system
does over time*. Two are essential early on: the **use-case diagram** (what
actors can do) and the **sequence diagram** (how objects collaborate to do it).

## Use-case diagrams

A use-case diagram captures the system's **functional scope**: the **actors**
(users or external systems) and the **use cases** (goals they pursue). It is a
conversation tool with stakeholders, not a design.

```mermaid
flowchart LR
  customer(("Customer")):::actor
  admin(("Admin")):::actor
  subgraph Shop["Online Shop"]
    uc1(["Browse catalog"])
    uc2(["Place order"])
    uc3(["Track shipment"])
    uc4(["Manage products"])
  end
  customer --> uc1
  customer --> uc2
  customer --> uc3
  admin --> uc4
  classDef actor fill:#eef,stroke:#669
```

Relationships between use cases include **«include»** (a use case always uses
another) and **«extend»** (optional, conditional behaviour).

## Sequence diagrams

A **sequence diagram** shows objects exchanging **messages** over time.
Lifelines run top-to-bottom; arrows are calls; dashed arrows are returns. This
is where you reason about *who calls whom* to fulfil a use case.

```mermaid
sequenceDiagram
  actor C as Customer
  participant UI as Web UI
  participant API as OrderService
  participant PAY as PaymentGateway
  participant DB as Database
  C->>UI: click "Place order"
  UI->>API: POST /orders
  API->>DB: save order (PENDING)
  API->>PAY: charge(card, total)
  PAY-->>API: approved
  API->>DB: update order (PAID)
  API-->>UI: 201 Created
  UI-->>C: confirmation page
```

### Alternatives and loops

Combined fragments express control flow: `alt` (alternatives), `opt`
(optional), `loop` (repetition).

```mermaid
sequenceDiagram
  participant API as OrderService
  participant PAY as PaymentGateway
  API->>PAY: charge(card, total)
  alt payment approved
    PAY-->>API: approved
    API->>API: mark order PAID
  else payment declined
    PAY-->>API: declined
    API->>API: mark order FAILED
  end
```

## State diagrams: an object's lifecycle

When a single object moves through **states**, a **state machine** captures the
rules - which transitions are allowed.

```mermaid
stateDiagram-v2
  [*] --> Pending
  Pending --> Paid : payment approved
  Pending --> Failed : payment declined
  Paid --> Shipped : dispatch
  Shipped --> Delivered : arrives
  Delivered --> [*]
  Failed --> [*]
```

> **Practical insight:** pick the diagram to the question you are answering -
> use-case for *scope*, sequence for *collaboration*, state for *lifecycle*. A
> few focused diagrams beat one giant one. Sequence diagrams are especially good
> for spotting a missing error path before you write the code.

**Next:** the principles that keep designs healthy - SOLID and friends.
