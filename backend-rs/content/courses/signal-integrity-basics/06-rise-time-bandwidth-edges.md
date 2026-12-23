# Rise time, bandwidth & edges

A recurring SI surprise: **what matters is the edge, not the clock**. A digital
signal's sharp transitions contain **high-frequency** content, and the faster the
edge, the higher the frequencies — which is what excites transmission-line
effects, crosstalk, and emissions.

The link between a signal's **rise time (t_r)** and its effective **bandwidth
(BW)** — the highest frequency that matters — is:

$$ \text{BW} \approx \frac{0.35}{t_r} $$

So a **1 ns** edge has ~**350 MHz** of bandwidth; a **100 ps** edge reaches
~**3.5 GHz** — regardless of whether the clock is 10 MHz or 1 GHz.

```plot
{"title": "Signal bandwidth vs rise time (BW ≈ 0.35 / t_r)", "xLabel": "rise time (ns)", "yLabel": "bandwidth (GHz)", "xRange": [0.05, 2], "yRange": [0, 8], "functions": [{"expr": "0.35 / x", "label": "0.35 / t_r", "color": "#2563eb"}]}
``` This is why a
slow-clocked bus with very fast buffers can still have severe SI problems: the
*edges* are fast.

Consequences that shape design:

- **Faster edges = more SI grief.** They reflect, couple, and radiate more. When a
  net doesn't need a fast edge, **slow it down** (edge-rate control / series
  resistor) — often the cheapest SI fix.
- **Your measurement gear must out-bandwidth the signal.** To see a 100 ps edge
  faithfully you need a scope/probe with several GHz of bandwidth, or you'll
  measure the *instrument's* rise time, not the signal's. (Rise times combine
  roughly as `t_measured ≈ √(t_signal² + t_scope²)`.)
- **The "knee frequency"** (~0.5/t_r) is where you focus impedance control: above
  it, the trace is firmly a transmission line.

The takeaway to carry into the rest of the track: **bandwidth is set by rise
time.** Every high-speed effect scales with edge rate, so the first questions in
any SI analysis are "how fast is the edge?" and "does this net actually need to be
that fast?" Managing edge rates — fast enough for timing, no faster — is a core SI
discipline.
