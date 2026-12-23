# How PCBs radiate

To pass radiated emissions you must understand **how a circuit board becomes an
antenna**. The energy comes from the **fast-changing currents** in your design, and
two unintended antennas dominate.

**1. Loops radiate (magnetic / differential-mode emission).** Any current loop is a
small **loop antenna**. The radiated field from a small loop scales as:

```
E  ∝  f² · A · I        (frequency², loop area, current)
```

The brutal **f²** means **high-frequency harmonics radiate far more efficiently**
than the fundamental — so a clock's 5th/7th harmonic often fails even though the
fundamental is fine. The fixes follow the formula: **shrink loop area** (tight
signal-return loops, adjacent reference plane) and **reduce high-frequency current**
(slower edges, series resistors, decoupling so transient current loops stay local).

**2. Cables radiate (common-mode / "dipole" emission).** A cable driven by
**common-mode voltage** acts as a **dipole/monopole antenna** — and because cables
are long (tens of cm), they radiate efficiently at surprisingly low frequencies and
usually dominate radiated emissions above ~30 MHz. Even a tiny common-mode voltage
(millivolts) on a cable can blow the limit. Cures: **common-mode chokes**, filtering
at the connector, shielded cables bonded 360° to the chassis, and — at the root —
**not generating common-mode voltage** (good return paths, no ground noise driving
the cable).

**Clock harmonics — the usual suspects.** A clock (or any periodic digital signal)
produces a **comb** of emission spikes at the fundamental and its harmonics; a
square wave's harmonics roll off, but fast edges keep them strong far up the
spectrum (rise-time/bandwidth again). On an emissions scan you literally see the
clock's harmonic comb, and the failing peaks are almost always **clock harmonics**
or **SMPS switching harmonics**.

The diagnostic mindset: a radiated-emissions failure is asking **"what current, in
what loop or cable, is radiating at this frequency?"** Trace the failing frequency
back to a clock/switcher harmonic, find the **loop** (area) or **cable**
(common-mode) carrying it, and attack the area or the common-mode current. You'll
estimate a loop's emission against a limit next.
