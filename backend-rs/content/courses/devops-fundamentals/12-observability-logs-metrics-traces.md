# Observability - logs, metrics, traces

Once software is running, you need to know **what it is doing and why**.
**Monitoring** asks known questions ("is CPU high? is the site up?");
**observability** is the broader ability to ask *new* questions about a
system from the outside - to debug problems you did not anticipate. It
rests on **three pillars**:

- **Logs** - timestamped records of discrete events ("order 123 failed:
  payment declined"). Great for the detail of *what happened*. Structure
  them (JSON) so they are searchable, not just human prose.
- **Metrics** - numeric measurements over time, aggregated ("requests per
  second", "p99 latency", "error rate"). Cheap to store, ideal for
  dashboards and alerts - the *health at a glance*.
- **Traces** - the path of a single request across services, with timing
  at each hop. In a distributed system, traces show *where* the time (or
  the failure) went.

Metrics tell you **something is wrong**; traces tell you **where**; logs
tell you **what** exactly. You use them together.

On top of the pillars sits **alerting**: rules on metrics that page a
human when something crosses a threshold - but alert on **symptoms users
feel** (error rate, latency), not every internal blip, or people learn to
ignore the pager ("alert fatigue"). A common toolchain: Prometheus
(metrics) + Grafana (dashboards) + a log store + a tracing system like
Jaeger or OpenTelemetry.

```mermaid
graph TD
    APP["Running services"] --> LOGS["Logs what happened"]
    APP --> METRICS["Metrics health over time"]
    APP --> TRACES["Traces where time went"]
    METRICS --> ALERT["Alert on user facing symptoms"]
    ALERT --> ONCALL["Page a human"]
    LOGS --> DEBUG["Debug the details"]
    TRACES --> DEBUG
```

Remember: you cannot operate what you cannot see. Metrics for health and
alerts, traces to localize, logs for the detail - the closing half of the
DevOps loop that feeds the next change.
