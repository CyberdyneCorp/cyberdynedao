# Turbo codes & iterative decoding

In 1993 **turbo codes** stunned the field by getting within a fraction of a dB of
the Shannon limit — a gap that had stood for 45 years. The recipe: two simple
convolutional encoders working on the data in **two different orders** (one direct,
one through an **interleaver**), producing two independent streams of parity.

The magic is in the **iterative decoder**. Two soft-input/soft-output decoders take
turns: each produces a *soft* belief about every bit (a log-likelihood ratio),
passes that **extrinsic** information to the other as a refined prior, and they
ping-pong until they agree. Each round, confidence improves — like two experts
swapping notes.

```mermaid
flowchart LR
  RX["soft received bits"] --> D1["decoder 1<br/>(SISO)"]
  D1 -->|"extrinsic LLR"| INT["interleave"]
  INT --> D2["decoder 2<br/>(SISO)"]
  D2 -->|"extrinsic LLR"| DEINT["de-interleave"]
  DEINT -->|"feed back as prior"| D1
  D2 --> DEC["hard decision after N iterations"]
```

The BER plummets dramatically near a threshold SNR — the famous **turbo cliff** —
then enters a gentler **error floor**:

```plot
{"title": "Turbo code BER vs SNR — the 'turbo cliff' (qualitative)", "xLabel": "Eb/N0 (dB)", "yLabel": "BER (log-like axis)", "xRange": [0, 4], "yRange": [0, 0.55], "functions": [{"expr": "0.5/(1 + exp(8*(x - 1.2)))", "label": "turbo, several iterations", "color": "#2563eb"}, {"expr": "0.5/(1 + exp(2.2*(x - 1.2)))", "label": "uncoded-ish reference", "color": "#94a3b8"}], "points": [{"x": 1.2, "y": 0.25, "label": "cliff ≈ near capacity", "color": "#dc2626", "size": 6}]}
```

Turbo codes powered 3G/4G data channels and deep-space probes, and proved iterative
**message passing** could approach capacity in practice — the same idea LDPC codes
push further.

**Next:** LDPC codes and belief propagation.
