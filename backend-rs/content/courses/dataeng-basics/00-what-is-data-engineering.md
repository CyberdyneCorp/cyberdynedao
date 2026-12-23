# What is data engineering?

**Data engineering** is the discipline of **moving and shaping data** so others
can use it — building the **pipelines** that take raw data from many sources and
deliver clean, reliable, well-structured data to analysts, dashboards, and machine
learning. If data science is cooking, data engineering is the **supply chain,
kitchen, and plumbing** that makes cooking possible.

**Why it exists.** Raw data is messy, scattered, and huge: app databases, event
streams, third-party APIs, log files, spreadsheets — each with different formats,
schemas, and quality. Turning that into something trustworthy and queryable is a
full engineering problem, and most analytics/ML failures trace back to **data**,
not models.

**The data lifecycle** a pipeline manages:

```
Sources → Ingest → Store → Transform → Serve → (Analytics / ML / Dashboards)
            (extract)        (clean, model)     (consume)
```

**Core concepts you'll meet throughout:**

- **Pipeline** — an automated, repeatable flow that moves data through stages.
- **Batch vs streaming** — process data in **scheduled chunks** (e.g. nightly) or
  **continuously** as events arrive. Batch is simpler and cheaper; streaming gives
  freshness. (Both later.)
- **ETL vs ELT** — **E**xtract, **T**ransform, **L**oad — transform *before*
  loading (classic) or *after* loading into a powerful warehouse (**ELT**, the
  modern norm).
- **Idempotency** — re-running a pipeline must not double-count or corrupt data.
  Failures are normal (Distributed Systems track), so reruns must be **safe** —
  the single most important property of a good pipeline.
- **Data warehouse / lake / lakehouse** — where the processed data lives for
  analytics (later lessons).

The data engineer's north star is **reliable, timely, correct data**. The
glamorous part (Spark, streaming, the modern stack) all serves that goal — but the
job is fundamentally about **trustworthy plumbing**: pipelines that run on
schedule, survive failure, and produce data people can stake decisions on. You'll
build real transformations in pandas as you go.
