# Passive optical networks (PON) & FTTH access

Long-haul moves bulk traffic between cities; the **access network** is the
last-mile fiber to homes and businesses — **FTTH** (fiber to the home). The
dominant architecture is the **passive optical network (PON)**: a single fiber
from the operator is split by a **passive optical splitter** (no power, no
electronics) to serve many subscribers, cutting cost dramatically.

```mermaid
flowchart TD
  OLT["OLT (operator central office)"] -->|single feeder fiber| SPL["passive splitter\n1 : 32"]
  SPL --> ONT1["ONT (home 1)"]
  SPL --> ONT2["ONT (home 2)"]
  SPL --> ONT3["ONT (home 3)"]
  SPL --> ONTN["ONT (home N)"]
```

- **OLT** (optical line terminal) sits at the central office; each home has an
  **ONT/ONU**.
- **Downstream** the OLT **broadcasts** to all ONTs on one wavelength; each ONT
  picks out its own packets (encrypted).
- **Upstream** the ONTs share one wavelength by **TDMA** — the OLT grants each a
  time slot to avoid collisions.
- Different wavelengths separate the two directions (WDM), so one fiber carries
  both.

Splitting divides the light: a $1{:}N$ splitter imposes $\approx 10\log_{10}N$ dB
of loss, so the PON power budget caps the split ratio and reach. Standards step
the rate up — GPON ($2.5\,$G), XGS-PON ($10\,$G), and beyond — while keeping the
same passive plant.

**Next:** put it all together in a system design.
