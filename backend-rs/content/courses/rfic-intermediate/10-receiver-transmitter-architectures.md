# Receiver & transmitter architectures

The blocks now snap together into a radio. Two classic receiver architectures:

**Superheterodyne** — down-convert to a fixed **intermediate frequency (IF)** in
one or two steps, do most of the filtering and gain there, then demodulate. Great
selectivity and dynamic range; the price is the **image** problem and bulky IF
filters.

**Direct-conversion (zero-IF / homodyne)** — mix straight to baseband
($f_{\text{IF}} = 0$) using **I/Q** (two mixers driven by LO at $0^{\circ}$ and
$90^{\circ}$). No image filter, highly integrable — but suffers **DC offsets**
(LO self-mixing), **flicker noise** and **I/Q imbalance**. It dominates modern
RFICs because it integrates on a single chip.

```mermaid
flowchart LR
  ANT["antenna"] --> RFF["RF filter"]
  RFF --> LNA["LNA"]
  LNA --> MI["mixer I"]
  LNA --> MQ["mixer Q"]
  LOI["LO 0°"] --> MI
  LOQ["LO 90°"] --> MQ
  MI --> BBI["baseband I (LPF + gain + ADC)"]
  MQ --> BBQ["baseband Q (LPF + gain + ADC)"]
```

A **transmitter** runs it in reverse: baseband I/Q → up-conversion mixers →
combine → power amplifier → antenna. The same noise/linearity trade-offs apply,
but now linearity and *efficiency* of the PA dominate.

The plot contrasts the two RX plans on the frequency axis: superhet parks the
signal at a non-zero IF (image to reject), zero-IF lands it at DC (offset/flicker
near zero).

```plot
{"title": "Where the signal lands: superhet IF vs zero-IF baseband", "xLabel": "frequency (MHz, post-mix)", "yLabel": "relative level", "xRange": [-5, 80], "yRange": [0, 1.1], "functions": [{"expr": "exp(-0.02*(x-45)^2)", "label": "superhet (at IF)", "color": "#2563eb"}, {"expr": "exp(-0.05*x^2)", "label": "zero-IF (at DC)", "color": "#dc2626"}], "points": [{"x": 0, "y": 1, "label": "DC offset / flicker", "color": "#16a34a", "size": 6}]}
```

**Next:** test what you've learned.
