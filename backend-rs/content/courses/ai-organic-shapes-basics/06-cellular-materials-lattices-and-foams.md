
# Cellular materials, lattices and foams

Nature rarely uses solid material; it uses **cellular** material — bone, wood,
cork, sponge — a network of struts or walls with voids. Engineered versions are
**foams** (random cells) and **lattices** (periodic unit cells: BCC, octet-truss,
honeycomb). They trade a little stiffness for a large drop in weight, plus energy
absorption and surface area.

```mermaid
flowchart TB
  SOLID["Solid material"] --> CELL["Introduce voids"]
  CELL --> FOAM["Random foam (stochastic)"]
  CELL --> LAT["Periodic lattice (unit cell)"]
  LAT --> STRUT["Strut: BCC, FCC, octet-truss"]
  LAT --> SURF["Surface: gyroid, Schwarz-P (TPMS)"]
```

The key descriptor is **relative density** $\bar{\rho} = \rho^*/\rho_s$ — the
fraction of space filled with solid. Gibson and Ashby's scaling law links the
foam's modulus to the solid's:

$$\frac{E^*}{E_s} = C\,\bar{\rho}^{\,n},$$

with $n\approx 2$ for bending-dominated cells (most foams) and $n\approx 1$ for
stretching-dominated ones (octet-truss). The exponent is everything: at 20 %
density a stretching lattice is far stiffer than a bending foam.

```plot
{"title": "Gibson-Ashby: relative modulus vs relative density", "xLabel": "relative density rho*/rhos", "yLabel": "relative modulus E*/Es", "xRange": [0.05, 0.6], "yRange": [0, 0.6], "grid": true, "functions": [{"expr": "x^2", "label": "bending-dominated (n=2)", "color": "#dc2626"}, {"expr": "0.9*x", "label": "stretching-dominated (n=1)", "color": "#16a34a"}]}
```

Because cellular geometry is hard to machine but easy to 3D print, lattices are
where organic design and additive manufacturing meet.

**Next:** curvature and minimal surfaces — the geometry of smooth form.
