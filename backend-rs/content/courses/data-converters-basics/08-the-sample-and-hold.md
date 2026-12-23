# The sample-and-hold

An ADC needs the input to stand **still** while it resolves the code — otherwise
the value is moving as the bits are decided. The **sample-and-hold (S/H)** (or
track-and-hold) does exactly that: a switch and a capacitor.

- **Track / sample phase** — the switch closes; the cap follows the input.
- **Hold phase** — the switch opens; the cap holds the last value steady for the
  ADC to digitise.

```mermaid
flowchart LR
  IN["analog input"] --> SW["sampling switch (clock)"]
  SW --> CAP["hold capacitor"]
  CAP --> BUF["high-Z buffer"]
  BUF --> ADC["to ADC core"]
```

The held voltage settles toward the input with an $RC$ time constant set by the
switch resistance and the hold cap — it must settle to within ½ LSB inside the
sampling window:

```plot
{"title": "S/H acquisition: settling to within 1/2 LSB", "xLabel": "time (RC constants)", "yLabel": "held voltage (fraction of step)", "xRange": [0, 8], "yRange": [0, 1.1], "functions": [{"expr": "1 - exp(-x)", "label": "capacitor voltage", "color": "#2563eb"}], "points": [{"x": 0, "y": 1, "label": "target input", "color": "#16a34a", "size": 0}]}
```

Real S/H errors include **aperture jitter** (clock-edge uncertainty), **droop**
(leakage during hold) and **charge injection** from the switch. The S/H is often
the true bandwidth limit of the whole converter.

**Next:** where it all fits — the analog and digital domains.
