
# Generative design vs topology optimization

The two terms are often confused. **Topology optimization** answers a precise
mathematical question: given one load case, one objective and a volume budget,
where should material go? It returns *one* optimized material layout for the
problem as posed.

**Generative design** is broader. It wraps optimization (often topology
optimization as its engine) in an automated loop that sweeps *multiple* objectives,
*multiple* materials and *multiple* manufacturing methods, and returns a whole
**portfolio** of candidates the engineer compares. Topology optimization is a
solver; generative design is a workflow around it.

```mermaid
flowchart LR
  SPEC["Problem spec"] --> GD["Generative design workflow"]
  GD --> M1["Material A, 3-axis CNC"]
  GD --> M2["Material B, additive"]
  GD --> M3["Material C, casting"]
  M1 --> TO1["Topology optimization run"]
  M2 --> TO2["Topology optimization run"]
  M3 --> TO3["Topology optimization run"]
  TO1 --> PORT["Portfolio of candidates"]
  TO2 --> PORT
  TO3 --> PORT
```

Both rely on the same underlying physics: minimize **compliance** $C =
\mathbf{U}^{\top}\mathbf{K}\mathbf{U}$ (equivalently maximize stiffness) for a
given amount of material. As the allowed volume fraction rises, the achievable
compliance falls — stiffer, but heavier:

```plot
{"title": "Achievable compliance vs allowed material volume fraction", "xLabel": "volume fraction", "yLabel": "minimum compliance (relative)", "xRange": [0.1, 1.0], "yRange": [0, 4], "grid": true, "functions": [{"expr": "0.3/x", "label": "compliance ~ 1/volume", "color": "#16a34a"}]}
```

A practical rule: reach for **topology optimization** when the problem is single,
well defined and you want the optimum; reach for **generative design** when you
want to explore many what-ifs and let manufacturing constraints shape the field.

**Next:** how the iterative engine actually proposes geometry.
