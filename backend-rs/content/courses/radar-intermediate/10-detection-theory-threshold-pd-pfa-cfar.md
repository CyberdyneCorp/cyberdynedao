# Detection theory: threshold, Pd/Pfa & CFAR

After processing, the radar compares each cell's output against a **threshold**.
Two outcomes matter:

- **Probability of detection** $P_d$ — a real target exceeds the threshold.
- **Probability of false alarm** $P_{fa}$ — noise alone exceeds it.

Because noise is random, the threshold is a trade: lower it to catch weak targets
and false alarms explode; raise it to suppress false alarms and you miss targets.
Below, the blue curve is noise-only and the red curve is target-plus-noise; the
green threshold splits them. The area of the noise curve beyond the threshold is
$P_{fa}$; the area of the target curve beyond it is $P_d$:

```plot
{"title": "Detection: threshold splits noise (Pfa) from target (Pd)", "xLabel": "matched-filter output", "yLabel": "probability density", "xRange": [-3, 9], "yRange": [0, 0.45], "controls": [{"name": "thr", "range": [0, 6], "value": 3, "label": "threshold"}], "functions": [{"expr": "exp(-x^2/2)/sqrt(2*pi)", "label": "noise only", "color": "#2563eb"}, {"expr": "exp(-(x-4)^2/2)/sqrt(2*pi)", "label": "target + noise", "color": "#dc2626"}], "points": [{"xExpr": "thr", "y": 0, "label": "threshold", "color": "#16a34a", "size": 7}]}
```

Raising SNR slides the red curve right, lifting $P_d$ at a fixed $P_{fa}$ — exactly
why integration and matched filtering pay off.

A fixed threshold fails when the noise/clutter level varies across the scene. The
fix is **CFAR** (Constant False-Alarm Rate): estimate the local background from
neighbouring **reference cells** around each **cell under test** (excluding guard
cells), then set the threshold a fixed multiple above that estimate. Cell-averaging
CFAR keeps $P_{fa}$ constant as the background drifts; ordered-statistic CFAR is
more robust near clutter edges and interfering targets.

**Next:** test what you've learned.
