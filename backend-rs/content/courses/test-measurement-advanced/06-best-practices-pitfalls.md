# Best practices & pitfalls

Advanced measurement is as much **discipline** as equipment. The instruments are
capable; most bad data comes from **technique**. A consolidated field guide to
getting trustworthy numbers — and the classic traps that produce confident,
wrong ones.

**The measurement mindset:**

- **State uncertainty, always.** A number without a ± and a confidence level is
  incomplete. Budget the uncertainty (Type A + B), combine in quadrature, report
  with a coverage factor.
- **Know your error type.** Systematic (bias) → **calibrate**; random (scatter) →
  **average**. Applying the wrong cure wastes effort (averaging a biased meter
  forever won't fix it).
- **The instrument must out-perform the signal.** Bandwidth ≫ signal, ENOB/noise
  floor below your smallest signal, instrument jitter/phase noise below the
  device's. Otherwise you measure the **instrument**.

**The classic pitfalls:**

- **Loading / probing artifacts** — the probe changes the circuit; high capacitance
  rounds edges, long ground leads ring, low meter impedance loads the node.
  *Cross-check with a different probe/method if a result looks odd.*
- **Aliasing** — sampling too slowly fabricates false frequencies; always band-limit
  and sample ≫ 2×.
- **Ground loops in the measurement setup** — connecting instrument grounds via
  different paths injects hum/noise into the reading (a measurement EMC problem!);
  use single-point grounding, isolation, or differential/battery-powered
  instruments. (Never defeat a safety ground — isolate properly instead.)
- **Out-of-calibration / un-warmed-up gear** — drift and thermal transients;
  let precision instruments stabilise.
- **Reading resolution as accuracy** — extra digits aren't extra truth; report
  significant figures the accuracy supports.
- **Autoranging / wrong range** — overloads create false products; too coarse a
  range throws away resolution.
- **Confirmation bias** — stopping when you get the "expected" answer. Sanity-check
  against an independent method or a back-of-envelope estimate.

**Sound workflow:** plan the measurement and its uncertainty budget → use
in-cal, warmed-up gear → choose the right probe/range/settings → minimise loading and
ground loops → take enough readings (average random noise) → cross-check
suspicious results → record everything (settings, conditions, instrument/cal IDs)
for traceability.

The throughline of the whole track: **a measurement is a claim about reality with a
quantified doubt.** Great test engineers are skeptical of their own data — they know
the instrument's limits, anticipate the artifacts, control the systematic errors,
quantify the random ones, and can defend every number they report. That rigour —
not the price of the equipment — is what makes measurements trustworthy.
