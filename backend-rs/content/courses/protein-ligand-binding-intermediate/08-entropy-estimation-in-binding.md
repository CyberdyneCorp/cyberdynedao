
# Entropy estimation in binding

Entropy is the hardest term to compute, yet often decisive. Binding loses
**translational and rotational** entropy of the ligand (a roughly fixed cost of
several kcal/mol at room temperature) and **conformational** entropy as flexible
groups become rigid, while gaining **solvent** entropy from released water.

Two classical estimators of the configurational (vibrational) entropy from an MD
trajectory are:

- **Normal-mode analysis (NMA)** — diagonalise the mass-weighted Hessian and sum
  harmonic-oscillator entropies of each mode; expensive and noisy.
- **Quasi-harmonic analysis** — build the covariance matrix of atomic
  fluctuations and treat its eigenvalues as effective modes.

For a single harmonic mode of frequency $\nu$, the entropy rises as the mode
softens (lower frequency, larger amplitude):

```plot
{"title": "Harmonic-oscillator entropy vs mode 'looseness'", "xLabel": "amplitude (arb.)", "yLabel": "vibrational entropy (arb.)", "xRange": [0.2, 6], "yRange": [0, 4], "grid": true, "functions": [{"expr": "log(1+x)", "label": "S ∝ ln(amplitude)", "color": "#2563eb"}]}
```

Because entropy estimates are noisy, many practitioners drop $-T\Delta S$ in
MM/GBSA when ranking similar ligands, assuming it largely cancels — a shortcut
that fails when ligands differ in flexibility.

**Next:** the thermodynamic cycle that frames free-energy methods.
