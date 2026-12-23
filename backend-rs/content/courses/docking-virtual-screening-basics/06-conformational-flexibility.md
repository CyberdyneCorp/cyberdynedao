
# Conformational flexibility

A small molecule is not rigid. Single bonds rotate, so the same molecule can adopt
many three-dimensional shapes, or **conformers**. Each **rotatable bond** adds a
**torsion** (dihedral) degree of freedom. If each torsion has roughly $k$
preferred values, a ligand with $n$ rotatable bonds has on the order of $k^n$
conformers — the combinatorics explode quickly.

```plot
{"title": "Conformers grow exponentially with rotatable bonds", "xLabel": "rotatable bonds n", "yLabel": "approx. conformers (3^n)", "xRange": [0, 8], "yRange": [0, 600], "grid": true, "functions": [{"expr": "3^x", "label": "~3 states per torsion", "color": "#dc2626"}]}
```

Each torsion has its own energy profile. Rotating about an ethane-like bond gives a
periodic potential with minima at staggered angles and maxima at eclipsed ones —
the **torsional potential** that force fields encode.

```plot
{"title": "A torsional potential vs dihedral angle", "xLabel": "dihedral (rad)", "yLabel": "energy (a.u.)", "xRange": [0, 6.3], "yRange": [0, 2], "grid": true, "functions": [{"expr": "1-cos(3*x)", "label": "3-fold torsion", "color": "#16a34a"}]}
```

Docking must explore this flexibility. **Rigid docking** keeps the ligand fixed and
only searches its placement; **flexible-ligand docking** also samples torsions,
which is now standard. Some methods even allow **flexible receptor** side chains.
More flexibility means a more realistic model but a far larger search space — the
core tension we manage with search algorithms and scoring.

```mermaid
flowchart LR
  RB["Rotatable bonds"] --> CONF["Many conformers"]
  CONF --> SEARCH["Search: rigid vs\nflexible ligand/receptor"]
  SEARCH --> COST["More DOF = harder search"]
```

**Next:** putting it together in a first docking run.
