# Performance & load testing

Functional tests ask "is it correct?"; performance tests ask "is it **fast
enough**, and does it **hold up** under load?" The main flavours:

- **Load testing** — expected traffic. Does it meet latency/throughput targets
  at normal and peak volume?
- **Stress testing** — push *past* the limit to find the breaking point and check
  it **fails gracefully** (sheds load, returns errors) rather than collapsing.
- **Spike testing** — sudden surges (a launch, a flash sale).
- **Soak/endurance** — sustained load for hours to surface leaks and slow
  degradation.

Measure the **right numbers**: not the average (which hides pain) but
**percentiles** — p95, p99 latency — because the slowest 1% of requests are
often where users churn and SLAs break. Track throughput (req/s), error rate,
and resource use (CPU, memory, connections) together.

Practical guidance:

- Test against a **production-like environment** with realistic data volumes —
  results from a laptop are meaningless.
- **Define targets first** (SLOs: "p99 < 200 ms at 1k req/s") so a result is
  pass/fail, not vibes.
- Find the **bottleneck** (database, lock, GC, N+1 query), fix, re-test — it's
  iterative.
- Tools: k6, Locust, JMeter, Gatling.

Performance is a feature; bake these tests into CI for critical paths so a
regression is caught before users feel it.
