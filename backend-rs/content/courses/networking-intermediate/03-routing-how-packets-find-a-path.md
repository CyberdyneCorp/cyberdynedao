# Routing: how packets find a path

A **router** decides where to send each packet next, using a **routing table**:
a list of (destination network → next hop). The key rule is **longest-prefix
match** — the most *specific* route wins. Given routes for `10.0.0.0/8` and
`10.1.2.0/24`, a packet to `10.1.2.5` takes the `/24` (more specific).

How tables get filled:

- **Static routing** — a human configures routes. Simple, fine for small/stable
  networks; no automatic failover.
- **Dynamic routing** — routers **talk to each other** and compute paths
  automatically, adapting to failures:
  - **Distance-vector** (RIP) — "tell neighbours your distance to everywhere";
    simple, slow to converge.
  - **Link-state** (OSPF) — every router learns the *whole map* and runs a
    shortest-path algorithm (**Dijkstra**) locally; fast, scalable within an
    organisation.
  - **Path-vector** (BGP) — routing *between* organisations across the Internet
    (Advanced course).

"Shortest" path is by a **cost metric** (hop count, link bandwidth, latency),
not necessarily fewest hops. The classic algorithm link-state protocols use is
**Dijkstra's** — find the lowest-cost path from a source to every other node —
which you'll implement next. Routing is what makes the Internet a *network of
networks*: no router knows the whole Internet, yet packets still find their way.
