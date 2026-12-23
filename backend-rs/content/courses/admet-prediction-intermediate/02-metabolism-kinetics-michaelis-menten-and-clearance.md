# Metabolism kinetics: Michaelis-Menten and clearance

Most drug metabolism is enzyme-catalysed and follows **Michaelis-Menten**
kinetics. The reaction rate $v$ depends on substrate (drug) concentration $[S]$:

$$v=\frac{V_{max}[S]}{K_m+[S]}$$

where $V_{max}$ is the maximum rate and $K_m$ the concentration giving half of
$V_{max}$. At low $[S]$ (typical of drugs in vivo), $v\approx\frac{V_{max}}{K_m}[S]$
— first-order, linear in concentration.

```plot
{"title": "Michaelis-Menten metabolic rate", "xLabel": "Drug concentration [S]", "yLabel": "Rate v", "xRange": [0,20], "yRange": [0,9], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "v = Vmax[S]/(Km+[S])", "color": "#2563eb"}]}
```

The **intrinsic clearance** is $CL_{int}=\frac{V_{max}}{K_m}$ in the linear
regime. Microsomal or hepatocyte assays measure $CL_{int}$, then **IVIVE**
(in-vitro-to-in-vivo extrapolation) scales it to whole-liver hepatic clearance
$CL_H$ using the well-stirred model:

$$CL_H=\frac{Q_H\cdot f_u\cdot CL_{int}}{Q_H+f_u\cdot CL_{int}}$$

with hepatic blood flow $Q_H$ and unbound fraction $f_u$. When clearance is
limited by $Q_H$, the drug is "high-extraction"; when limited by $CL_{int}$, it
is "low-extraction" and sensitive to enzyme inhibition.

**Next:** the P450 enzymes doing the work.
