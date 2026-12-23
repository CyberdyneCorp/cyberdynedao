\
# Thevenin & Norton equivalents

Any linear two-terminal network — however many sources and resistors — looks,
from the outside, like a single source and a single resistor. That is
**Thevenin's** (and dually **Norton's**) theorem.

- **Thevenin equivalent:** a voltage source $V_{th}$ in **series** with a
  resistance $R_{th}$.
- **Norton equivalent:** a current source $I_N$ in **parallel** with the same
  $R_{th}$.

**How to find them**
- $V_{th}$ = the **open-circuit voltage** at the terminals.
- $I_N$ = the **short-circuit current** at the terminals.
- $R_{th}$ = resistance looking back in with all *independent* sources zeroed
  (voltage sources shorted, current sources opened). Equivalently
  $R_{th} = V_{th}/I_N$.

```mermaid
flowchart LR
  NET["Messy linear network"] --> TH["Thevenin: Vth in series with Rth"]
  TH --> NO["Norton: IN = Vth/Rth in parallel with Rth"]
```

**Why it matters — maximum power transfer.** Connect a load $R_L$ to a Thevenin
source. The power delivered to the load is

$$P_L = \left(\frac{V_{th}}{R_{th}+R_L}\right)^2 R_L.$$

Plot it against $R_L$ (here $V_{th}=10\,\text{V}$, $R_{th}=4\,\Omega$): the curve
peaks exactly at **$R_L = R_{th}$** — the matched-load condition behind antennas,
amplifiers and power supplies:

```plot
{"title": "Power to the load peaks at R_L = R_th = 4 Ω", "xLabel": "load R_L (Ω)", "yLabel": "power P_L (W)", "xRange": [0, 20], "yRange": [0, 7], "functions": [{"expr": "100*x/(4 + x)^2", "label": "P_L(R_L)", "color": "#2563eb"}], "points": [{"x": 4, "y": 6.25, "label": "match: R_L = R_th", "color": "#dc2626", "size": 7}]}
```

Thevenin/Norton turn an intimidating network into something you can reason about
in one line.

**Next:** test what you've learned.
