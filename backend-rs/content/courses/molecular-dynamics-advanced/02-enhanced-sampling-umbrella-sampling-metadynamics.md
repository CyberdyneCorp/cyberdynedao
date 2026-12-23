
# Enhanced sampling: umbrella sampling & metadynamics

Plain MD is trapped by **free-energy barriers**: a process that takes
microseconds to milliseconds is rarely seen in a nanosecond run. **Enhanced
sampling** adds a bias along chosen **collective variables (CVs)** — distances,
dihedrals, coordination numbers — to flatten barriers.

**Umbrella sampling** runs many windows, each with a harmonic restraint pinning
the CV to a different value; the **weighted histogram analysis method (WHAM)** or
MBAR stitches the windows into a **potential of mean force (PMF)**, the free
energy along the CV. **Metadynamics** instead deposits Gaussian "hills" of bias
into already-visited regions, progressively filling wells so the system escapes;
**well-tempered metadynamics** shrinks the hills over time for convergence. The
accumulated bias is the negative of the free-energy surface.

A double-well PMF along a reaction coordinate shows the barrier enhanced sampling
must overcome:

```plot
{"title": "Potential of mean force along a collective variable", "xLabel": "collective variable", "yLabel": "free energy G (kJ/mol)", "xRange": [-3, 3], "yRange": [-2, 12], "grid": true, "functions": [{"expr": "x^4 - 5*x^2 + 6", "label": "double-well PMF", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  CV["Choose collective variables"] --> US["Umbrella sampling: harmonic windows"]
  CV --> MD["Metadynamics: deposit Gaussian hills"]
  US --> WHAM["WHAM/MBAR -> PMF"]
  MD --> FES["Bias -> free-energy surface"]
```

**Next:** parallel tempering with replica exchange.
