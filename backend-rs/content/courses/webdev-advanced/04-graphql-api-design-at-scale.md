# GraphQL & API design at scale

REST is great, but it has two friction points at scale: **over-fetching**
(an endpoint returns more than you need) and **under-fetching** (you must call
several endpoints to build one screen, the "waterfall"). **GraphQL** (and other
approaches) address these.

**GraphQL** exposes a single endpoint and a **typed schema**; the **client asks
for exactly the fields it wants**, in one request:

```graphql
query {
  course(id: 42) {
    title
    lessons { title duration }     # exactly these fields, one round-trip
  }
}
```

- **Pros** — no over/under-fetching; one request for nested data; a strongly-typed,
  self-documenting schema; great for diverse clients (web/mobile) with different
  needs.
- **Cons** — **caching is harder** (it's POST to one URL, not cacheable URLs like
  REST); you can write expensive/nested queries (need depth limits & cost
  analysis); the classic **N+1** resolver problem (solved with **DataLoader**
  batching); more server complexity.

**When to choose what:**

- **REST** — public APIs, simple resources, when HTTP caching/CDN matters, broad
  tooling. Still the default.
- **GraphQL** — complex, nested data with many client shapes (dashboards, mobile +
  web), a large frontend org iterating fast.
- **gRPC** — high-performance **service-to-service** RPC (binary protobuf,
  streaming); not browser-native.

Beyond the style, **good API design** is the same everywhere: clear and
**consistent** naming, **versioning** to evolve without breaking clients,
**pagination** for lists, thoughtful **error formats**, **rate limiting** (System
Design), **idempotency** for retried writes (Distributed Systems), and solid
**docs** (OpenAPI/GraphQL schema). The protocol is a detail; a **predictable,
evolvable contract** between client and server is the real goal.
