# Wide-area monitoring: PMUs, synchrophasors & WAMS

Traditional SCADA samples voltage *magnitudes* every few seconds and across the
grid those samples are not time-aligned — you cannot compare *angles*. A
**Phasor Measurement Unit (PMU)** fixes this: it measures voltage and current
**phasors** (magnitude *and* phase angle) up to 30–120 times a second, each stamped
with a **GPS time reference** accurate to a microsecond.

GPS-synchronised phasors from across the grid — **synchrophasors** — are
comparable directly. The **phase-angle difference** between two buses reveals how
stressed the line between them is, and growing angle separation is an early warning
of instability.

```mermaid
flowchart TB
  GPS["GPS clock (1 µs)"] --> PMU1["PMU bus 1"]
  GPS --> PMU2["PMU bus 2"]
  GPS --> PMU3["PMU bus 3"]
  PMU1 -->|"C37.118 stream"| PDC["phasor data concentrator"]
  PMU2 --> PDC
  PMU3 --> PDC
  PDC --> WAMS["WAMS / wide-area control + visualisation"]
```

A **Phasor Data Concentrator (PDC)** aligns the streams by timestamp and feeds a
**Wide-Area Monitoring System (WAMS)**. WAMS enables oscillation detection, angle
monitoring and even **wide-area control** — and post-mortems of blackouts (the 2003
US Northeast event drove PMU adoption). The data protocol is **IEEE C37.118**.

**Next:** the stability problem these tools watch — renewable integration.
