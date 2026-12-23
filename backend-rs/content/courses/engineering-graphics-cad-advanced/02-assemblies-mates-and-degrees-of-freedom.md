
# Assemblies, mates and degrees of freedom

An **assembly** positions component instances with **mates** (SOLIDWORKS) or
**constraints** (Creo/NX): coincident, concentric, parallel, distance, angle.
Each rigid body starts with **6 DOF**; every mate removes some. A fully
constrained component has 0 DOF; a mechanism deliberately leaves DOF to allow
motion.

The **Gruebler / Kutzbach** mobility equation predicts a planar mechanism's
degrees of freedom from links and joints:

$$M = 3(n - 1) - 2 j_1 - j_2,$$

where $n$ is links (including ground), $j_1$ lower (1-DOF) pairs, $j_2$ higher
(2-DOF) pairs. A four-bar linkage: $n=4$, $j_1=4$, $j_2=0 \Rightarrow M = 3(3) -
8 = 1$ — one input drives it.

```plot
{"title": "Planar mechanism mobility M vs number of 1-DOF joints (n=4 links)", "xLabel": "number of lower pairs j1", "yLabel": "mobility M", "xRange": [2, 6], "yRange": [-3, 4], "grid": true, "functions": [{"expr": "9 - 2*x", "label": "M = 3(n-1) - 2 j1", "color": "#2563eb"}]}
```

```python
def kutzbach(n_links, j1_lower, j2_higher=0):
    return 3 * (n_links - 1) - 2 * j1_lower - j2_higher

print(kutzbach(4, 4))   # 1  -> four-bar linkage (1 DOF)
print(kutzbach(6, 7))   # 1  -> six-bar linkage
print(kutzbach(3, 3))   # 0  -> rigid structure (a triangle)
```

```mermaid
flowchart LR
  C["Component - 6 DOF"] --> M1["Concentric -> remove 4"]
  M1 --> M2["Coincident face -> remove 1"]
  M2 --> M3["Parallel/angle -> remove last"]
  M3 --> FIX["Fully constrained - 0 DOF"]
```

Over-defining mates creates conflicts; under-defining leaves parts free to drift.

**Next:** the geometric kernel — B-rep and the NURBS math beneath the surfaces.
