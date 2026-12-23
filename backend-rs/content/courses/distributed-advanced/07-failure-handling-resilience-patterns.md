# Failure handling & resilience patterns

Knowing failure is the norm, mature distributed systems bake in **patterns** that
turn inevitable faults into non-events. The toolkit:

- **Failure detection** — **heartbeats** and **timeouts** to suspect dead nodes;
  **phi-accrual** detectors output a *suspicion level* instead of a binary
  up/down, adapting to network conditions. Remember: detection is **suspicion**,
  never certainty (you can't tell dead from slow).

- **Retries with backoff + jitter** — retry transient failures, but **exponential
  backoff** (wait 1s, 2s, 4s…) avoids hammering a struggling service, and **random
  jitter** prevents the **thundering herd** where all clients retry in lockstep
  and synchronise into repeating spikes. Pair retries with **idempotency** so they
  don't double-apply.

- **Circuit breakers** — after too many failures to a dependency, **trip** the
  breaker and fail fast (don't pile requests onto a dying service); periodically
  send a trial request and **close** the breaker when it recovers. Prevents
  **cascading failure**, where one slow service exhausts everyone's threads/
  connections and takes the whole system down.

- **Bulkheads** — isolate resources (separate thread/connection pools per
  dependency) so one overloaded component can't sink the rest — like watertight
  compartments in a ship.

- **Timeouts everywhere & load shedding** — never wait forever; under overload,
  **shed** or **degrade** (serve cached/partial results) rather than collapse.

- **Idempotency & dedup** — the safety net under *all* retry-based patterns.

- **Observability** — distributed **tracing** (follow one request across
  services), **metrics**, and structured **logs**, because in a distributed system
  you can't attach a debugger to "the program." You can only operate what you can
  **see**.

The throughline of the whole track: you **cannot prevent** partial failure, lost
messages, or clock skew — so you **design for** them. Replicate for redundancy,
use **quorums/consensus** where you need one truth, **CRDTs/gossip** where you can
stay coordination-free, make everything **idempotent**, detect failures with
timeouts, and contain blast radius with breakers and bulkheads. That mindset —
**embrace failure, engineer around it** — is what separates systems that survive
the real world from those that don't.
