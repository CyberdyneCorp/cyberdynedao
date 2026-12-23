# Envelope detection & modulation index

The reason broadcast AM uses a full carrier is the **envelope detector**: a
diode, a resistor and a capacitor. The diode rectifies the AM signal; the RC
network follows the peaks — tracing the envelope $A_c[1 + \mu m_n(t)]$ — which is
the message plus a DC offset. No local oscillator, no phase lock: a handful of
cents of parts.

But it only works while the envelope stays **positive**, i.e. while
$1 + \mu m_n(t) > 0$. That requires

$$\mu \le 1 \quad(\text{modulation index } \le 100\%).$$

If $\mu > 1$ the envelope folds through zero — **over-modulation** — and the
detector produces a badly distorted message. Slide $\mu$ past 1 and watch the red
envelope dip below zero:

```plot
{"title": "Over-modulation: envelope goes negative when μ > 1", "xLabel": "time t", "yLabel": "amplitude", "xRange": [0, 6.28], "yRange": [-2.5, 2.5], "controls": [{"name": "mu", "range": [0, 1.8], "value": 0.7, "label": "modulation index μ"}], "functions": [{"expr": "(1 + mu*sin(x))*sin(16*x)", "label": "AM signal", "color": "#2563eb"}, {"expr": "1 + mu*sin(x)", "label": "envelope (must stay > 0)", "color": "#dc2626"}, {"expr": "0", "label": "zero line", "color": "#94a3b8"}]}
```

The modulation index also sets **efficiency**: the fraction of transmitted power
in the (informative) sidebands is $\eta = \dfrac{\mu^2}{2 + \mu^2}$ for a tone.
Even at $\mu = 1$ that is only $33\%$ — two-thirds of the power is the wasted
carrier. That is the standing trade of broadcast AM: cheap receivers, poor power
efficiency.

**Next:** what noise does to all of this.
