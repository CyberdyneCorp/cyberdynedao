# RF oscillators & phase noise

An **oscillator** generates the carrier/LO with no input — a resonant tank plus
just enough active gain to cancel its losses (**Barkhausen**: loop gain $\ge 1$,
phase $= 0^{\circ}$ at $f_0$). The integrated favourite is the **cross-coupled LC
oscillator**: two transistors in positive feedback present a **negative
resistance** that exactly offsets the tank's loss, sustaining oscillation at

$$f_0 = \frac{1}{2\pi\sqrt{LC}}.$$

```mermaid
flowchart LR
  TANK["LC tank (sets f₀, stores energy)"] --> XC["cross-coupled pair (−R: cancels loss)"]
  XC --> TANK
  TAIL["tail current (sets amplitude)"] --> XC
  TANK --> BUF["buffer → LO out"]
```

No real oscillator is a perfect tone. **Phase noise** is random jitter of the
phase, seen as skirts around the carrier and quoted in $\text{dBc/Hz}$ at an
offset (e.g. $-110\,\text{dBc/Hz}$ at $1\,\text{MHz}$). It corrupts the LO and, via
mixing, every received channel (reciprocal mixing) — it is *the* spec that
distinguishes a good RF oscillator. **Leeson's** insight: phase noise improves
with **higher tank $Q$** and **higher signal power**, and falls as $1/(\Delta
f)^2$ away from the carrier.

```plot
{"title": "Oscillator phase noise skirt (lower with higher Q)", "xLabel": "offset from carrier (MHz)", "yLabel": "phase noise (dBc/Hz)", "xRange": [0.05, 5], "yRange": [-130, -70], "functions": [{"expr": "-100 - 20*log(x)/log(10)", "label": "high-Q tank", "color": "#2563eb"}, {"expr": "-88 - 20*log(x)/log(10)", "label": "low-Q tank", "color": "#dc2626"}], "points": [{"x": 1, "y": -100, "label": "−100 dBc/Hz @ 1 MHz", "color": "#16a34a", "size": 6}]}
```

**Next:** assembling LNA, mixer and LO into a radio — RX/TX architectures.
