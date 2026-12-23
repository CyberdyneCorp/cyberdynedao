# Consistency and the CAP theorem

When data lives on many nodes, they can disagree. The **CAP theorem** says that
during a **network partition** (P) a distributed system must choose between:

- **Consistency (C)** - every read sees the latest write (or an error).
- **Availability (A)** - every request gets a non-error response, even if possibly stale.

Since partitions **will** happen, the real choice is **CP** (refuse or block to
stay correct) vs **AP** (stay up, allow temporary staleness).

Related idea: **strong** vs **eventual** consistency.

- **Strong** - after a write, all reads see it immediately. Needed for balances, inventory, bookings.
- **Eventual** - replicas converge "soon". Fine for likes, view counts, feeds - and it is what lets systems stay highly available.

```text
Bank balance      -> strong consistency (CP-leaning): never show wrong money
Social feed likes -> eventual consistency (AP-leaning): a stale count is fine
```

```mermaid
graph TD
    P{"Network partition"} -->|"choose C"| CP["Consistent, may reject requests"]
    P -->|"choose A"| AP["Available, may be stale"]
```

Interview tip: state which of consistency or availability the feature needs,
then justify CP vs AP - this is one of the most common follow-up questions.
