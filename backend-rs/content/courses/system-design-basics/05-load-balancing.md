# Load balancing

A **load balancer (LB)** sits in front of your app servers and spreads incoming
requests across them. It's what makes horizontal scaling usable: clients hit one
address, the LB picks a healthy backend. (You met LBs in the Networking track —
here's the design view.)

**What it buys you:**

- **Scalability** — add servers behind the LB transparently.
- **Availability** — **health checks** route around dead/slow backends.
- **Flexibility** — rolling deploys, A/B routing, draining a node for
  maintenance.

**Where it operates:**

- **Layer 4** (transport) — balances by IP/port, blind to content. Fast, cheap.
- **Layer 7** (application) — reads HTTP, so it can route by **path/host/header**
  (`/api` → API servers, `/img` → image servers), terminate TLS, and do
  sticky sessions. More work, more power.

**How it chooses a backend:**

- **Round-robin** — next server in rotation. Simple; ignores load.
- **Least-connections** — the server with the fewest active requests. Better when
  requests vary in cost.
- **Weighted** — bigger servers get more traffic.
- **Hashing** (by client IP or key) — the *same* client/key always lands on the
  *same* server — essential for cache locality and sticky sessions (and the seed
  of **consistent hashing**, next course).

The LB itself must not become the single point of failure — production setups run
**redundant LBs** (active/passive or via DNS/anycast, as you saw with CDNs). You'll
simulate the routing strategies next.
