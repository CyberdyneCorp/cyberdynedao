
# Molecular mechanics vs quantum methods

Two broad families compute molecular energies. **Molecular mechanics (MM)** uses
force fields: it treats atoms as classical balls and springs, ignores electrons
explicitly, and is fast enough for thousands to millions of atoms. **Quantum
mechanics (QM)** solves (approximately) the electronic Schrödinger equation, so it
can describe **bond breaking, charge transfer and electronic states** that MM
cannot — but at a steep cost.

QM methods span a ladder of accuracy and expense: **semi-empirical** (fast,
parameterised), **density functional theory (DFT)** (the workhorse), and
**post-Hartree–Fock** wavefunction methods (highly accurate, very expensive). Cost
scales roughly as $N^3$ to $N^7$ in the number of basis functions, versus near
$N \log N$ for well-implemented MM. **QM/MM** schemes combine both: a small reactive
region is treated with QM, the surroundings with MM.

```mermaid
flowchart LR
  E["Energy method"] --> MM["Molecular mechanics: fast, no electrons"]
  E --> QM["Quantum: electrons explicit"]
  QM --> SE["Semi-empirical"]
  QM --> DFT["DFT"]
  QM --> PHF["Post-Hartree-Fock"]
  MM --> QMMM["QM/MM hybrid"]
  QM --> QMMM
```

The cost gap grows fast with system size. Comparing a cubic MM-like scaling with a
much steeper QM-like power makes the trade-off concrete:

```plot
{"title": "Compute cost vs system size", "xLabel": "system size (relative)", "yLabel": "cost (relative)", "xRange": [1, 6], "yRange": [0, 100], "grid": true, "functions": [{"expr": "x^3", "label": "MM ~ N^3 region", "color": "#16a34a"}, {"expr": "x^4", "label": "QM steeper scaling", "color": "#dc2626"}]}
```

**Next:** turning coordinates into pictures with a molecular viewer.
