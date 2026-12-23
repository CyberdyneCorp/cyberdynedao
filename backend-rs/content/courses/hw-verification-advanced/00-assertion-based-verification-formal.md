# Assertion-based verification & formal

**Assertions** are executable statements of **what must always (or never) be true**
about a design — embedded in the RTL or testbench and checked **continuously**.
**Assertion-Based Verification (ABV)** uses them to catch bugs **at their source**,
the instant a rule is violated, instead of only seeing a wrong output much later.

**SystemVerilog Assertions (SVA)** come in two forms:

- **Immediate assertions** — checked like a procedural `if` at a point in time.
- **Concurrent assertions** — **temporal** properties checked over **clock cycles**,
  the powerful kind. They express sequences across time:

```systemverilog
// "Every req must be granted within 1 to 3 cycles" (a temporal property)
property p_req_grant;
  @(posedge clk) req |-> ##[1:3] grant;
endproperty
assert property (p_req_grant) else $error("req not granted in time");
```

`|->` is "implies," `##[1:3]` is "1 to 3 cycles later." Assertions encode protocol
rules, handshakes, FIFO never-overflow, one-hot states, "X never propagates," etc.

**Why assertions are so valuable:**

- **Catch bugs at the source** — fire the moment the rule breaks, pinpointing the
  cause (not 10,000 cycles downstream at the output).
- **Document intent** — an assertion *is* a precise, checkable statement of the
  spec/protocol.
- **Double as coverage** — **cover properties** measure whether interesting
  **sequences** actually occurred.
- **Reusable** — protocol **assertion IP** (e.g. for AXI) checks correctness
  wherever the protocol appears.

**Formal verification** takes assertions further: instead of *simulating* stimulus,
a **formal tool mathematically PROVES** (via model checking) that a property holds
for **all possible** inputs and states — or produces a **counterexample** (a
specific trace that violates it). This is **exhaustive** within its scope — no test
vectors, no coverage holes, complete proof — which simulation can never achieve.

- **Strengths:** exhaustive proof of properties; finds the corner case no random
  test would hit; great for control logic, arbiters, protocols, FIFOs, and proving
  the **absence** of a bug.
- **Limits:** **state-space explosion** (can't formally prove huge datapaths
  directly), needs skilled property writing, and proving "no bug" requires the right
  properties (and **constraints/assumptions** on inputs, or you get false
  counterexamples).

**The modern combination:** **dynamic** simulation (constrained-random + coverage,
the previous course) for broad system behaviour, **plus** assertions everywhere to
localize bugs, **plus** **formal** on the tricky control blocks where exhaustive
proof is feasible and most valuable. Each covers the others' weak spots.

The advanced mindset: don't just *observe* outputs — **assert the rules** the design
must obey (catching bugs at the source and documenting intent), and where the block
is amenable, **prove** correctness formally rather than sampling it. You'll check a
temporal property over a trace next.
