
# The Schrödinger equation & quantization

At molecular scales, particles obey quantum mechanics. The **time-independent
Schrödinger equation** determines the allowed stationary states:

$$\hat{H}\psi = E\psi, \qquad \hat{H} = -\frac{\hbar^2}{2m}\nabla^2 + V(\mathbf{r}),$$

where $\psi$ is the wavefunction, $\hat{H}$ the Hamiltonian, and $|\psi|^2$ the
probability density. **Quantization** — discrete energy levels — emerges from
boundary conditions. For a **particle in a 1D box** of length $L$:

$$E_n = \frac{n^2 h^2}{8 m L^2}, \qquad \psi_n(x) = \sqrt{\tfrac{2}{L}}\sin\!\frac{n\pi x}{L}, \quad n = 1,2,3,\dots$$

Energies scale as $n^2$, so the spacing widens as $n$ grows — the parabolic
ladder of levels:

```plot
{"title": "Particle-in-a-box energy levels E_n ∝ n^2", "xLabel": "quantum number n", "yLabel": "energy E_n (relative)", "xRange": [0, 6], "yRange": [0, 36], "grid": true, "functions": [{"expr": "x^2", "label": "E_n ∝ n²", "color": "#2563eb"}]}
```

This simple model already explains why confining electrons (e.g. in conjugated
dyes or quantum dots) shifts their absorption colour, and it underpins the
basis-set picture used in computational chemistry.

```mermaid
flowchart LR
  BC["Boundary conditions (ψ=0 at walls)"] --> QN["Allowed quantum numbers n"]
  QN --> EL["Discrete energy levels E_n ∝ n²"]
  EL --> SP["Spectroscopic transitions"]
```

**Next:** scaling from one particle to whole molecules — the molecular
Hamiltonian.
