\
# Series, parallel & dividers

Most everyday combinations reduce to two patterns.

**Series** (same current through each): resistances add.

$$R_\text{series} = R_1 + R_2 + \dots$$

**Parallel** (same voltage across each): conductances add, so

$$\frac{1}{R_\text{par}} = \frac{1}{R_1} + \frac{1}{R_2} + \dots,
\qquad R_1 \parallel R_2 = \frac{R_1 R_2}{R_1 + R_2}.$$

Two equal resistors in parallel give half the resistance; the parallel
combination is always *smaller* than the smallest branch.

**Voltage divider** (series). The source voltage splits in proportion to
resistance:

$$v_2 = V_s\,\frac{R_2}{R_1 + R_2}.$$

Sweep $R_2$ and watch the output of a 10 V divider rise from 0 toward the full
source as $R_2$ grows relative to a fixed $R_1 = 5\,\Omega$:

```plot
{"title": "Voltage divider output vs R2 (Vs = 10 V, R1 = 5 Ω)", "xLabel": "R2 (Ω)", "yLabel": "v2 (V)", "xRange": [0, 50], "yRange": [0, 10], "functions": [{"expr": "10*x/(5 + x)", "label": "v2 = Vs·R2/(R1+R2)", "color": "#2563eb"}], "points": [{"x": 5, "y": 5, "label": "R2 = R1 → half", "color": "#dc2626", "size": 6}]}
```

**Current divider** (parallel). Current splits *inversely* to resistance — more
current takes the easier (smaller-$R$) branch:

$$i_1 = i_\text{tot}\,\frac{R_2}{R_1 + R_2}.$$

**Next:** a method that handles any circuit — nodal analysis.
