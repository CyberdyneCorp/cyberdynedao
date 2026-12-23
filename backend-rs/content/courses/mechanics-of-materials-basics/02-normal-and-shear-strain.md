
# Normal and shear strain

Stress has a partner: **strain**, the geometric measure of deformation.
**Normal strain** is the fractional change in length of a fibre,

$$\varepsilon = \frac{\delta}{L_0} = \frac{L - L_0}{L_0},$$

dimensionless (often quoted in microstrain, $1\,\mu\varepsilon = 10^{-6}$). A bar
that stretches $\delta$ over original length $L_0$ has uniform axial strain
$\varepsilon$. **Shear strain** $\gamma$ measures angular distortion: the change
(in radians) of an originally right angle between two fibres.

```plot
{"title": "Elongation vs strain for L0 = 2 m", "xLabel": "strain epsilon (-)", "yLabel": "elongation delta (mm)", "xRange": [0, 0.01], "yRange": [0, 20], "grid": true, "functions": [{"expr": "2000*x", "label": "delta = epsilon * L0", "color": "#16a34a"}]}
```

Two distinctions matter. **Engineering strain** uses the original length $L_0$;
**true strain** $\varepsilon_t=\ln(L/L_0)$ uses the current length and is used for
large plastic deformation. And strain is *local*: in a tapered or non-uniform bar
it varies along the length, so we integrate $\delta=\int \varepsilon\,dx$ rather
than multiply.

```mermaid
flowchart LR
  D["Deformation"] --> A["Length change -> normal strain epsilon"]
  D --> B["Angle change -> shear strain gamma"]
  A --> M["Material law links stress and strain"]
  B --> M
```

Stress and strain are linked by the material's constitutive law — next.

**Next:** the stress-strain curve that every material has.
