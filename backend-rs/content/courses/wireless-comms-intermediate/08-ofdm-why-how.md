# OFDM: why & how

A single fast data stream suffers badly from ISI (recall delay spread). **OFDM**
(orthogonal frequency-division multiplexing) flips the problem: instead of one
fast carrier, send **hundreds of slow subcarriers** in parallel. Each subcarrier
carries a low-rate stream, so each symbol is *long* compared to the delay spread —
and the channel looks **flat** on each narrow subcarrier.

Two ideas make it work:

1. **Orthogonality.** The subcarriers are spaced so each one's peak sits on the
   others' nulls; they overlap in frequency yet do not interfere. The whole
   transform is computed cheaply with an **IFFT/FFT**.
2. **Cyclic prefix (CP).** A copy of the symbol's tail is pasted to its front as
   a guard interval. As long as the delay spread is shorter than the CP, all the
   echoes land within the guard and ISI is **completely absorbed** — and the
   channel becomes a simple per-subcarrier multiply, trivial to equalize.

```mermaid
flowchart LR
  BITS["bit stream"] --> MAP["QAM mapper"]
  MAP --> SP["serial → parallel"]
  SP --> IFFT["IFFT (build subcarriers)"]
  IFFT --> CP["add cyclic prefix"]
  CP --> CH["channel (multipath)"]
  CH --> RCP["remove cyclic prefix"]
  RCP --> FFT["FFT"]
  FFT --> EQ["1-tap equalizer / subcarrier"]
  EQ --> DET["QAM detector → bits"]
```

OFDM (and its multi-user form OFDMA) underpins Wi-Fi, LTE and 5G. The price is
sensitivity to frequency offset and a high **peak-to-average power ratio**, which
later systems manage carefully.

**Next:** what to do when ISI does leak through — equalization.
