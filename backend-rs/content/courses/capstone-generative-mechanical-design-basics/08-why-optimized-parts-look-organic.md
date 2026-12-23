
# Why optimized parts look organic

The skeletal, bone-like shapes optimizers produce are not a style choice — they
fall out of the physics. Material is expensive (it adds mass), so the optimizer
keeps it only along **principal stress paths**, the directions in which load
actually flows. The result resembles trabecular bone or a tree branch because
nature solves the same minimise-mass-at-required-stiffness problem.

A classic illustration is the **Michell truss**: the theoretically lightest
structure to carry a load to a support is a fan of curved members following
principal stress trajectories — almost exactly what topology optimization
rediscovers numerically.

```plot
{"title": "Specific stiffness rises as material moves to load paths", "xLabel": "optimization iteration", "yLabel": "stiffness per unit mass (norm.)", "xRange": [0, 30], "yRange": [0, 1.2], "grid": true, "functions": [{"expr": "1-exp(-0.4*x)", "label": "specific stiffness", "color": "#16a34a"}]}
```

Two practical consequences:

- **Hollow and branched** geometry is hard to machine but natural for **additive
  manufacturing**, which is why the two technologies pair so well.
- The shapes have **smooth, curved fillets** that lower stress concentrations,
  improving fatigue life compared with the sharp corners of a blocky bracket.

So "organic" is really "efficient": every strut earns its mass by carrying load.

**Next:** the full capstone arc you will execute.
