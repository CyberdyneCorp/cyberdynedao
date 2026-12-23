
# Chromatographic theory: retention & resolution

A chromatogram plots detector signal against time; each analyte elutes as a peak
at its **retention time** $t_R$. Subtracting the column dead time $t_M$ gives the
**retention factor**

$$k=\frac{t_R-t_M}{t_M},$$

a dimensionless measure of how strongly the analyte is retained. The relative
retention of two peaks is the **selectivity** $\alpha=k_2/k_1$.

Peak sharpness is captured by the **plate number** $N=16\,(t_R/w)^2$ (with $w$
the baseline width), and the column length per plate is the plate height
$H=L/N$ — smaller $H$ means more efficient separation. Two peaks are resolved
when their **resolution**

$$R_s=\frac{1}{4}\sqrt{N}\;\frac{\alpha-1}{\alpha}\;\frac{k_2}{1+k_2}$$

reaches about $1.5$ (baseline separation). This **master resolution equation**
shows the three independent handles: efficiency ($N$), selectivity ($\alpha$)
and retention ($k$). A model two-peak chromatogram:

```plot
{"title": "Two overlapping chromatographic peaks", "xLabel": "time (min)", "yLabel": "detector signal", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-(x-4)^2/0.3)", "label": "peak 1", "color": "#2563eb"}, {"expr": "exp(-(x-6)^2/0.3)", "label": "peak 2", "color": "#dc2626"}]}
```

Selectivity (changing the chemistry of the phases) is the most powerful lever;
brute-force efficiency helps but costs pressure and time.

**Next:** trading speed against efficiency — the van Deemter equation.
