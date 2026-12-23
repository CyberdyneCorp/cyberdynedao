\
# What a filter is & the four response types

A **filter** is a circuit (or algorithm) that passes some frequencies and
attenuates others. Feed in a signal made of many frequencies and the filter
reshapes its spectrum — keeping the **passband**, suppressing the **stopband**.

Four canonical responses cover almost everything:

- **Low-pass (LP)** — passes low frequencies, blocks high ones (smoothing,
  anti-aliasing).
- **High-pass (HP)** — passes high frequencies, blocks low ones (DC blocking,
  rumble removal).
- **Band-pass (BP)** — passes a band around a centre frequency (radio tuning).
- **Band-stop / notch (BS)** — rejects a narrow band (killing 50/60 Hz hum).

Here is an ideal-ish low-pass magnitude rolling off past its cutoff — everything
to the right is increasingly attenuated:

```plot
{"title": "Low-pass magnitude rolls off past the cutoff", "xLabel": "ω/ωc", "yLabel": "|H|", "xRange": [0, 5], "yRange": [0, 1.1], "functions": [{"expr": "1/sqrt(1+x^2)", "label": "|H(jω)| low-pass", "color": "#2563eb"}], "points": [{"x": 1, "y": 0.707, "label": "cutoff (−3 dB)", "color": "#dc2626", "size": 7}]}
```

A high-pass is the mirror image; a band-pass is a low-pass and high-pass stacked
together. The block-level picture of the four types:

```mermaid
flowchart LR
    IN([input spectrum]) --> LP[Low-pass: keep lows]
    IN --> HP[High-pass: keep highs]
    IN --> BP[Band-pass: keep a band]
    IN --> BS[Band-stop: reject a band]
    LP --> OUT([output spectrum])
    HP --> OUT
    BP --> OUT
    BS --> OUT
```

**Next:** the language of decibels, cutoff and roll-off.
