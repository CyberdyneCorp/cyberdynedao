# Functional coverage

Constrained-random testing creates a crucial question: **"are we done yet?"** You've
run ten million random cycles — but did they actually exercise the **features and
corner cases** that matter, or just hammer the easy paths? **Functional coverage**
answers this: it **measures what you've verified** against a plan, turning "we ran a
lot of tests" into "we exercised these specific behaviours."

**Two kinds of coverage, often confused:**

- **Code coverage** — *automatic*, measures which **RTL lines/branches/toggles/FSM
  states** the tests executed. Necessary but **not sufficient**: 100% code coverage
  just means every line ran, **not** that every *interesting scenario* was tested
  (you can execute a line with only boring inputs).
- **Functional coverage** — *you define it*, measures whether **specific functional
  scenarios** happened: every opcode, every burst length, FIFO full **and** empty,
  every error type, key **combinations**. This captures **intent** from the spec —
  it's the real "are we done" metric.

**How functional coverage is modeled (SystemVerilog `covergroup`):**

- **Coverpoint** — a variable/event to track, divided into **bins** (value ranges or
  specific values). E.g. `opcode` with a bin per opcode; `length` binned into
  small/medium/large.
- **Cross coverage** — the **combination** of coverpoints: not just "every opcode
  was used" and "every length was used," but "**every opcode at every length**" —
  catching interaction bugs. Crosses are where the real corner cases hide.
- **Coverage %** — bins hit ÷ total bins. **Coverage holes** are bins never hit —
  the precise list of what you still need to test.

```systemverilog
covergroup alu_cg;
  cp_op:  coverpoint txn.op;                 // bins: ADD, SUB, AND, OR
  cp_amt: coverpoint amount { bins z={0}; bins sm={[1:7]}; bins lg={[8:15]}; }
  cross cp_op, cp_amt;                        // every op x every magnitude
endgroup
```

**The coverage-driven loop** (the engine of modern verification):

```
run constrained-random  →  measure functional coverage  →  find holes
   →  add directed tests / steer constraints to hit them  →  repeat until closed
```

This is **coverage-driven verification (CDV)**: randomness does the bulk, coverage
tells you what's missing, and you target the gaps — until coverage **closes** at the
goal (often near 100% of the planned bins). Coverage is also the basis of the
**verification plan (vplan)** — the agreed list of features/scenarios that *must* be
covered for sign-off.

The mental model: **functional coverage is your map of "tested vs untested"** in the
space of *intended behaviour*. Without it, constrained-random is firing blind; with
it, you have a **measurable, plannable** path to "done." You'll build a coverage
model with a cross next.
