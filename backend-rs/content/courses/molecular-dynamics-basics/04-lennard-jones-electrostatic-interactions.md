
# Lennard-Jones & electrostatic interactions

Non-bonded forces dominate MD cost and physics. The **Lennard-Jones (LJ)**
potential models van der Waals interactions between two neutral atoms:

$$U_{LJ}(r) = 4\varepsilon\left[\left(\frac{\sigma}{r}\right)^{12} - \left(\frac{\sigma}{r}\right)^{6}\right].$$

The $r^{-12}$ term is steep **Pauli repulsion** (overlapping electron clouds);
the $r^{-6}$ term is attractive **dispersion** (London forces from instantaneous
dipoles). The well depth is $\varepsilon$ and the zero-crossing is at $\sigma$;
the minimum sits at $r_{min}=2^{1/6}\sigma$. **Electrostatics** uses Coulomb's
law between partial charges:

$$U_{C}(r) = \frac{1}{4\pi\varepsilon_0}\frac{q_i q_j}{r}.$$

Coulomb decays slowly ($r^{-1}$), so it cannot simply be truncated — long-range
methods like Particle-Mesh Ewald (covered later) are needed. LJ decays fast, so
a **cutoff** of $\sim 1$ nm is acceptable.

The LJ curve shows repulsion, an attractive well, and a flat tail:

```plot
{"title": "Lennard-Jones potential (sigma = 1, eps = 1)", "xLabel": "separation r/sigma", "yLabel": "energy / eps", "xRange": [0.9, 3], "yRange": [-1.5, 3], "grid": true, "functions": [{"expr": "4*((1/x)^12 - (1/x)^6)", "label": "U_LJ", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  NB["Non-bonded pair"] --> LJ["Lennard-Jones: short range, r^-6/r^-12"]
  NB --> CO["Coulomb: long range, r^-1"]
  LJ --> CUT["cutoff ~ 1 nm OK"]
  CO --> PME["needs Ewald/PME"]
```

**Next:** turning forces into motion with the Verlet integrator.
