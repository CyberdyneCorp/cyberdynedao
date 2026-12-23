# What is software architecture

**Software architecture** is the set of *significant decisions* about how a
system is organised: its major components, how they relate, and the principles
that govern their design and evolution. It is the stuff that is **hard to change
later** - so it deserves deliberate thought up front.

## Architecture vs. design

The line is fuzzy, but a useful rule of thumb:

- **Architecture** - the high-level, structural, hard-to-reverse decisions:
  "we will use a layered backend with a relational database and a message
  queue", "the UI talks to the server over REST".
- **Design** - the lower-level, localised decisions inside a component: which
  class implements an interface, how a method is written, which loop to use.

Architecture is about **structure and trade-offs**; design is about
**implementation detail**.

```mermaid
flowchart TD
  ARCH["Architecture<br/>(structure, trade-offs, hard to change)"]
  ARCH --> C1["Component boundaries"]
  ARCH --> C2["Technology choices"]
  ARCH --> C3["Cross-cutting concerns<br/>(security, logging)"]
  C1 --> DES["Design<br/>(implementation detail, easier to change)"]
  DES --> D1["Class & method design"]
  DES --> D2["Data structures & algorithms"]
```

## Why it matters

A good architecture makes the system's **quality attributes** achievable:

- **Maintainability** - changes stay local; you can reason about one part.
- **Scalability** - the system grows with load.
- **Testability** - components can be exercised in isolation.
- **Reliability & security** - failures and threats are contained.

A poor architecture makes every change risky and slow - the cost of change rises
over time instead of staying flat.

## The architect's concerns

```mermaid
mindmap
  root((Architect's concerns))
    Stakeholders
      Users
      Developers
      Business
    Quality attributes
      Performance
      Security
      Maintainability
    Constraints
      Budget
      Deadlines
      Existing systems
    Trade-offs
      Cost vs speed
      Simplicity vs flexibility
```

An architect balances **stakeholder needs**, **quality attributes**, and
**constraints**, and makes **trade-offs** explicit. There is no perfect
architecture - only one that best fits *this* system's forces.

> **Practical insight:** architecture is not a phase you finish; it is a set of
> decisions you record and revisit. Capture the *why* behind big choices (we will
> see Architecture Decision Records in the Advanced course) so future you - and
> your teammates - understand the trade-offs.

**Next:** the universal language for describing structure - UML class diagrams.
