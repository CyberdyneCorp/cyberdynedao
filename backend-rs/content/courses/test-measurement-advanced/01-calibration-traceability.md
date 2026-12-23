# Calibration & traceability

Every measurement number is a **claim**, and **calibration** is what backs the
claim. Calibration is the documented comparison of an instrument against a
**reference of known accuracy**, and **traceability** is the unbroken chain of such
comparisons up to **national/international standards** (NIST, NPL, BIPM — ultimately
the SI definitions). Without traceability, "accurate to 0.1%" is just marketing.

**The traceability pyramid:**

```
SI definitions (e.g. the second via atomic clocks)
        ↑
National standards (NIST/NPL)
        ↑
Accredited calibration labs (ISO/IEC 17025)
        ↑
Your reference/standards
        ↑
Your working instruments  ← what you measure with
```

Each step adds uncertainty, so a working DMM's accuracy is **looser** than the lab
standard it's traced to — and you must account for that.

**Key calibration concepts:**

- **Calibration ≠ adjustment.** A *calibration* **measures and documents** the
  error (vs a standard), producing a **certificate** with the deviations and their
  uncertainties. *Adjustment* then **corrects** the instrument to bring it back into
  spec. Sometimes you just apply a **correction factor** from the cert rather than
  adjusting.
- **Calibration interval & drift.** Instruments **drift** with time, temperature,
  and use, so they're recalibrated on a schedule (e.g. annually). An out-of-cal
  instrument's readings are unsupported — and if it's found **out of tolerance** at
  cal, every measurement since the last cal may be suspect (a real quality risk).
- **Error correction in software.** Modern instruments store cal data and **correct
  in real time** (the VNA's SOLT, a DMM's internal cal constants, a sensor's
  cal coefficients).
- **Environmental conditions** — accuracy specs assume a temperature range and
  warm-up time; precision work controls the environment and lets gear stabilise.

**Standards and metrology** underpin it: **voltage** (Josephson junction), **time/
frequency** (atomic/GPS-disciplined references — the most accurate of all),
**resistance** (quantum Hall), etc., with **transfer standards** carrying accuracy
down the chain.

The discipline: a credible measurement states **what it's traceable to**, was made
with **in-calibration** equipment, and reports **uncertainty** that includes the
calibration's contribution. This is the difference between data that holds up in an
audit, a courtroom, or a safety case — and a number someone simply read off a
screen. You'll fit a sensor calibration curve next.
