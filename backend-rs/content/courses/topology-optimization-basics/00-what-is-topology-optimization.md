
# What is topology optimization?

**Topology optimization** asks a deceptively simple question: given a design
domain, a set of loads and supports, and a limited amount of material, *where
should the material go* to make the structure perform best? Unlike sizing
optimization (tune a thickness) or shape optimization (move a boundary), topology
optimization is free to create holes, branches and entirely new connectivity. The
result often looks organic — like bone or a tree — because nature solves the same
problem.

Formally we cover the domain with a fine mesh and let an indicator field decide,
element by element, whether material is present. The classic objective is to
minimise **compliance** $c = \mathbf{u}^\top \mathbf{K}\,\mathbf{u}$ (equivalently
maximise stiffness) subject to using no more than a fraction $V_f$ of the domain
volume.

```mermaid
flowchart LR
  D["Design domain + loads + supports"] --> V["Choose volume fraction Vf"]
  V --> O["Optimize material layout"]
  O --> R["Stiff, lightweight structure"]
```

A coarse mental model: stiffness rises steeply as you add the first material along
the load path, then with diminishing returns.

```plot
{"title": "Stiffness gain vs material added", "xLabel": "volume fraction", "yLabel": "relative stiffness", "xRange": [0, 1], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1 - exp(-4*x)", "label": "diminishing returns", "color": "#2563eb"}]}
```

**Next:** sizing vs shape vs topology optimization.
