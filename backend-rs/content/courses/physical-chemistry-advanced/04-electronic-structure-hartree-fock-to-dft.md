
# Electronic structure: Hartree–Fock to DFT

The electronic Schrödinger equation is solved approximately by **electronic
structure methods**. **Hartree–Fock (HF)** writes the wavefunction as a single
Slater determinant of molecular orbitals and treats electron–electron repulsion
as an averaged (mean) field, solved self-consistently (the SCF cycle). HF misses
**electron correlation**; post-HF methods (MP2, coupled cluster CCSD(T) — the
"gold standard") recover it at steep computational cost.

**Density functional theory (DFT)** reformulates the problem in terms of the
electron density $n(\mathbf{r})$ rather than the many-electron wavefunction. The
Hohenberg–Kohn theorems guarantee the ground-state energy is a functional of the
density, and the Kohn–Sham equations make it practical. DFT (with functionals
like B3LYP or PBE) offers a favourable accuracy/cost balance and dominates
applied molecular modeling. Cost scales steeply with system size $N$ — roughly
$N^3$ for DFT versus $N^7$ for CCSD(T):

```plot
{"title": "Computational cost vs system size (illustrative scaling)", "xLabel": "system size N (relative)", "yLabel": "cost (relative)", "xRange": [1, 6], "yRange": [0, 250], "grid": true, "functions": [{"expr": "x^3", "label": "DFT ~ N³", "color": "#2563eb"}, {"expr": "x^4", "label": "MP2-like ~ N⁴", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  HF["Hartree–Fock (mean field)"] -->|"add correlation"| POST["MP2 / CCSD(T)"]
  HF -->|"density functional"| DFT["DFT (Kohn–Sham)"]
  DFT --> APP["Applied molecular modeling"]
  POST --> APP
```

**Next:** bridging quantum energy levels to bulk thermodynamics — partition
functions.
