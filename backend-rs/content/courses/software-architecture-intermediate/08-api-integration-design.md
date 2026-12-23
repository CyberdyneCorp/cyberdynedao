# API & integration design

Most systems are not islands - they expose and consume **APIs**. Designing them
well is an architectural concern: the API is a **contract** that is expensive to
change once clients depend on it.

## Client-server, layered

The web's foundational style is **client-server**: a clear split between the
consumer (client) and the provider (server), often with intermediaries (caches,
gateways) layered between them.

```mermaid
flowchart LR
  CLIENT["Client<br/>(browser / mobile)"] --> GW["API Gateway<br/>(auth, rate limit)"]
  GW --> SVC["Application Service"]
  SVC --> DB["Database"]
  GW --> CACHE["Cache / CDN"]
```

Each layer can be developed, scaled, and secured independently - and the client
need not know how many layers sit behind the gateway.

## REST in a nutshell

**REST** models the API as **resources** (nouns) addressed by URLs, manipulated
with standard **HTTP verbs**, returning standard **status codes**. It is
stateless: each request carries everything needed to process it.

| Verb | Resource | Meaning |
|------|----------|---------|
| `GET` | `/orders` | list orders |
| `POST` | `/orders` | create an order |
| `GET` | `/orders/42` | read order 42 |
| `PUT/PATCH` | `/orders/42` | update order 42 |
| `DELETE` | `/orders/42` | delete order 42 |

```mermaid
sequenceDiagram
  participant C as Client
  participant API as REST API
  participant DB as Database
  C->>API: POST /orders {items}
  API->>DB: INSERT order
  DB-->>API: id = 42
  API-->>C: 201 Created<br/>Location: /orders/42
  C->>API: GET /orders/42
  API->>DB: SELECT
  DB-->>API: row
  API-->>C: 200 OK {order}
```

## Layering inside an API

A well-structured API service still has internal layers - the HTTP edge is thin,
and business rules sit behind it.

```mermaid
flowchart TD
  ROUTE["Route / Controller<br/>(parse, validate, status codes)"] --> UC["Use case / Service"]
  UC --> DOMAIN["Domain rules"]
  UC --> REPO["Repository (data)"]
```

```python
@router.post("/orders", status_code=201)
def create_order(cmd: CreateOrder, svc: OrderService = Depends()):
    order_id = svc.place_order(cmd)        # controller stays thin
    return {"id": order_id}
```

## Design qualities for APIs

- **Consistency** - predictable naming, verbs, and error shapes.
- **Versioning** - evolve without breaking clients (`/v1/`, media types).
- **Idempotency** - safe retries for `PUT`/`DELETE`; idempotency keys for `POST`.
- **Backward compatibility** - add fields, don't remove or repurpose them.

> **Practical insight:** treat the API as a published contract. Document it
> (OpenAPI), version it, and never make a breaking change silently - a consumer
> you cannot see is depending on today's behaviour. The same discipline applies
> to message/event contracts in event-driven systems (Advanced course).

**Next:** weighing competing goals - quality attributes and trade-offs.
