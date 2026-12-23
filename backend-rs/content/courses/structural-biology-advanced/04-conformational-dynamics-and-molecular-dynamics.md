
# Conformational dynamics and molecular dynamics

A crystal structure is a single snapshot, but proteins **breathe** — loops open,
domains hinge, side chains rotate. These motions are often the function:
substrate access, allosteric signalling and catalysis all rely on dynamics.
**Molecular dynamics (MD)** simulates them by integrating Newton's equations for
every atom under an empirical **force field** (AMBER, CHARMM), advancing in
~2 femtosecond steps so that bond vibrations are resolved.

The catch is timescale: many biological motions take microseconds to
milliseconds, requiring billions of steps. Special hardware (Anton), GPUs and
**enhanced-sampling** methods (replica exchange, metadynamics, Markov state
models) extend reach. Analysis treats the trajectory as an ensemble sampling the
free-energy landscape, revealing metastable states and pathways invisible to a
static model.

```mermaid
flowchart LR
  STRUCT["Starting structure"] --> FF["Force field + solvent"]
  FF --> INT["Integrate Newton's eqns (~2 fs steps)"]
  INT --> TRAJ["Trajectory (ensemble)"]
  TRAJ --> ANALYSIS["Free-energy landscape, MSM, pathways"]
  ANALYSIS --> INSIGHT["Mechanism, cryptic pockets, kinetics"]
```

Accessible simulation length grows linearly with raw compute, but reaching ever
slower processes hits diminishing returns — useful sampling of rare events
saturates with wall-clock time:

```plot
{"title": "Conformational states sampled vs simulation time", "xLabel": "simulation time (relative)", "yLabel": "rare states sampled (relative)", "xRange": [0, 10], "yRange": [0, 1.2], "grid": true, "functions": [{"expr": "x/(x+2)", "label": "diminishing returns on rare events", "color": "#16a34a"}]}
```

**Next:** structure-based drug design and docking.
