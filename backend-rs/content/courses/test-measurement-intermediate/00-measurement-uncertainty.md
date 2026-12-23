# Measurement uncertainty

A measurement without an **uncertainty** is incomplete — "the voltage is 5.02 V" is
meaningless without "± how much?". **Uncertainty** quantifies the doubt about a
result, and stating it properly (per the **GUM** — Guide to the expression of
Uncertainty in Measurement) is what makes a measurement scientific rather than
anecdotal.

**Error vs uncertainty** (distinct ideas):

- **Error** is the (unknown) difference between the measured and true value.
- **Uncertainty** is the **quantified doubt** — a range within which the true value
  is *believed* to lie, with a stated confidence.

**Two ways to evaluate uncertainty:**

- **Type A** — by **statistics** on repeated measurements: the **standard
  deviation** of the readings, and the **standard error of the mean** (σ/√N) for the
  average. This captures **random** effects.
- **Type B** — by **other means** when you can't repeat: manufacturer **accuracy
  specs**, calibration certificates, resolution limits, judgement. (For a spec like
  ±a with no other info, assume a **uniform distribution** → standard uncertainty
  = a/√3.)

**Standard, combined, expanded:**

- **Standard uncertainty (u)** — each component expressed as a **standard
  deviation** (1σ equivalent).
- **Combined uncertainty (u_c)** — components combined (next lesson) — usually by
  **root-sum-of-squares** for independent sources.
- **Expanded uncertainty (U)** — `U = k · u_c`, where the **coverage factor k**
  (typically **k = 2** for ~95% confidence) widens the interval to a stated
  confidence level. Reported as **value ± U (k=2)**.

**Why RSS, not simple addition?** Independent random errors **partly cancel** — it's
unlikely they all peak in the same direction at once — so they add **in
quadrature** (√(u₁²+u₂²+…)), giving a realistic combined uncertainty rather than a
pessimistic worst-case sum. (Correlated/systematic errors *do* add linearly.)

The professional habit: for every important measurement, **identify the uncertainty
sources** (instrument accuracy, resolution, repeatability, environmental, loading),
express each as a **standard uncertainty**, **combine** them, apply a **coverage
factor**, and **report value ± U**. This turns "5.02 V" into "5.02 V ± 0.03 V (k=2)"
— a statement you can actually base a pass/fail decision on. You'll propagate
uncertainty through a calculation next.
