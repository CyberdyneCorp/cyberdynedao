# Safety instrumented systems and SIL

When LOPA says an independent, engineered trip is needed, that trip is a
**Safety Instrumented Function (SIF)**, implemented by a **Safety
Instrumented System (SIS)** and governed by **IEC 61511** (process
industry) and **IEC 61508** (the underlying standard). A SIF is a complete
loop: **sensor -> logic solver -> final element**, for example a
high-pressure transmitter, a safety PLC, and a shutdown valve that isolates
the feed.

Critically, the **SIS is separate from the Basic Process Control System
(BPCS)**. The BPCS runs the plant day to day; the SIS does nothing until a
demand occurs, then acts to bring the process to a **safe state**. Keeping
them separate preserves independence - a failure of the control system
that causes the upset cannot also disable the protection.

**Safety Integrity Level (SIL)** measures how reliable the SIF is, defined
by its **average Probability of Failure on Demand (PFDavg)** for a
low-demand function:

```text
SIL   PFDavg (per demand)      Risk Reduction Factor (RRF = 1/PFDavg)
---------------------------------------------------------------------
 1    1e-1  to 1e-2            10   to 100
 2    1e-2  to 1e-3            100  to 1000
 3    1e-3  to 1e-4            1000 to 10000
 4    1e-4  to 1e-5            10000 to 100000
```

The SIL target comes straight from LOPA: the required risk reduction is
the RRF, and 1/RRF is the PFDavg the loop must achieve. You then verify
the design meets it. A simplified PFDavg for a single (1oo1) subsystem
with a periodic proof test:

```python
# Simplified low-demand PFDavg for one element (1oo1)
# lambda_du = dangerous-undetected failure rate (per hour)
# TI        = proof-test interval (hours)
lambda_du = 5e-7          # per hour (from reliability data)
TI = 8760                 # test once per year, in hours

pfd_avg = lambda_du * TI / 2      # = 0.5 * lambda * TI
rrf = 1 / pfd_avg

print(round(pfd_avg, 5))   # -> 0.00219  (about 2.2e-3)
print(round(rrf))          # -> 457       -> meets SIL 2 (100-1000)
```

Two levers raise SIL: **better components** (lower dangerous failure rate),
**more frequent proof testing** (smaller TI), and **redundant voting**
architectures such as **1oo2** (either of two trips) for availability or
**2oo3** (two of three agree) to tolerate a single failure without spurious
trips. Every SIF also has a defined **proof-test interval** and must be
tested end to end, or its real PFD drifts far above the design value.

```mermaid
graph LR
    SENS["Sensor - pressure transmitter"] --> LOGIC["Logic solver - safety PLC"]
    LOGIC --> FE["Final element - shutdown valve"]
    FE --> SAFE["Process driven to safe state"]
    LOPA["LOPA sets required RRF"] --> SIL["SIL target"]
    SIL --> VER["Verify PFDavg by design and testing"]
```

Remember: a SIF is a sensor-logic-final-element loop, kept independent of
the BPCS; SIL is its reliability tier set by the required risk reduction
and verified through low failure rates, redundancy, and proof testing.
