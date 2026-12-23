# Latency, throughput & tail latency

Three words people confuse:

- **Latency** — time for *one* request (e.g. 20 ms).
- **Throughput** — requests served *per second* (QPS). They're related but not
  the same — batching can raise throughput while *hurting* latency.
- **Tail latency** — the *slow* requests. You care about **p99** (the 99th
  percentile), not the average, because at scale the tail dominates user
  experience: if one page makes 100 backend calls, it's as slow as the *slowest*
  of those 100 — so a "rare" p99 hits almost every page.

**Latency numbers every engineer should know** (orders of magnitude):

```
L1 cache reference            ~1 ns
Main memory (RAM) reference   ~100 ns
SSD random read               ~16 µs
Read 1 MB sequentially (RAM)  ~3 µs
Read 1 MB from SSD            ~50 µs
Round trip within a datacenter ~0.5 ms
Disk (HDD) seek               ~10 ms
Round trip across continents  ~150 ms
```

The lesson: **memory is ~100,000× faster than a cross-continent round trip.**
This single fact justifies caching, CDNs, and keeping hot data in RAM.

**Latency rises sharply as a server fills up.** Queueing theory: as utilisation ρ
(arrival rate ÷ service rate) approaches 1, waiting time blows up like
`1 / (1 − ρ)` — a server at 90% load has ~10× the response time of one at 0%,
even though it's "only" 90% busy. This is why you **never run servers near 100%**
and why adding a little headroom dramatically improves tail latency.

```plot
{"title": "Response time explodes as utilisation approaches 100%", "xLabel": "utilisation ρ", "yLabel": "relative response time", "xRange": [0, 0.95], "yRange": [0, 20], "functions": [{"expr": "1 / (1 - x)", "label": "1 / (1 − ρ)", "color": "#dc2626"}]}
```

Design implication: to improve the experience you usually attack **p99 and
utilisation**, not the average — shed load, add headroom, cache, and parallelise.
