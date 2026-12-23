# Layers of protection analysis (LOPA)

**LOPA** is a **semi-quantitative** method that takes a single scenario
(usually a serious one flagged by HAZOP) and asks: **is the existing
protection enough, or do we need more?** It is order-of-magnitude
arithmetic, deliberately simple and conservative.

The logic is a chain. An **initiating cause** happens at some frequency
per year. Each **independent protection layer (IPL)** in the path reduces
the frequency by its **probability of failure on demand (PFD)**. Multiply
them together and compare the resulting **mitigated frequency** to your
**tolerable frequency** for that consequence.

An IPL must be **independent** of the initiating cause and of the other
layers, **effective** at preventing the consequence, and **auditable**.
Typical IPLs and credited PFDs:

```text
Layer                                   Typical PFD    Risk reduction
--------------------------------------------------------------------
Basic Process Control System (as IPL)   1e-1           10x
Operator response to an alarm           1e-1           10x
Relief valve (well maintained)          1e-2           100x
Safety Instrumented Function - SIL 1    1e-1 to 1e-2   10x to 100x
Safety Instrumented Function - SIL 2    1e-2 to 1e-3   100x to 1000x
```

A worked LOPA for the runaway scenario from the HAZOP lesson:

```text
Scenario:  Loss of cooling -> reactor runaway -> vessel rupture, release
Tolerable frequency for this consequence:  1e-5 per year (1 in 100,000 yr)

Initiating cause: coolant pump trips           f = 1e-1 /yr
IPL 1  High-temperature alarm + operator       PFD = 1e-1
IPL 2  Relief valve PSV-103 to flare           PFD = 1e-2

Mitigated frequency = f * PFD1 * PFD2
                    = 1e-1 * 1e-1 * 1e-2
                    = 1e-4 per year

Compare:  1e-4 (achieved)  vs  1e-5 (tolerable)
Gap = factor of 10 too frequent  ->  need ONE more IPL giving 10x

Decision: add a Safety Instrumented Function (SIF).
Required SIF risk reduction >= 10x  ->  PFD <= 1e-1  ->  SIL 1.
```

That last line is the crucial handoff: **LOPA sizes the safety
instrumented function**. The risk-reduction gap becomes the required PFD,
which becomes the **SIL target** for the SIS in the next lesson.

```mermaid
graph LR
    IC["Initiating cause frequency"] --> L1["IPL 1 reduces by its PFD"]
    L1 --> L2["IPL 2 reduces by its PFD"]
    L2 --> MIT["Mitigated frequency"]
    MIT --> CMP{"Below tolerable frequency"}
    CMP -->|"yes"| OK["Protection adequate"]
    CMP -->|"no"| ADD["Add an independent layer or SIF"]
```

Remember: LOPA multiplies an initiating frequency by the PFD of each
independent layer, compares to a tolerable target, and turns any shortfall
into a required risk reduction - the SIL target for an engineered trip.
