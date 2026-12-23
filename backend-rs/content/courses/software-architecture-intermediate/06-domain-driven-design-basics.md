# Domain-Driven Design basics

**Domain-Driven Design (DDD)** puts the **business domain** at the centre of the
software. Its tactical building blocks give you a vocabulary for modelling rich
domains; its strategic patterns help you split a large system sensibly.

## The tactical building blocks

- **Entity** - has a stable **identity** over time (a `Customer` with an id);
  two entities differ even with identical attributes.
- **Value Object** - defined **only** by its attributes, no identity, immutable
  (a `Money`, an `Address`). Two with the same values are equal.
- **Aggregate** - a cluster of entities/value objects treated as one
  consistency boundary, accessed through a single **aggregate root**.
- **Repository** - a collection-like interface for loading and saving
  aggregates, hiding the database.

```mermaid
classDiagram
  class Order {
    <<aggregate root>>
    -id: OrderId
    +addLine(product, qty) void
    +total() Money
  }
  class OrderLine {
    -product: ProductId
    -qty: int
  }
  class Money {
    <<value object>>
    +amount: Decimal
    +currency: str
  }
  Order *-- OrderLine : owns
  OrderLine --> Money : price
  Order --> Money : total
```

The **aggregate root** (`Order`) is the only entry point: you never reach in and
edit an `OrderLine` directly - you go through the root, which enforces invariants.

## Repositories hide persistence

```mermaid
classDiagram
  class OrderRepository {
    <<interface>>
    +findById(id) Order
    +save(order) void
  }
  class SqlOrderRepository {
    +findById(id) Order
    +save(order) void
  }
  OrderRepository <|.. SqlOrderRepository
```

```python
class OrderRepository(Protocol):
    def find_by_id(self, id: "OrderId") -> "Order": ...
    def save(self, order: "Order") -> None: ...
```

The domain talks to the **interface**; the SQL implementation lives in
infrastructure - exactly the Dependency Inversion we have been building toward.

## Strategic design: bounded contexts

A big domain has different models for the same word. A **bounded context** is a
boundary inside which a model and its **ubiquitous language** are consistent. A
`Customer` in Sales is not the same `Customer` in Support.

```mermaid
flowchart LR
  subgraph Sales["Bounded Context: Sales"]
    s_cust["Customer (credit limit, orders)"]
  end
  subgraph Support["Bounded Context: Support"]
    sup_cust["Customer (tickets, SLA)"]
  end
  Sales <-->|context map:<br/>shared id, translation| Support
```

The **context map** records how contexts relate (shared kernel, customer/supplier,
anti-corruption layer). This is also how you find good **microservice boundaries**
(Advanced course).

> **Practical insight:** start tactical only where the domain is genuinely
> complex - DDD's machinery is overkill for CRUD. The strategic ideas (bounded
> contexts, ubiquitous language) pay off on almost any non-trivial system: agree
> on words, and draw the boundaries before you split the code.

**Next:** how systems talk to each other - API and integration design.
