# Verification planning & sign-off

Verification only works if it's **planned and measured** — otherwise "are we done?"
becomes a guess and bugs slip to silicon. **Verification planning** and **sign-off**
are the management spine that ties together everything in this track.

**The verification plan (vplan)** — written **early**, from the **specification**,
**before** (or alongside) the testbench:

- **Enumerate features & scenarios** to verify — every function, mode, corner case,
  error condition, and interface, derived from the spec.
- **Map each to a method** — directed test, constrained-random + coverage,
  assertion, or formal proof — and to **coverage points** that measure it.
- **Define sign-off criteria** — the explicit, agreed bar for "done."
- The vplan is **traceable to the spec** (every requirement has verification) and
  **living** (updated as the design/spec evolve).

**Sign-off criteria — the bar for tape-out** typically includes:

- **Functional coverage** at goal (e.g. 100% of planned bins, with **reviewed
  waivers** for unreachable ones).
- **Code coverage** at goal (e.g. ≥ 95–100% line/branch, waivers justified).
- **All tests passing** in regression; **zero open critical bugs**; bug-discovery
  rate **flattened** (few new bugs found despite heavy testing — a key maturity
  signal).
- **Assertions** in place and passing; key properties **formally proven**.
- **Other axes complete**: gate-level, low-power (UPF), timing (STA), DFT fault
  coverage, HW-SW (emulation) — each to its criterion.

**Metrics & maturity tracking** — dashboards trend **coverage over time**, **pass
rate**, and the **bug-discovery curve** (cumulative bugs found). A flattening bug
curve **plus** closed coverage is the strongest evidence verification is converging;
bugs still pouring in means you're **not** done regardless of the calendar.

**The honest limits to communicate:**

- *"Verification can prove the presence of bugs, but not their absence"* (Dijkstra)
  — except where **formal** proves a specific property. Coverage closure means "we
  exercised and checked the **planned** space," not "the design is provably perfect."
- **The plan is only as good as the spec interpretation** — a missing scenario in
  the vplan is a blind spot no amount of coverage will reveal. Review the plan
  adversarially.

The professional throughline of the whole track: verification is a **planned,
measured engineering campaign**, not ad-hoc testing. You **plan** from the spec
(vplan), **execute** with the right mix of methods (directed, constrained-random +
coverage, assertions, formal, emulation, GLS, low-power, DFT), **measure** progress
(coverage + bug curve + pass rate), and **sign off** against explicit, defensible
criteria. That discipline — making "done" a tracked, evidence-backed decision — is
what stands between a design and a multi-million-dollar respin.
