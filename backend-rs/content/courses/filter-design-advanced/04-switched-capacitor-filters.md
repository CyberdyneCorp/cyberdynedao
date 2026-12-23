\
# Switched-capacitor filters

On an integrated circuit, accurate resistors are large and inaccurate, but
**capacitor ratios** are precise. The trick: **simulate a resistor with a
switched capacitor**. Toggling a small capacitor $C$ between two nodes at clock
frequency $f_{clk}$ moves charge at an average rate equivalent to

$$R_{eq} = \frac{1}{f_{clk}\,C}.$$

Substitute that into an RC filter and the cutoff becomes

$$\omega_c = \frac{1}{R_{eq}C_2} = f_{clk}\,\frac{C_1}{C_2}.$$

The corner frequency now depends only on a **capacitor ratio and the clock** —
both excellent on silicon — so the filter is **digitally tunable**: change the
clock, move the cutoff. Cutoff scales linearly with clock frequency:

```plot
{"title": "Switched-capacitor cutoff tracks the clock", "xLabel": "clock frequency (norm.)", "yLabel": "cutoff ωc (norm.)", "xRange": [0, 5], "yRange": [0, 5], "controls": [{"name": "ratio", "range": [0.2, 2], "value": 1, "label": "C1/C2 ratio"}], "functions": [{"expr": "ratio*x", "label": "ωc = fclk·(C1/C2)", "color": "#2563eb"}]}
```

The charge-transfer idea, one clock phase to the next:

```mermaid
flowchart LR
    V1([node 1]) --> SW1{phase φ1} --> CAP[C] --> SW2{phase φ2} --> V2([node 2])
    CLK([clock fclk]) -.drives.-> SW1
    CLK -.drives.-> SW2
```

Caveats: the signal is **sampled**, so you need anti-alias and reconstruction
filtering, and clock feedthrough adds noise. But for tunable, IC-friendly filters
they are everywhere (codecs, sensor front-ends).

**Next:** crossing fully into the digital domain.
