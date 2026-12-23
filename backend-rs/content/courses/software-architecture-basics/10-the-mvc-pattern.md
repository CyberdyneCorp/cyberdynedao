# The MVC pattern

**Model-View-Controller (MVC)** is a classic pattern for separating an
application into three responsibilities, so presentation logic and business
logic do not tangle together. It originated in Smalltalk and underpins most web
frameworks today.

## The three parts

- **Model** - the data and business rules. Knows nothing about the UI.
- **View** - the presentation. Renders the model; knows nothing about business
  rules.
- **Controller** - the glue. Handles input, updates the model, selects the view.

```mermaid
classDiagram
  class Controller {
    +handleRequest(input) void
  }
  class Model {
    -state
    +update(data) void
    +getState() State
  }
  class View {
    +render(model) Html
  }
  Controller --> Model : updates
  Controller --> View : selects
  View --> Model : reads
```

## The flow of a request

```mermaid
sequenceDiagram
  actor U as User
  participant C as Controller
  participant M as Model
  participant V as View
  U->>C: action (e.g. submit form)
  C->>M: update(data)
  M-->>C: new state
  C->>V: render(model)
  V->>M: read state
  V-->>U: HTML response
```

The controller never holds business rules (those live in the model) and never
generates HTML (that is the view's job). Each part can change independently.

## MVC on the web

Web MVC differs slightly from the original (the server is stateless between
requests, and the "view" is usually a template):

```mermaid
flowchart LR
  REQ["HTTP request"] --> ROUTER["Router"]
  ROUTER --> CTRL["Controller"]
  CTRL --> MDL["Model (domain + data)"]
  MDL --> CTRL
  CTRL --> VW["View (template)"]
  VW --> RESP["HTTP response (HTML/JSON)"]
```

A minimal sketch:

```python
class OrderController:
    def __init__(self, orders: "OrderModel"):
        self._orders = orders

    def show(self, order_id: int) -> str:
        order = self._orders.find(order_id)     # talk to the model
        return render_template("order.html", order=order)   # pick the view
```

## Why MVC

- **Separation of concerns** - test the model without a browser; restyle the view
  without touching rules.
- **Parallel work** - designers on views, developers on models.
- **Reuse** - one model, many views (web, API, mobile).

> **Practical insight:** keep controllers **thin** and models **rich**. A common
> failure is the "fat controller" that grows business logic - push that logic
> down into the model (or a service the model uses). The next course shows MVVM
> and MVP, which refine the same separation for richer client UIs.

**Next:** the Intermediate course - MVVM, GoF patterns, dependencies, DDD, APIs,
and quality attributes.
