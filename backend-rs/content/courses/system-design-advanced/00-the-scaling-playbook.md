# The scaling playbook

Most large web systems converge on the **same layered shape**. Knowing it lets
you start any design from a sensible default and then justify deviations.

```
Clients
   │
[ DNS / Anycast ]          → send users to the nearest region
   │
[ CDN ]                    → serve static & cacheable content at the edge
   │
[ Load Balancer ]          → spread requests across app servers (health-checked)
   │
[ Stateless App Servers ]  → scale horizontally; hold no local state
   │            │
[ Cache ]   [ Message Queue ] → hot data in RAM; slow work done async by workers
   │
[ Database tier ]          → replicated + sharded; read replicas for reads
   │
[ Object storage ]         → files/blobs (S3), often fronted by the CDN
```

**The order you reach for these as load grows:**

1. **One server** → split the app and database onto separate machines.
2. **Add a cache** → kill repeated reads; biggest win for least effort.
3. **Add read replicas** → scale reads; route writes to the leader.
4. **Add a CDN** → offload static/edge content, cut latency globally.
5. **Add a load balancer + more app servers** → scale the stateless tier.
6. **Shard the database** → when one DB can't hold the data or write load.
7. **Add queues + workers** → push slow/spiky work off the request path.

**Cross-cutting concerns** apply at every layer: **monitoring/metrics**,
**redundancy** (no single point of failure — N+1 everything), **graceful
degradation** (shed non-essential features under load rather than fall over), and
**autoscaling**. The art is applying each step *only when the numbers demand it* —
premature sharding or microservices add complexity you'll pay for daily.
