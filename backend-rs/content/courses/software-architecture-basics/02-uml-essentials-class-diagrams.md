# UML essentials — class diagrams

**UML** (Unified Modeling Language) is a standard visual notation for describing
software. The **class diagram** is the most-used UML diagram: it shows the
*static structure* - the classes, their attributes and operations, and the
relationships between them.

## Anatomy of a class

A class box has three compartments: name, attributes, operations. UML uses
visibility markers: `+` public, `-` private, `#` protected.

```mermaid
classDiagram
  class Account {
    -id: int
    -balance: Decimal
    +deposit(amount) void
    +withdraw(amount) bool
    +getBalance() Decimal
  }
```

## The relationships (and their semantics)

This is the part people get wrong - the *kind* of line and arrowhead carries
precise meaning:

- **Inheritance (generalisation)** - "is-a". Hollow triangle arrow.
- **Association** - "uses/knows". A plain line; objects reference each other.
- **Aggregation** - "has-a", **shared** lifecycle. Hollow diamond. The part can
  outlive the whole (a `Team` *has* `Player`s, but players exist without the team).
- **Composition** - "has-a", **owned** lifecycle. Filled diamond. The part dies
  with the whole (an `Order` *owns* its `OrderLine`s).

```mermaid
classDiagram
  Animal <|-- Dog : inheritance (is-a)
  Team o-- Player : aggregation (shared)
  Order *-- OrderLine : composition (owned)
  Order --> Customer : association (knows)

  class Animal {
    +makeSound() void
  }
  class Dog {
    +makeSound() void
  }
  class Team
  class Player
  class Order
  class OrderLine
  class Customer
```

Read it as: a `Dog` *is an* `Animal`; a `Team` *aggregates* `Player`s (shared
lifecycle); an `Order` is *composed of* `OrderLine`s (it owns them); an `Order`
*is associated with* a `Customer`.

## Multiplicity

Numbers on the ends say *how many*: `1`, `0..1`, `1..*`, `*`.

```mermaid
classDiagram
  Customer "1" --> "0..*" Order : places
  Order "1" *-- "1..*" OrderLine : contains
```

"One customer places zero-or-more orders; one order contains one-or-more lines."

## Interfaces and abstract classes

An **interface** is a contract with no implementation; realisation uses a dashed
hollow-triangle arrow.

```mermaid
classDiagram
  class PaymentMethod {
    <<interface>>
    +pay(amount) Receipt
  }
  PaymentMethod <|.. CreditCard : realises
  PaymentMethod <|.. PayPal : realises
```

In code, that interface + two implementations:

```python
from typing import Protocol


class PaymentMethod(Protocol):
    def pay(self, amount: float) -> "Receipt": ...


class CreditCard:
    def pay(self, amount: float) -> "Receipt": ...


class PayPal:
    def pay(self, amount: float) -> "Receipt": ...
```

> **Practical insight:** you do not need to draw every class. Use class diagrams
> to communicate the *interesting* structure - the relationships that are easy to
> get wrong. Getting aggregation vs composition right tells readers about
> ownership and lifecycle, which drives real code (e.g. cascade deletes).

**Next:** modelling behaviour - use-case and sequence diagrams.
