# The testbench

A **testbench** is the verification environment that surrounds the **DUT** (Design
Under Test — the RTL you're verifying) to **stimulate** it and **check** its
responses. The DUT itself has no idea it's being tested; the testbench drives its
inputs and observes its outputs, all in simulation.

Every testbench, from trivial to UVM-scale, has the same **core jobs**:

```
            ┌──────────── Testbench ────────────┐
 stimulus → │  Driver → [ DUT (RTL) ] → Monitor │ → Checker → pass/fail
            │                ▲                   │     ▲
            │          reference model ──────────┘─────┘
            └────────────── Coverage ────────────────┘
```

- **Generate stimulus** — produce input sequences to exercise the DUT (directed or
  random — next lessons).
- **Drive** the stimulus onto the DUT's input pins, respecting its protocol/timing.
- **Monitor** the DUT's outputs (and inputs), capturing what actually happened.
- **Check** correctness — compare actual outputs against **expected** results. This
  is the heart of verification: **a test that doesn't check is worthless** (it can't
  fail).
- **Measure coverage** — track how much of the design's behaviour you've exercised.

**The reference model (a.k.a. golden model / predictor)** is what makes checking
**self-checking and scalable**: an **independent** implementation of the spec (often
in a high-level language or a behavioural model) that computes what the output
*should* be for each input. The checker compares **DUT output vs reference output**
automatically — so you can run **millions** of random tests without a human eyeballing
waveforms.

**Self-checking is non-negotiable.** Early/naïve testbenches just dump waveforms for
a human to inspect — utterly unscalable and error-prone. A real testbench **decides
pass/fail itself** (reference model + automatic comparison + assertions), so a
regression of thousands of tests reports a clean "PASS" or points at the exact
failing case.

**Verifying at the right level:** **unit/block** testbenches verify one module
thoroughly; **subsystem** and **chip/SoC** testbenches verify integration and
interactions. Bugs are cheapest to find at the **block level**, so thorough block
verification comes first.

The takeaway: a testbench **stimulates, drives, monitors, checks (against a
reference), and covers** — and the **self-checking** reference-model architecture is
what lets verification scale to the millions of tests modern designs demand. You'll
build a minimal self-checking testbench next.
