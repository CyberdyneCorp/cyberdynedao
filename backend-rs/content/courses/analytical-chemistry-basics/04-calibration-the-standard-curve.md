
# Calibration & the standard curve

An instrument gives a **signal** (absorbance, peak area, current); calibration
maps signal back to **concentration**. The classic external-standard method
measures a series of known standards and fits a straight line by **ordinary
least squares**:

$$y = m\,c + b,$$

where $m$ is the sensitivity (signal per unit concentration) and $b$ the
intercept (often a blank). Slide the standards along this line — an unknown's
signal is read across to its concentration:

```plot
{"title": "External-standard calibration line", "xLabel": "concentration c (mg/L)", "yLabel": "signal y", "xRange": [0, 10], "yRange": [0, 12], "grid": true, "functions": [{"expr": "1.1*x + 0.4", "label": "y = m c + b", "color": "#2563eb"}]}
```

Quality of the fit is judged by the correlation coefficient $r$ (want
$|r|>0.995$) and, more honestly, by the residuals — they should be random, not
curved. The **limit of detection** is the smallest concentration giving a signal
distinguishable from the blank, conventionally $\text{LOD}=3\sigma_{\text{blank}}/m$,
and the **limit of quantitation** $\text{LOQ}=10\sigma_{\text{blank}}/m$.

When the sample matrix changes the slope (matrix effects), **standard addition**
spikes known amounts directly into the sample and extrapolates to zero signal.
An **internal standard** corrects for run-to-run variation by ratioing the
analyte signal to a fixed added reference.

**Next:** the mole, concentration and how we express amounts.
