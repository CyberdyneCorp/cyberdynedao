
# Materials and microstructure in AM

AM materials span **polymers** (PLA, ABS, PETG, nylon PA12, PEEK), **metals**
(Ti-6Al-4V, AlSi10Mg, Inconel 718, 316L stainless, maraging steel),
**photopolymers** and **ceramics/composites**. The defining feature of fusion AM
is an **extreme thermal history**: cooling rates of $10^3$-$10^6$ K/s and
repeated reheating from subsequent layers.

```mermaid
flowchart TB
  POWDER["Metal powder"] --> MELT["Rapid melt"]
  MELT --> SOLID["Directional, rapid solidification"]
  SOLID --> COL["Columnar grains along build (Z)"]
  COL --> CYCLE["Reheat from next layers"]
  CYCLE --> HT["Heat treat / HIP -> equiaxed, dense"]
```

This produces **fine, often columnar grains** aligned with the steep thermal
gradient $G$ along the build direction, and metastable phases (e.g. martensitic
$\alpha'$ in Ti-6Al-4V). Solidification morphology is read from a **$G$ vs
solidification rate $R$** map: high $G/R$ favors planar/columnar growth, low
$G/R$ favors equiaxed. The **cooling rate** $G\cdot R$ sets the dendrite arm
spacing:

$$\lambda \approx A \,(G R)^{-n}, \qquad n \approx 0.3\text{-}0.5.$$

```plot
{"title": "Secondary dendrite arm spacing vs cooling rate", "xLabel": "log10 cooling rate G*R (K/s)", "yLabel": "arm spacing lambda (um)", "xRange": [2, 6], "yRange": [0, 12], "grid": true, "functions": [{"expr": "50*exp(-0.9*x)", "label": "finer microstructure at high cooling rate", "color": "#16a34a"}]}
```

Post-processing matters: **hot isostatic pressing (HIP)** closes internal pores,
and **heat treatment** relaxes residual stress and tunes phases. Properties are
**anisotropic** — Z-direction strength and ductility are typically lower.

**Next:** residual stress, distortion and how to control them.
