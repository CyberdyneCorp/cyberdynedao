# Pre-compliance testing & debugging

Full compliance testing at an accredited lab is **expensive and slow**, and a
failure there is a costly schedule hit. **Pre-compliance** testing — done in-house,
early and often — catches problems when they're cheap to fix and turns EMC from a
gamble into engineering.

**The pre-compliance toolkit (affordable, in-house):**

- **Spectrum analyzer / EMI receiver** — see the emission spectrum vs frequency and
  compare to the limit line. The core instrument.
- **Near-field probes** — small **H-field (loop)** and **E-field (stub)** probes you
  hold over the board to **localise the source**: sweep over the PCB and watch which
  trace, IC, cable, or seam lights up at the failing frequency. This is the key
  debugging move — **find *where* the energy comes from**.
- **LISN** for conducted emissions; a **current probe** to measure common-mode
  current on cables (often correlates directly with radiated failures).
- A **small (semi-)anechoic tent or chamber**, or even a careful open-area setup, for
  rough radiated scans.

**The debugging methodology:**

```
1. Scan -> find the failing frequencies (which peaks exceed the limit?)
2. Identify the source: trace each peak to a clock/SMPS harmonic (frequency math)
3. Localise: near-field probe to find WHERE that frequency radiates (loop? cable?)
4. Determine the mechanism: loop area (differential) or cable common-mode?
5. Apply the matched fix (source / path / victim) and RE-MEASURE
6. Iterate -> confirm margin
```

**Practical debugging tactics:**

- **Frequency is a fingerprint** — a peak at exactly a clock harmonic points
  straight to that clock; a broad hump points to an SMPS or a resonance.
- **Wiggle test** — touching/adding a ferrite to a cable, or temporarily shielding a
  section with copper tape, and watching the peak drop **confirms** the source/path
  before you commit to a layout fix.
- **One change at a time, always re-measure** — EMC fixes interact; verify each.

The mindset that separates pros: **EMC is debuggable, not mystical.** Every failing
peak has a **source**, a **path**, and a **mechanism** you can find with a spectrum
analyzer and near-field probes. Pre-compliance lets you do that iteration in your own
lab — so the accredited-lab visit is a **confirmation**, not a discovery. You'll
track an emissions margin budget across multiple sources next.
