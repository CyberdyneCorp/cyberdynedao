# Standards & testing

EMC is **certified against standards**, and you can't ship without it — so knowing
the landscape and how tests are run shapes how you design.

**The major regulatory regimes:**

- **FCC Part 15** (USA) — **Class A** (industrial/commercial) and the stricter
  **Class B** (residential — tighter limits because consumer gear sits next to TVs
  and radios).
- **CE / EMC Directive** (Europe) — conformity via **harmonised standards** (the
  **CISPR** / EN family). CISPR 32 (multimedia emissions), CISPR 35 (immunity),
  CISPR 11 (industrial/medical), CISPR 25 (automotive).
- **Sector-specific:** automotive (CISPR 25, OEM specs), medical (IEC 60601-1-2),
  military (**MIL-STD-461**), aerospace (DO-160) — generally far stricter.

**What gets tested — emissions:**

- **Radiated emissions** — measured in a **(semi-)anechoic chamber** or **OATS**
  (open-area test site) with a calibrated **antenna** at a set distance (3 m or
  10 m); the EUT sits on a turntable rotated for the worst-case angle, antenna
  height scanned, both polarisations. Result in **dBµV/m vs frequency** against the
  class limit line.
- **Conducted emissions** — measured on the **power leads** via a **LISN** (Line
  Impedance Stabilisation Network), which presents a defined impedance and taps the
  noise; result in **dBµV** (typically 150 kHz–30 MHz).

**What gets tested — immunity:** **radiated immunity** (blast the EUT with fields
from an antenna), **ESD** (zap it per IEC 61000-4-2), **EFT/burst**, **surge**,
**conducted immunity**, **dips/interruptions** — the EUT must keep functioning (or
recover) to a defined performance criterion.

**Detectors & the limit line** — emissions are usually evaluated with the
**quasi-peak** detector against the published limit; **peak** is a faster pre-scan
(if peak passes, you're safe). The measured spectrum is overlaid on the **limit
line** and every peak must sit below it (with margin).

The practical workflow: **pre-compliance** testing in-house (near-field probes, a
spectrum analyzer + LISN, a small chamber) to catch problems early and cheaply,
then a **full compliance** run at an **accredited lab** for certification. Knowing
**which standard, class, and limits** apply to your product from day one lets you
budget margins and design-in fixes — instead of discovering a 15 dB overshoot the
week before launch.
