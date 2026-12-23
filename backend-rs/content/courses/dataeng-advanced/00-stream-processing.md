# Stream processing

Batch processing answers "what happened *yesterday*?" Stream processing answers
"what's happening *now*?" — handling **unbounded** data **continuously**, event by
event, as it arrives. It powers fraud detection, live dashboards, recommendations,
monitoring, and real-time ETL.

The backbone is usually a **distributed log** like **Apache Kafka**: producers
append **events** to **topics** (partitioned, ordered, replayable); consumers read
them at their own pace. Processing engines — **Flink**, **Spark Structured
Streaming**, **Kafka Streams** — run continuous computations over these streams.

**The central complication: two notions of time.**

- **Event time** — when the event **actually happened** (stamped at the source).
- **Processing time** — when your system **gets around to** handling it.

They differ because of network delays, retries, buffering, and offline devices —
so events arrive **late and out of order**. Correct analytics (e.g. "sales per
minute") must use **event time**, not processing time.

**Windows** carve an infinite stream into finite chunks to aggregate:

- **Tumbling** — fixed, non-overlapping (every 1 minute). Each event in exactly
  one window.
- **Sliding** — fixed size, overlapping (last 5 min, updated every minute).
- **Session** — dynamic, grouped by activity with a gap timeout (a user's session
  = events until they're idle for 30 min).

**Watermarks** handle late data: a watermark is the system's assertion "I've
probably now seen all events up to time T," letting it **close** a window and emit
its result — while an **allowed-lateness** policy decides how long to still accept
and incorporate stragglers before discarding them. It's the explicit trade-off
between **latency** (emit results soon) and **completeness** (wait for late
events).

The mindset shift from batch: data is **never complete**, time is **ambiguous**,
and you design around **windows, event-time, and lateness**. You'll implement a
tumbling-window aggregation next.
