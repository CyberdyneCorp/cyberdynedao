\
# Passive first-order filters: RC & RL

The simplest filter is one resistor and one reactive element.

**RC low-pass** — output across the capacitor:

$$H(j\omega) = \frac{1}{1 + j\omega RC}, \qquad \omega_c = \frac{1}{RC}.$$

Its magnitude is $|H| = 1/\sqrt{1+(\omega/\omega_c)^2}$ and its phase lags from
$0°$ toward $-90°$, passing $-45°$ exactly at the cutoff. The **RL filter** does
the same job with an inductor ($\omega_c = R/L$). Swap which element you tap and
LP becomes HP. Magnitude (blue) crosses $0.707$ at the cutoff:

```plot
{"title": "First-order RC low-pass magnitude", "xLabel": "ω/ωc", "yLabel": "|H|", "xRange": [0, 6], "yRange": [0, 1.1], "functions": [{"expr": "1/sqrt(1+x^2)", "label": "|H(jω)|", "color": "#2563eb"}], "points": [{"x": 1, "y": 0.707, "label": "−3 dB", "color": "#dc2626", "size": 6}]}
```

The high-pass is the complement — it climbs from $0$ to $1$:

```plot
{"title": "First-order RC high-pass magnitude", "xLabel": "ω/ωc", "yLabel": "|H|", "xRange": [0, 6], "yRange": [0, 1.1], "functions": [{"expr": "x/sqrt(1+x^2)", "label": "|H(jω)| high-pass", "color": "#16a34a"}], "points": [{"x": 1, "y": 0.707, "label": "−3 dB", "color": "#dc2626", "size": 6}]}
```

The RC low-pass as a voltage divider of frequency-dependent impedances:

```mermaid
flowchart LR
    VIN([Vin]) --> R[R]
    R --> N((node))
    N --> VOUT([Vout])
    N --> C[C]
    C --> GND([ground])
```

First-order filters are gentle ($-20\,$dB/decade) — fine for smoothing, too soft
when you need a sharp edge.

**Next:** add an inductor and a capacitor for resonance.
