# Why measure? Accuracy, precision & error

Engineering runs on measurement: you can't design, debug, or verify what you can't
measure. But **every measurement is an estimate with error** — the art of test &
measurement is knowing **how good** a measurement is, not just its number. The
foundational vocabulary, which people constantly confuse:

- **Accuracy** — how close a measurement is to the **true value** (freedom from
  **bias / systematic error**).
- **Precision** — how **repeatable** measurements are (freedom from **random
  scatter**). High precision = low spread, *regardless* of whether it's centred on
  the truth.

The classic dartboard:

```
accurate + precise:  tight cluster on the bullseye
precise, not accurate: tight cluster, but off-centre (a bias)
accurate, not precise: scattered, but averaging to the bullseye
neither:               scattered and off-centre
```

This split matters because the **cures differ**: a **systematic** error (bias) is
fixed by **calibration**; **random** error (scatter) is reduced by **averaging**.
You must know which you have.

**Types of error:**

- **Systematic** — a consistent offset/scaling (a miscalibrated meter, loading
  effect, temperature drift, a constant bias). Repeats every time; **averaging
  won't help**; calibration and technique do.
- **Random** — unpredictable fluctuation (noise, quantization, last-digit jitter).
  Averaging N readings reduces it (later lessons).
- **Gross/blunders** — wrong range, wrong connection, misreading — eliminated by
  good practice.

Two more essentials:

- **Units & SI** — always carry units and use consistent SI; most real-world errors
  are unit/scale slips (mV vs V, the factor-of-1000 disaster).
- **Resolution ≠ accuracy.** A meter showing 4.000 V (mV resolution) might be
  accurate only to ±0.5%. **Significant figures** should reflect the true accuracy,
  not the display's digit count.

Underpinning trustworthy measurement is **traceability**: an instrument's accuracy
is meaningful only if it's **calibrated** against standards traceable to national
references (NIST etc.). That chain — and the discipline of stating **uncertainty**
with every result (next lessons) — is what separates a number you can stake a
decision on from a guess. This track teaches both the **instruments** and the
**rigour** to use them well.
