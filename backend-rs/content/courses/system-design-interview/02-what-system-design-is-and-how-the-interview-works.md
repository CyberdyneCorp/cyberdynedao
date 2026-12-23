# What system design is and how the interview works

**System design** is the process of defining the architecture, components, and
data flow of a software system so it meets its requirements at scale. The
**system design interview** checks whether you can take a vague, open-ended
prompt and drive it to a sensible, justified architecture.

There is no single right answer - interviewers watch **how you reason** and
**which trade-offs** you make. A reliable structure:

1. **Clarify requirements** - functional (what it does) and non-functional (scale, latency, availability).
2. **Estimate** - users, requests per second, storage, bandwidth (back-of-the-envelope).
3. **Define the API** - the operations clients call.
4. **Sketch the high-level design** - clients, load balancer, services, databases, cache.
5. **Deep-dive** - pick the hard part and detail it.
6. **Discuss trade-offs** - bottlenecks, failure modes, scaling.

```mermaid
graph LR
    A["Clarify requirements"] --> B["Estimate scale"]
    B --> C["Define the API"]
    C --> D["High-level design"]
    D --> E["Deep dive"]
    E --> F["Trade-offs"]
```

The rest of this course is the vocabulary and building blocks you draw on at
step 4 and defend at step 6.
