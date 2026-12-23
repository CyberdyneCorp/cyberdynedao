# What is system design?

**System design** is deciding how the pieces of a software system — servers,
databases, caches, queues, networks — fit together to meet a goal **at scale**,
**reliably**, and **within budget**. Coding solves "does it work?"; system design
solves "does it still work with a million users, when a server dies, on a
budget?"

Every design starts by pinning down two kinds of requirements:

- **Functional** — *what* the system does. "Users can post a photo." "A short
  URL redirects to the original." These become your API.
- **Non-functional** — *how well* it must do it. **Scale** (how many users/QPS?),
  **latency** (how fast?), **availability** (how much downtime is acceptable?),
  **consistency** (must everyone see the same data instantly?), **durability**
  (can we ever lose data?), and **cost**.

The non-functional requirements drive every interesting decision. "100 users"
and "100 million users" are completely different systems even if the feature
list is identical.

Two ideas to internalise up front:

- **There are no right answers, only trade-offs.** Faster usually costs more;
  stronger consistency usually costs latency or availability. Your job is to make
  the trade-offs *deliberately* and justify them against the requirements.
- **Design top-down, then drill in.** Sketch the boxes (client → load balancer →
  app servers → cache → database), agree on the API and data model, *then*
  zoom into the hard parts (the database that won't fit on one machine, the
  endpoint that's 100× hotter than the rest).

The rest of this track gives you the building blocks and the numbers to reason
about them.
