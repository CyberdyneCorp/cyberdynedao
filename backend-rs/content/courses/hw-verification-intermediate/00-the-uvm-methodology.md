# The UVM methodology

If everyone builds testbenches from scratch, every project reinvents drivers,
monitors, randomization, and reporting — incompatibly. The **UVM (Universal
Verification Methodology)** is a standardized **class library and methodology** (an
Accellera/IEEE standard, written in SystemVerilog) that gives the whole industry a
**common architecture** for building **reusable, scalable** verification
environments. It is *the* dominant methodology for ASIC/SoC verification.

**What UVM provides:**

- **A standard component architecture** — base classes (`uvm_component`,
  `uvm_object`) and a set of roles (driver, monitor, sequencer, agent, scoreboard,
  env — next lesson) so every testbench has the **same recognizable structure**.
  An engineer can move between projects and instantly understand the environment.
- **Reusability** — components are written to be **configurable** and **reused**
  across block → subsystem → chip levels and across projects. A verified UVM agent
  for a bus (AXI, etc.) is reused everywhere that bus appears (this is huge — most
  VIP, Verification IP, is UVM).
- **Separation of concerns** — **stimulus generation** (sequences) is cleanly
  separated from the **driving mechanism**, so you can change *what* you send
  without touching *how* it's sent.
- **A phasing system** — standard simulation **phases** (`build`, `connect`,
  `run`, `report`…) so components construct, connect, and execute in a
  coordinated order.
- **Configuration & factory** — the **config database** passes settings down the
  hierarchy without hard-wiring; the **factory** lets you **override** any component/
  transaction type (e.g. swap in an error-injecting driver) **without editing** the
  existing code — key for reuse and targeted testing.
- **Standard reporting & messaging** — uniform `uvm_info`/`uvm_error` with verbosity
  control.

**The conceptual model:** transactions (high-level `uvm_sequence_item` objects, e.g.
"an AXI write") flow from **sequences** → **sequencer** → **driver** (which converts
them to pin wiggles on the DUT), while a **monitor** observes the pins and
reconstructs transactions for the **scoreboard** and **coverage**. You think and
randomize at the **transaction level**, not the bit level.

```
Sequence (what to send) → Sequencer → Driver → DUT pins
                                                  │
                            Scoreboard ← Monitor ←┘   (+ Coverage)
```

**Why learn it even if you won't write SV today?** UVM encodes **hard-won best
practices** for verification at scale: transaction-level modeling, layered
reusable components, factory-based configurability, and a clean stimulus/driver
split. The *patterns* — not the syntax — are the value, and they reappear in any
serious verification environment. The next lesson breaks down the components; the
labs model a scoreboard and coverage in Python.
