
# Trajectory analysis: RMSD, PCA & Markov models

A trajectory is high-dimensional; analysis projects it onto interpretable
coordinates. **RMSD** (root-mean-square deviation, after optimal alignment)
measures how far a structure has drifted from a reference; **RMSF**
(root-mean-square fluctuation) measures per-residue flexibility. **Principal
component analysis (PCA)** diagonalises the coordinate covariance matrix; the top
eigenvectors are large-amplitude collective motions, and projecting onto them
gives the **essential dynamics**.

**Markov state models (MSMs)** discretise conformational space into states and
estimate a transition matrix $T(\tau)$ from observed jumps over a lag time
$\tau$. Eigenvalues of $T$ give relaxation timescales; slow eigenvectors reveal
metastable states and pathways, letting many short trajectories be stitched into
long-timescale kinetics (PyEMMA, MSMBuilder, MDAnalysis, MDTraj).

RMSD typically rises then plateaus as a structure equilibrates around a basin:

```plot
{"title": "Backbone RMSD over a trajectory", "xLabel": "time (ns)", "yLabel": "RMSD (nm)", "xRange": [0, 10], "yRange": [0, 0.5], "grid": true, "functions": [{"expr": "0.35*(1 - exp(-0.6*x))", "label": "RMSD plateau = equilibrated", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  TRAJ["Trajectory"] --> RMSD["RMSD / RMSF"]
  TRAJ --> PCA["PCA -> essential dynamics"]
  TRAJ --> MSM["Discretise + transition matrix"]
  MSM --> KIN["Slow eigenvectors -> kinetics & states"]
```

**Next:** machine-learned interatomic potentials.
