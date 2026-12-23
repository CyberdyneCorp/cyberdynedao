# Successive-approximation (SAR) ADC

The **successive-approximation register (SAR)** ADC plays a binary-search game.
With a single comparator and an internal DAC it resolves one bit per cycle, from
the **MSB down**:

1. Guess the MSB is 1; the DAC outputs $V_{FS}/2$.
2. Compare to the input. If the input is larger, **keep** the bit; else clear it.
3. Move to the next bit (next DAC level) and repeat.

```mermaid
flowchart LR
  SH["sample & hold"] --> CMP["comparator"]
  DAC["internal DAC"] --> CMP
  CMP --> LOGIC["SAR logic"]
  LOGIC --> DAC
  LOGIC --> OUT["N-bit result after N cycles"]
```

After $N$ comparisons the code converges, like weighing on a balance with halving
weights. The internal DAC is usually a **charge-redistribution capacitor array**,
which also performs the sample-and-hold — elegant and low-power.

SAR ADCs hit the sweet spot for **medium speed, medium resolution** (8-18 bits,
up to tens of MS/s) at very low power, which is why nearly every microcontroller
and sensor front-end embeds one. The cost is $N$ cycles of latency per sample —
the mirror image of flash.

**Next:** combining flash speed with SAR-like efficiency — the pipeline.
