# Message queues & async processing

Not everything should happen *during* the request. Sending email, encoding video,
generating thumbnails, updating search indexes — make the user wait for those and
your latency and reliability both suffer. The fix is **asynchronous processing**
via a **message queue**.

A **producer** drops a **message** ("resize photo 123") onto a **queue/broker**
(RabbitMQ, SQS, Kafka); **consumers** (workers) pull and process them on their own
schedule. The request returns immediately; the slow work happens in the
background.

**What queues give you:**

- **Decoupling** — producers and consumers don't know about each other; you can
  change/scale either side independently.
- **Load levelling (buffering)** — a traffic spike fills the queue instead of
  crashing the workers; they drain it at a steady rate. **Backpressure** prevents
  overload.
- **Resilience** — if a worker dies mid-job, the message is redelivered (it isn't
  lost).
- **Elastic scaling** — queue getting long? Add more consumers.

**Two messaging shapes:**

- **Work queue** — each message processed by **one** consumer (task distribution).
- **Pub/Sub** — each message broadcast to **many** subscribers (event fan-out).
  Logs like **Kafka** retain an ordered, replayable event stream — the backbone
  of event-driven architectures.

**The catch — delivery semantics.** Most systems are **at-least-once**: a message
may be delivered **more than once** (e.g. a worker processes it but crashes before
acking). So consumers must be **idempotent** — processing the same message twice
has the same effect as once (use a dedup key / "have I already handled this ID?").
Exactly-once is hard and often faked with idempotency. Designing for *replays and
duplicates* is the price of going async.
