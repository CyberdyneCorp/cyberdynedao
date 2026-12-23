# Clean & Onion architecture

**Onion** (Jeffrey Palermo) and **Clean** (Robert C. Martin) architecture are
close cousins of hexagonal. All three enforce the same **dependency rule** -
dependencies point inward toward the domain - but draw it as concentric rings.

## The rings

```mermaid
flowchart TD
  subgraph L4["Frameworks & Drivers (outermost)"]
    subgraph L3["Interface Adapters (controllers, gateways, presenters)"]
      subgraph L2["Application / Use Cases"]
        subgraph L1["Entities / Domain (innermost)"]
          CORE["Enterprise business rules"]
        end
      end
    end
  end
```

- **Entities / Domain** (centre) - enterprise-wide business rules, the most
  stable code.
- **Use cases / Application** - application-specific rules orchestrating
  entities.
- **Interface adapters** - controllers, presenters, gateways that translate
  between the use cases and the outside.
- **Frameworks & drivers** (outer) - the web, the database, the UI - details.

## The dependency rule, restated

Source-code dependencies point **only inward**. An inner ring never names an
outer ring. Crossing a boundary outward-to-inward uses an interface the inner
ring owns (Dependency Inversion again).

```mermaid
flowchart LR
  DETAILS["Frameworks / DB / Web<br/>(volatile details)"] --> ADAPT["Interface Adapters"]
  ADAPT --> UC["Use Cases"]
  UC --> ENT["Entities (stable)"]
```

The arrow of dependency runs opposite to the flow of control: a request flows
inward at runtime, but at *compile time* the outer layers depend on the inner,
never the reverse.

## Clean vs. Onion vs. Hexagonal

```mermaid
flowchart TD
  GOAL["Same goal:<br/>protect the domain,<br/>dependencies point inward"]
  GOAL --> HEX["Hexagonal:<br/>ports & adapters,<br/>symmetric edges"]
  GOAL --> ONION["Onion:<br/>concentric rings,<br/>domain at centre"]
  GOAL --> CLEAN["Clean:<br/>rings + explicit<br/>use-case layer & screaming structure"]
```

They differ mainly in **vocabulary and emphasis**, not in essence:

- **Hexagonal** - emphasises the symmetry of driving/driven adapters and ports.
- **Onion** - emphasises the domain model at the very centre, services around it.
- **Clean** - adds an explicit use-case (interactor) layer and the idea that the
  folder structure should "scream" the domain, not the framework.

```python
# A clean-architecture interactor depends only on inward abstractions
class PlaceOrder:                          # use case (application ring)
    def __init__(self, orders: OrderRepository):   # port owned inward
        self._orders = orders

    def execute(self, cmd: PlaceOrderCommand) -> OrderId:
        order = Order.create(cmd.items)     # entity (domain ring)
        self._orders.save(order)
        return order.id
```

> **Practical insight:** do not get lost in which name is "correct" - they are
> the same discipline. Pick one vocabulary for your team and apply the dependency
> rule consistently. The payoff is identical: a domain you can test in
> milliseconds and infrastructure you can swap without fear.

**Next:** how big should a service be - monolith vs microservices.
