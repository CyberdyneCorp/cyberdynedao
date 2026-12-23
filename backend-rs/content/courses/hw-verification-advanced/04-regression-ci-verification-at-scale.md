# Regression, CI & verification at scale

A real verification environment isn't run once — it's run **continuously, at
massive scale**, as the design and testbench evolve. **Regression** is the
disciplined, automated re-running of the whole test suite to ensure new changes
**don't break** what worked (and to keep accumulating coverage).

**The regression system:**

- **The test suite** — hundreds to thousands of tests: many **constrained-random**
  tests each run with **many random seeds** (each seed explores a different slice of
  the space), plus **directed** tests for specific scenarios.
- **Seeds & reproducibility** — random tests are seeded; a failing run's **seed**
  (and config) lets you **reproduce the exact failure** deterministically to debug
  it. Reproducibility is sacred in verification.
- **Compute farm / grid** — regressions run across **hundreds or thousands of CPUs**
  (on-prem grid or cloud) overnight or continuously — verification is enormously
  compute-hungry.
- **Coverage merge** — every run contributes coverage to the merged database
  (closure, previous lesson).

**Continuous Integration for hardware:**

- Every RTL or testbench **commit** triggers (at least a smoke) regression — catch
  breakage immediately, exactly like software CI (this very platform's "Quality
  gate," applied to hardware).
- **Triage & dashboards** — automated **pass/fail reporting**, **failure
  bucketing** (group failures by likely root cause), and **trend tracking** (pass
  rate, coverage over time) so a team can manage thousands of results.
- **Bisecting** — when a regression starts failing, find the offending commit
  (same idea as `git bisect`).

**Debugging a failure at scale:**

```
fail in regression → grab the seed/config → reproduce locally (deterministic)
→ dump waveforms / use assertions to localize → fix RTL or testbench → re-run
```

**Performance matters** because of the scale: simulation speed, **smart seed/test
selection** (run the tests most likely to find bugs or add coverage first), and
**ranking** (which seeds add the most coverage) all reduce the compute bill and
time-to-closure. For the biggest designs, **emulation/FPGA prototyping** (next
lesson) runs orders of magnitude faster than simulation for long tests.

The organizational picture: verification at scale is a **continuously-running,
reproducible, dashboarded regression machine** on a compute farm — generating
coverage, catching regressions on every commit, and feeding a triage process that
keeps thousands of results manageable. It's as much **infrastructure and process**
as it is testbench code — and it's why verification teams are large and tooling-
heavy. Reproducible seeds + automated regression + coverage merge + triage is the
backbone that gets a complex chip to a confident tape-out.
