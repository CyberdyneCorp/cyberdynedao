
# Why nature builds organic shapes

Natural structures look **organic** — smooth, branching, porous, curved — because
they are shaped by **selection under constraints**: do the job with the least
material, energy and growth time. A femur is hollow with a spongy interior; a leaf
spreads a vein network to feed every cell; a nautilus grows a logarithmic spiral.
None of these are arbitrary; each is close to an **optimum** for its loads.

Engineering borrows this in two ways: **biomimicry** (copy a working principle,
e.g. the kingfisher beak that inspired the Shinkansen nose) and **bio-inspired
optimisation** (let an algorithm rediscover nature-like form for our loads).

```mermaid
flowchart LR
  NAT["Natural form (bone, leaf, shell)"] --> PRIN["Extract principle"]
  PRIN --> MODEL["Model geometry + loads"]
  MODEL --> OPT["Optimise / generate"]
  OPT --> PART["Engineered organic part"]
```

A recurring theme is **material efficiency**: nature puts material only where
stress flows. Removing under-stressed material from a solid beam barely lowers
its stiffness at first but sharply cuts mass — the basis of lightweighting:

```plot
{"title": "Stiffness retained vs material removed", "xLabel": "fraction of material removed", "yLabel": "relative stiffness", "xRange": [0, 0.8], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1-0.5*x^2", "label": "stiffness falls slowly at first", "color": "#16a34a"}]}
```

**Next:** what biomimicry is, and its levels of abstraction.
