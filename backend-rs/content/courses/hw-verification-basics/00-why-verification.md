# Why verification?

Designing a chip (writing the RTL) is only half the job — arguably the smaller
half. **Functional verification** is the discipline of **proving the design does
what it should** (and *nothing* it shouldn't) **before** it's committed to silicon.
On modern ASIC/SoC projects, verification consumes **60–70%+ of the total effort**
and headcount — it is its own major engineering role, distinct from design.

**Why so much effort? The cost of a bug.**

- A bug found in **simulation** costs minutes to fix.
- A bug found in **FPGA prototype** costs hours/days.
- A bug found **after tape-out**, in fabricated silicon, costs a **respin**:
  **months of delay and millions of dollars** in mask and fab costs — and possibly
  a recall if it ships. (Intel's 1994 FDIV bug cost ~$475M.)

There's no "patch" for a hardware bug in a shipped chip the way there is for
software. So the economic imperative is overwhelming: **find every bug before
silicon.**

**The verification gap.** Design productivity and chip complexity have grown
exponentially (billions of transistors), but verification complexity grows even
**faster** — the number of possible states and interactions explodes
combinatorially. You **cannot** exhaustively test a real design (a 64-bit adder
alone has 2¹²⁸ input combinations). This gap is why verification needs **methodology
and automation**, not ad-hoc testing.

**Design vs verification — separate, adversarial roles:**

- The **designer** writes RTL to implement the spec.
- The **verification engineer** writes an independent environment to **break** it,
  ideally interpreting the **spec** independently (so both don't make the same
  mistake). This independence is a feature — like having a separate test team.

**What verification must establish:**

- **Functional correctness** — matches the specification across all scenarios.
- **Corner cases & error handling** — overflow, resets, illegal inputs, back-to-back
  transactions, full/empty conditions.
- **Completeness** — you've actually *exercised* the design enough to trust it
  (measured by **coverage**, later).

The mindset shift this track teaches: verification is not "run a few tests and see
if it works" — it's a **systematic, measurable campaign** to expose every bug, built
on reusable methodology (UVM), randomization, checking, and coverage. The rest of
the track builds that campaign, starting with the **testbench**.
