# DAC fundamentals & architectures

A **digital-to-analog converter (DAC)** turns an $N$-bit code into an analog
voltage or current. The ideal transfer is

$$V_{out} = V_{FS}\,\frac{D}{2^N}, \qquad D = \sum_{k=0}^{N-1} b_k 2^{k}.$$

Two classic resistor architectures:

- **Binary-weighted** — one resistor per bit, scaled $R, 2R, 4R, \dots$ (each
  ×2). Simple
  in concept, but the spread of resistor values for many bits is impractical and
  hard to match.
- **R-2R ladder** — uses only **two** resistor values ($R$ and $2R$) repeated in
  a ladder. Each rung halves the current, so matching and scalability are far
  better. It dominates real designs.

```mermaid
flowchart LR
  D["N-bit code"] --> SW["bit switches b0..bN-1"]
  SW --> LAD["R-2R ladder (two resistor values)"]
  LAD --> SUM["current summing node"]
  SUM --> BUF["output buffer / I-to-V"]
  BUF --> VO["Vout"]
```

Other families: **string DACs** (a resistor divider tapped by a switch tree —
inherently monotonic), **current-steering** DACs (fast, used in RF/video) and
**capacitive** (charge-redistribution) DACs that pair naturally with SAR ADCs.
Key trade-offs are speed, glitch energy, monotonicity and area.

**Next:** the converter going the other way — the ADC.
