# Load balancing

A **load balancer** sits in front of your servers and spreads incoming
requests across them. It is what makes horizontal scaling work: clients hit one
address, and the balancer picks a healthy backend.

Common **algorithms**:

- **Round robin** - each server in turn. Simple and even when servers are similar.
- **Least connections** - send to the server with the fewest active requests. Good for uneven request costs.
- **Hashing** - route by a key (for example user id) so a client sticks to one server.

The balancer also runs **health checks** and stops sending traffic to a node
that fails them - this is where availability comes from. At large scale you run
**multiple load balancers** too, so the balancer itself is not a single point
of failure.

```mermaid
graph TD
    C["Clients"] --> LB["Load balancer"]
    LB -->|"round robin"| S1["Server 1"]
    LB --> S2["Server 2"]
    LB --> S3["Server 3"]
    LB --> H["Health checks"]
```

Interview tip: name the algorithm and say the balancer does health checks and
enables both scaling and availability.
