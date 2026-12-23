# GoF design patterns overview

The **Gang of Four** (GoF) catalog names 23 reusable solutions to recurring
design problems, in three families:

- **Creational** - how objects are made (Factory, Builder, Singleton...).
- **Structural** - how objects are composed (Adapter, Decorator, Facade...).
- **Behavioural** - how objects interact (Observer, Strategy, Command...).

```mermaid
mindmap
  root((GoF Patterns))
    Creational
      Factory Method
      Abstract Factory
      Builder
      Singleton
    Structural
      Adapter
      Decorator
      Facade
      Composite
    Behavioural
      Observer
      Strategy
      Command
      State
```

## Factory Method (creational)

Defer instantiation to a method so callers depend on an abstraction, not a
concrete class.

```mermaid
classDiagram
  class ExporterFactory {
    +create(kind) Exporter
  }
  class Exporter {
    <<interface>>
    +export(data) bytes
  }
  class CsvExporter
  class PdfExporter
  Exporter <|.. CsvExporter
  Exporter <|.. PdfExporter
  ExporterFactory ..> Exporter : creates
```

```python
def create_exporter(kind: str) -> Exporter:
    if kind == "csv":
        return CsvExporter()
    if kind == "pdf":
        return PdfExporter()
    raise ValueError(kind)
```

## Adapter (structural)

Wrap an incompatible class so it fits the interface your code expects -
"convert one interface into another".

```mermaid
classDiagram
  class Target {
    <<interface>>
    +request() Result
  }
  class LegacyService {
    +doOldThing() OldResult
  }
  class LegacyAdapter {
    +request() Result
  }
  Target <|.. LegacyAdapter
  LegacyAdapter --> LegacyService : delegates
```

```python
class LegacyAdapter:           # implements Target, wraps LegacyService
    def __init__(self, legacy: LegacyService):
        self._legacy = legacy

    def request(self) -> "Result":
        old = self._legacy.do_old_thing()
        return adapt(old)      # translate to the expected shape
```

## Strategy and Observer (behavioural)

**Strategy** makes an algorithm interchangeable; **Observer** notifies dependents
when state changes.

```mermaid
classDiagram
  class Checkout {
    -strategy: PricingStrategy
    +total() Money
  }
  class PricingStrategy {
    <<interface>>
    +price(cart) Money
  }
  class RegularPricing
  class BlackFridayPricing
  PricingStrategy <|.. RegularPricing
  PricingStrategy <|.. BlackFridayPricing
  Checkout --> PricingStrategy : uses (swappable)
```

Observer as a sequence - the subject pushes updates to all subscribers:

```mermaid
sequenceDiagram
  participant S as Subject (Cart)
  participant O1 as Observer (Totals)
  participant O2 as Observer (Analytics)
  S->>S: addItem()
  S->>O1: notify(changed)
  S->>O2: notify(changed)
  O1-->>S: ack
  O2-->>S: ack
```

> **Practical insight:** patterns are a **vocabulary**, not a checklist. Reach for
> one when you feel the problem it solves (e.g. "I keep adding `if kind ==`" ->
> Strategy/Factory). Forcing patterns where they are not needed adds ceremony -
> remember KISS and YAGNI.

**Next:** organising the big picture - component and dependency diagrams.
