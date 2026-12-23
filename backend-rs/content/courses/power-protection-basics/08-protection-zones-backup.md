# Protection zones & backup

A power system is carved into overlapping **protection zones**, each bounded by
the CTs of its circuit breakers. Every piece of equipment — generator,
transformer, bus, line — sits inside a zone whose relays will trip the breakers
on its boundary if a fault occurs there.

```mermaid
flowchart LR
  G["generator"] --- B1["bus 1"]
  B1 --- T["transformer"]
  T --- B2["bus 2"]
  B2 --- LINE["transmission line"]
  subgraph Z1["zone: generator"]
    G
  end
  subgraph Z2["zone: transformer"]
    T
  end
  subgraph Z3["zone: line"]
    LINE
  end
```

Two principles:

- **Overlap.** Adjacent zones overlap around each breaker so there is **no blind
  spot** — every point is covered by at least one zone.
- **Primary vs backup.** The relay closest to the fault is the **primary**
  protection; it should clear first. If it (or its breaker) fails, **backup**
  protection — either *local* (a second relay) or *remote* (the relay one zone
  upstream, after a deliberate time delay) — must clear the fault instead.

Backup is intentionally **slower** and trips **more** of the system. That is the
price of the guarantee that *some* relay always clears the fault. The
**coordination time interval** (typically 0.2–0.4 s) is the margin we leave so
the primary always gets its chance before the backup acts.

**Next:** the devices that physically interrupt the current.
