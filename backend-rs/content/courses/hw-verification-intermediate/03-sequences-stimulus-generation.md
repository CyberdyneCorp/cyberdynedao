# Sequences & stimulus generation

In UVM, **sequences** are where stimulus lives — the **scenarios** you run against
the DUT. The big idea is **transaction-level, reusable, layered** stimulus,
decoupled from how signals are driven.

**The hierarchy:**

- **Sequence item (transaction)** — one operation: a randomizable object with
  fields and **constraints** (a bus write with `addr`, `data`, `size`). You
  randomize at this level.
- **Sequence** — a **procedure** that creates and sends a **series** of items,
  possibly with logic between them ("write then read back and expect a match",
  "send N random packets", "do a reset then a burst"). Sequences **randomize** the
  items they send and can be **constrained** or **directed**.
- **Virtual sequence** — coordinates **multiple** sequences across **multiple
  agents/interfaces** to create **system-level scenarios** (e.g. drive the bus and
  the interrupt line and the config port in a coordinated pattern). The conductor of
  a multi-interface test.

**Why sequences are powerful:**

- **Layering / composition** — small sequences combine into bigger ones; a library
  of reusable sequences (reset, random-traffic, error-injection, corner-case) is
  built up and **reused** across tests and projects.
- **Separation from the driver** — a sequence says *what* transactions to send; the
  **driver** decides *how* to wiggle pins. Change the protocol timing without
  touching the scenarios; reuse scenarios on a different driver.
- **Randomization with control** — a sequence can send fully random items, or
  **steer** them (override constraints, set distributions/weights) to push toward
  rare scenarios that pure randomness reaches slowly. **`randomize() with { ... }`**
  applies in-line constraints per call.

A read-only flavour:

```systemverilog
class burst_seq extends uvm_sequence #(bus_txn);
  task body();
    repeat (10) begin
      bus_txn t = bus_txn::type_id::create("t");
      start_item(t);
      assert(t.randomize() with { addr inside {[0:255]}; kind == WRITE; });
      finish_item(t);            // sent to the driver via the sequencer
    end
  endtask
endclass
```

**Stimulus strategy in practice:** combine **broad random** sequences (blanket the
space), **constrained/steered** sequences (target interesting regions and rare
corners), and **directed** sequences (specific known cases and coverage-hole
fillers). The reusable sequence **library** becomes a project asset — and the engine
that, together with coverage, drives the verification campaign to closure.

The principle to carry: **think in transactions and scenarios, not pins**, build
**reusable, composable** sequences, and **separate stimulus from driving** — so your
verification scales and ports, exactly as UVM intends.
