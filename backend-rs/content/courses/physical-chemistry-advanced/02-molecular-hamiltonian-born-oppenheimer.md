
# Molecular Hamiltonian & Born–Oppenheimer

A molecule's Hamiltonian contains kinetic energy of nuclei and electrons plus
all Coulomb interactions among them. Solving it exactly is intractable beyond a
few electrons, so we make the **Born–Oppenheimer approximation**: because nuclei
are thousands of times heavier than electrons, they move much more slowly, and we
can freeze the nuclei, solve the *electronic* Schrödinger equation at fixed
geometry, and obtain the electronic energy $E_{\text{elec}}(\mathbf{R})$ as a
function of nuclear coordinates.

That function is the **potential energy surface (PES)**. Minima are stable
structures; first-order saddle points are transition states; the steepest-descent
path connecting them is the reaction coordinate. Near a minimum the PES is
approximately harmonic, $V \approx \tfrac{1}{2}k(R-R_0)^2$ — the parabola that
defines vibrational frequencies:

```plot
{"title": "Harmonic approximation to a PES minimum", "xLabel": "displacement R − R0", "yLabel": "potential energy V (relative)", "xRange": [-4, 4], "yRange": [0, 8], "grid": true, "functions": [{"expr": "0.5*x^2", "label": "V ≈ ½ k (R−R0)²", "color": "#16a34a"}]}
```

Forces on the nuclei are $-\nabla_{\mathbf{R}} E_{\text{elec}}$, the foundation
of **geometry optimization** and **ab initio molecular dynamics**.

```mermaid
flowchart LR
  HAM["Full molecular Hamiltonian"] -->|"freeze nuclei (BO)"| ELEC["Electronic Schrödinger eqn at fixed R"]
  ELEC --> PES["E_elec(R) = potential energy surface"]
  PES --> OPT["Geometry optimization / dynamics"]
```

**Next:** how we actually solve the electronic problem — HF and DFT.
