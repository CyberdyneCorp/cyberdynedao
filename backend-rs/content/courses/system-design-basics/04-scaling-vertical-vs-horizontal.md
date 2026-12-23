# Scaling: vertical vs horizontal

When one server isn't enough, you have two moves:

- **Vertical scaling (scale up)** — a *bigger* machine: more CPU, RAM, faster
  disk. Simple — no code changes — but it hits a **ceiling** (the biggest box
  money can buy), gets expensive non-linearly, and is a **single point of
  failure**.
- **Horizontal scaling (scale out)** — *more* machines behind a load balancer.
  Effectively unlimited and fault-tolerant (one dies, others carry on) — but it
  forces hard questions: how do requests find a server, and where does **state**
  live?

The key enabler of horizontal scaling is **statelessness**. If each app server
keeps no per-user state in local memory (sessions, uploaded files), then *any*
server can handle *any* request, and you can add/remove servers freely. So you
push state **out** to shared stores:

- **Sessions / cache** → Redis or a distributed cache.
- **Files** → object storage (S3) or a CDN.
- **Data** → the database tier (itself scaled separately).

This **stateless app tier + shared state tier** split is the backbone of almost
every scalable web system.

**Amdahl's law** tempers the optimism: if a fraction *p* of work is
parallelisable, the best speedup on *n* machines is `1 / ((1−p) + p/n)`. Even at
*p* = 0.95, you cap out at 20× no matter how many machines — the **serial part
dominates** at scale. So horizontal scaling isn't free magic; you must minimise
coordination and shared bottlenecks (locks, a single hot database row).

```plot
{"title": "Amdahl's law: the serial part caps speedup (p = 0.95)", "xLabel": "number of machines", "yLabel": "speedup", "xRange": [1, 64], "yRange": [0, 24], "functions": [{"expr": "1 / (0.05 + 0.95 / x)", "label": "1 / ((1−p) + p/n)", "color": "#2563eb"}]}
```

Rule of thumb: **scale up first** (simplest), **scale out when you must** — and
design stateless from day one so scaling out is an option.
