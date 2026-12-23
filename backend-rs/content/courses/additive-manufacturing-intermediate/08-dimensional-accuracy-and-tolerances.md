
# Dimensional accuracy and tolerances

AM parts deviate from nominal through **shrinkage**, **stair-stepping**, **beam/
bead spreading** and **distortion**. As-built tolerances are coarser than CNC —
roughly ±0.1-0.5 mm for metal PBF — so critical features are printed oversize and
**finish-machined**.

**Stair-stepping** dominates surface roughness on slopes. For a surface inclined
at angle $\theta$ from horizontal and layer thickness $t$, the theoretical
roughness scales as:

$$R_a \approx \frac{t}{4}\,\cos\theta \quad\text{(cusp height } \propto t\cos\theta).$$

Near-vertical walls ($\theta \to 90°$) are smooth; near-horizontal up-facing
surfaces show pronounced steps. Reduce $t$ or reorient to improve:

```plot
{"title": "Stair-step roughness vs surface angle (t = 0.05 mm)", "xLabel": "surface angle theta (rad)", "yLabel": "roughness Ra (um)", "xRange": [0.05, 1.55], "yRange": [0, 14], "grid": true, "functions": [{"expr": "12.5*cos(x)", "label": "Ra ~ (t/4) cos(theta)", "color": "#2563eb"}]}
```

Account for **shrinkage** with a scaling factor and inspect with GD&T:

```python
def compensate_shrinkage(nominal_mm, shrink_pct):
    # Pre-scale CAD dimension so the printed part lands on nominal.
    return nominal_mm / (1.0 - shrink_pct / 100.0)

# 0.7% shrink on a 100 mm feature -> model it at:
print(round(compensate_shrinkage(100.0, 0.7), 3))   # -> 100.705 mm
```

Best practice: orient critical surfaces vertically, add **machining stock** to
toleranced faces, and verify with CMM/CT scanning.

**Next:** quick knowledge check on PBF and AM materials.
