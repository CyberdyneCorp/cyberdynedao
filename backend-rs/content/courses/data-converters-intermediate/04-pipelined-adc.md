# Pipelined ADC

A **pipelined** ADC chains several low-resolution stages so they work in
parallel, like an assembly line. Each stage resolves a few bits, then passes the
**residue** (what it could not yet resolve, amplified) to the next stage:

1. A small (e.g. flash) sub-ADC resolves $k$ bits.
2. A DAC reconstructs that estimate and subtracts it from the held input.
3. The remainder is amplified by $2^k$ — the **residue** — and handed downstream.

```mermaid
flowchart LR
  IN["S/H"] --> S1["Stage 1: k-bit ADC + DAC + xGain"]
  S1 --> S2["Stage 2: residue amplified"]
  S2 --> S3["Stage 3 ... Stage M"]
  S1 --> AL["digital align + error-correction"]
  S2 --> AL
  S3 --> AL
  AL --> OUT["N-bit output"]
```

Because stages run **concurrently** on different samples (deep but pipelined),
throughput is one sample per clock — fast — while each stage stays simple. The
penalty is **latency** (a sample exits several clocks after it entered) and a need
for precise inter-stage gain. **Digital error correction** (overlapping stage
ranges, often 1.5 bits/stage) relaxes the comparator accuracy.

Pipelined ADCs own the **high-speed, medium-to-high resolution** corner: 10-16
bits at tens to hundreds of MS/s — the heart of communications and imaging.

**Next:** trading speed for resolution with oversampling — sigma-delta.
