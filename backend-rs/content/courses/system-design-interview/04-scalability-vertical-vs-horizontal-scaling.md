# Scalability: vertical vs horizontal scaling

**Scalability** is a system's ability to handle growing load. There are two
ways to add capacity:

- **Vertical scaling (scale up)** - give one machine more CPU, RAM, or disk. Simple, but there is a hard ceiling and a single point of failure.
- **Horizontal scaling (scale out)** - add more machines and spread the load. Nearly unlimited, and it survives a node dying, but it needs a load balancer and stateless services.

Most large systems scale **horizontally** because commodity machines are cheap
and the design tolerates failure. The catch: your services should be
**stateless** (keep session and data in a shared store) so any machine can
handle any request.

```text
Vertical:   1 server  -> bigger server (32 GB -> 256 GB RAM)
Horizontal: 1 server  -> 10 servers behind a load balancer

Rough capacity: if one node serves 1,000 req/s,
  10 nodes serve ~10,000 req/s (minus coordination overhead).
```

```mermaid
graph TD
    LB["Load balancer"] --> S1["Server 1"]
    LB --> S2["Server 2"]
    LB --> S3["Server 3"]
    S1 --> DB["Shared data store"]
    S2 --> DB
    S3 --> DB
```

Interview tip: when asked to scale, say **horizontal + stateless + shared
store**, then justify where state lives.
