# Reliability, availability and fault tolerance

Three related but distinct goals:

- **Reliability** - the system does the right thing consistently over time (correct results, no data loss).
- **Availability** - the system is up and answering requests, usually stated as a percentage of uptime.
- **Fault tolerance** - the system keeps working when a component fails.

Availability is measured in **nines**. Each nine cuts allowed downtime by 10x:

```text
Availability   Downtime per year
99%    (two 9s)   ~3.65 days
99.9%  (three 9s) ~8.77 hours
99.99% (four 9s)  ~52.6 minutes
99.999%(five 9s)  ~5.26 minutes
```

You buy availability with **redundancy**: no single point of failure.
Replicate servers, replicate data, and use health checks with automatic
failover so a dead node is replaced without a human.

```mermaid
graph TD
    Q{"Node healthy"} -->|"yes"| A["Serve traffic"]
    Q -->|"no"| B["Health check fails"]
    B --> C["Failover to replica"]
    C --> A
```

Interview tip: tie an availability target to a concrete number (for example
"99.99 percent means under an hour of downtime a year") and back it with
redundancy and failover.
