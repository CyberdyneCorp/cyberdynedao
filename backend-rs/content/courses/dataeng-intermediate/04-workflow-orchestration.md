# Workflow orchestration

A real data platform runs **hundreds of interdependent tasks** on schedules:
extract from a dozen sources, transform in order, run quality checks, refresh
dashboards — where step C must wait for A and B, and a failure in one shouldn't
silently break everything downstream. **Orchestration** manages this.

The core abstraction is the **DAG** (Directed Acyclic Graph): tasks are **nodes**,
dependencies are **edges**, and "acyclic" means no loops — so there's always a
valid order to run them.

```
extract_orders ─┐
                ├─> transform ─> quality_check ─> load_warehouse ─> refresh_dashboard
extract_users ──┘
```

**Apache Airflow** popularised this (define DAGs in Python); **Dagster** and
**Prefect** are modern alternatives, and **dbt** orchestrates SQL transformations
within the warehouse. What an orchestrator gives you:

- **Scheduling** — run on a cron/interval, or trigger on events/data arrival.
- **Dependency management** — run tasks **in the right order**, parallelise the
  independent ones, and **don't start a task until its inputs are ready**.
- **Retries & alerting** — automatically retry transient failures (with backoff),
  and alert when something truly breaks.
- **Backfills** — re-run the pipeline for **past dates** (e.g. after fixing a bug),
  which is why each run is **parameterised by a date/partition**.
- **Observability** — a UI showing what ran, when, how long, and what failed.

Two principles make orchestrated pipelines robust:

- **Idempotent, parameterised tasks** — each task is keyed to a **partition**
  (usually a date) and **overwrites** that partition's output, so retries and
  backfills are safe and never double-count. This is the operational form of the
  idempotency rule from day one.
- **Atomicity** — a task should fully succeed or leave no partial output (write to
  a temp location, then swap), so a failed run never leaves half-written data.

Orchestration is what turns a pile of scripts into a **dependable, observable,
re-runnable platform** — the backbone that lets a data team sleep at night.
