# MVVM and MVP

MVC separates model, view, and controller - but rich client UIs (desktop,
mobile, single-page apps) pushed the pattern in two directions: **MVP**
(Model-View-Presenter) and **MVVM** (Model-View-ViewModel). Both aim to make the
view **thin and testable**.

## MVP — Model-View-Presenter

The **Presenter** holds all presentation logic and talks to the view through an
**interface**, so the view is a dumb shell you can replace with a test double.

```mermaid
classDiagram
  class View {
    <<interface>>
    +showOrders(items) void
    +showError(msg) void
  }
  class AndroidOrderView {
    +showOrders(items) void
    +showError(msg) void
  }
  class OrderPresenter {
    +loadOrders() void
  }
  class Model {
    +fetchOrders() List
  }
  View <|.. AndroidOrderView
  OrderPresenter --> View : updates via interface
  OrderPresenter --> Model : reads/writes
```

The view forwards events to the presenter; the presenter calls back through the
`View` interface. Because that interface is mockable, presenter logic is fully
unit-testable without a UI framework.

## MVVM — Model-View-ViewModel

MVVM introduces the **ViewModel**: a UI-shaped projection of the model that
exposes observable state and commands. The view **binds** to the ViewModel
(data binding), so there is no manual "update the widget" code.

```mermaid
classDiagram
  class View {
    binds to ViewModel
  }
  class ViewModel {
    +orders: Observable
    +isLoading: Observable
    +loadCommand()
  }
  class Model {
    +fetchOrders() List
  }
  View ..> ViewModel : data binding
  ViewModel --> Model : reads/writes
```

The key arrow is **data binding** (dashed): the view observes the ViewModel and
re-renders automatically when observables change. The ViewModel has **no
reference** to the view at all.

## How they differ from MVC (and each other)

```mermaid
flowchart LR
  subgraph MVC
    c1["View"] --> c2["Controller"] --> c3["Model"]
    c1 -.reads.-> c3
  end
  subgraph MVP
    p1["View (passive)"] <--> p2["Presenter"] --> p3["Model"]
  end
  subgraph MVVM
    v1["View"] -. binding .-> v2["ViewModel"] --> v3["Model"]
  end
```

- **MVC** - controller handles input; the view often reads the model directly.
- **MVP** - the view is **passive**; the presenter drives it through an interface
  (one presenter per view, two-way).
- **MVVM** - the view **binds** to the ViewModel; updates are automatic and the
  ViewModel never knows the view exists.

> **Practical insight:** choose by your platform's tooling. MVVM shines where the
> framework provides data binding (modern web/mobile frameworks, WPF). MVP fits
> platforms without binding. All three share one goal: keep presentation logic
> out of the view so it can be tested - the view should be the thinnest part.

**Next:** the reusable solutions catalog - GoF design patterns.
