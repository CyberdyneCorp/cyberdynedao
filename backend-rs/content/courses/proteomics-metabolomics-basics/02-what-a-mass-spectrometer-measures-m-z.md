
# What a mass spectrometer measures: m/z

A mass spectrometer never weighs a neutral molecule directly. It measures the
**mass-to-charge ratio**, $m/z$, of gas-phase ions. Every instrument has three
stages: an **ion source** (ionizes the sample), a **mass analyzer** (separates
ions by $m/z$), and a **detector** (counts them).

```mermaid
flowchart LR
  S["Ion source"] --> A["Mass analyzer"]
  A --> D["Detector"]
  D --> P["Mass spectrum (intensity vs m/z)"]
```

For an ion carrying $z$ charges and a neutral mass $M$, with proton mass
$m_H \approx 1.0073$:

$$\frac{m}{z} = \frac{M + z\,m_H}{z}$$

So a $10{,}000\,\text{Da}$ protein with $+10$ charges appears at
$m/z \approx 1001$. Multiple charging is why ESI brings large biomolecules into
the modest $m/z$ range of most analyzers. **Resolution**
$R = m/\Delta m$ describes how well two close peaks are separated; modern
Orbitrap and FT instruments reach $R > 100{,}000$, enough to resolve isotopes
and assign charge from peak spacing.

The isotope envelope itself is informative: peaks spaced by $1/z$ in $m/z$ reveal
the charge state directly.

```plot
{"title": "Resolving power vs peak separation", "xLabel": "m/z offset", "yLabel": "signal", "xRange": [-2,2], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "exp(-(x*x)/0.02)", "label": "high R", "color": "#2563eb"}, {"expr": "exp(-(x*x)/0.5)", "label": "low R", "color": "#dc2626"}]}
```

**Next:** the bottom-up workflow that breaks proteins into peptides.
