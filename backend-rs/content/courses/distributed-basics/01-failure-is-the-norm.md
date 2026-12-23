# Failure is the norm

On one machine, failure is all-or-nothing: the program runs or it crashes. In a
distributed system you get the hardest case — **partial failure**: some
components work while others don't, and *you often can't tell which*.

**Why it's unavoidable at scale.** If a single server has 99% uptime, the chance
that **all** of N servers are simultaneously healthy is `0.99^N` — which collapses
as N grows. With hundreds of machines, **something is always broken**. You can't
engineer failure away; you must engineer *around* it.

```plot
{"title": "P(all N nodes healthy) collapses with cluster size (per-node 99%)", "xLabel": "number of nodes", "yLabel": "probability all healthy", "xRange": [1, 200], "yRange": [0, 1], "functions": [{"expr": "0.99^x", "label": "0.99^N", "color": "#dc2626"}]}
```

**The core difficulty: the timeout dilemma.** You send a request and hear
nothing. Is the other node *dead*, or just *slow*, or did your *request* arrive
and only the *reply* got lost? You cannot distinguish these. So you set a
**timeout** — but:

- Too short → you give up on healthy-but-slow nodes (and may retry an operation
  that already succeeded → duplicates).
- Too long → you hang, holding resources, while a truly-dead node wastes your
  time.

There's no perfect timeout; this ambiguity is fundamental.

**The Two Generals Problem** proves a humbling limit: two parties communicating
over an unreliable channel can **never be certain** they've reached agreement —
each acknowledgement itself needs acknowledging, forever. Perfect coordination
over a lossy network is *impossible*; we settle for *high probability* and clever
protocols.

The practical consequences shape everything ahead: design for **retries** (so
make operations **idempotent**), **redundancy** (so one failure isn't fatal),
**failure detection** (timeouts + heartbeats), and **graceful degradation** (do
something useful when a dependency is down). In distributed systems, **failure
isn't an exception path — it's the main path.**
