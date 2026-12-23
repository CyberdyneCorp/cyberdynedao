
# Crystal structures & the unit cell

Most metals and ceramics are **crystalline**: atoms repeat on a periodic
lattice. The smallest repeating block is the **unit cell**. Three structures
dominate the metals:

- **BCC** (body-centred cubic) — Fe (room T), W, Cr. 2 atoms/cell.
- **FCC** (face-centred cubic) — Al, Cu, Ni, γ-Fe. 4 atoms/cell, very ductile.
- **HCP** (hexagonal close-packed) — Mg, Ti, Zn. 6 atoms/cell, fewer slip
  systems → less ductile.

A key descriptor is the **atomic packing factor** (APF), the fraction of space
filled by hard-sphere atoms:

$$\mathrm{APF} = \frac{n \cdot \tfrac{4}{3}\pi r^3}{a^3},$$

where $n$ is atoms per cell, $r$ the atomic radius and $a$ the lattice
parameter. FCC and HCP are **close-packed** at $\mathrm{APF}=0.74$; BCC is
$0.68$. Higher packing and more **slip systems** generally mean more ductility.

```mermaid
flowchart TB
  C["Crystalline metal"] --> BCC["BCC: APF 0.68, n=2 (Fe, W)"]
  C --> FCC["FCC: APF 0.74, n=4 (Al, Cu)"]
  C --> HCP["HCP: APF 0.74, n=6 (Mg, Ti)"]
```

**Polymorphism** matters in practice: iron transforms from BCC (ferrite) to FCC
(austenite) on heating past ~912 °C — the basis of all steel heat treatment.

**Next:** how we describe elastic deformation — stress and strain.
