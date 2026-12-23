# Differential GNSS and RTK

Many of the biggest errors - ionosphere, troposphere, satellite clock and
orbit - are **almost identical for two receivers that are close together**,
because their signals travel through nearly the same atmosphere from the
same satellites. This is the whole idea behind **differential GNSS**.

Put one receiver on a precisely surveyed point (the **base station**).
Because it knows its true position, it can compute how far off each
pseudorange is and broadcast those **corrections** to nearby **rover**
receivers. The rover applies them and cancels the shared errors, improving
a metre-level fix to sub-metre or better. This works because the errors
are **spatially correlated**; accuracy degrades as the rover moves farther
from the base (the "baseline" grows).

**RTK (Real-Time Kinematic)** takes this much further by using the
**carrier phase** instead of the code. Recall the L1 carrier wavelength is
about 19 cm; the receiver can measure its phase to a few percent of a
cycle - millimetres. The problem is the **integer ambiguity N**: the
receiver measures the fractional phase but not how many whole cycles fit
in the range.

```text
Phi = rho + c*dt + lambda * N + small_errors

  Phi       carrier-phase measurement (very precise, but ambiguous)
  lambda    carrier wavelength (~0.19 m on L1)
  N         unknown INTEGER number of whole cycles - the ambiguity
```

RTK's job is **ambiguity resolution**: using the base-rover differences
and a few epochs of data, algorithms (such as LAMBDA) fix N to the correct
integers. Once the ambiguities are **fixed**, the carrier measurements
give **centimetre-level** positioning in real time - hence RTK for
surveying, machine control and precision agriculture. Until they are
fixed, the solution is "float" and less accurate.

```mermaid
graph LR
    BASE["Base on known point"] --> CORR["Compute corrections"]
    CORR --> LINK["Radio or network link"]
    LINK --> ROVER["Rover applies corrections"]
    ROVER --> AMB["Resolve integer ambiguity"]
    AMB --> FIX["Fixed centimetre solution"]
    SAT["Shared satellites and atmosphere"] --> BASE
    SAT --> ROVER
```

Networked versions (**Network RTK**, VRS) use many permanent base stations
to model errors over a region, so a single rover gets corrections without
its own nearby base. The trade-off across all differential methods:
accuracy depends on baseline length and on keeping a live correction link.

Remember: differential GNSS cancels the errors two nearby receivers share;
RTK adds precise carrier-phase ranging plus integer ambiguity resolution
to reach centimetres in real time.
