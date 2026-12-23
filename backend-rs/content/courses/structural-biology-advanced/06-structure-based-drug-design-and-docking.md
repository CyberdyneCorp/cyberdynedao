
# Structure-based drug design and docking

Knowing a target's 3D structure lets chemists design molecules to fit it —
**structure-based drug design (SBDD)**. The cycle: solve the target structure
(often with a bound ligand), identify a druggable pocket, design or screen
molecules that complement it, test affinity, then refine using the new
complex structure. HIV protease inhibitors and the kinase inhibitor imatinib are
landmark successes.

**Molecular docking** predicts how a small molecule binds: software (AutoDock
Vina, Glide) samples poses in the pocket and scores each by an approximate
binding energy from shape complementarity, hydrogen bonds and hydrophobic
contacts. **Virtual screening** docks millions of library compounds to rank
candidates cheaply before synthesis. **Fragment-based** design instead starts
from tiny, weakly binding fragments found by crystallography or NMR and grows or
links them. Scoring-function accuracy remains the central limitation, so
predictions are confirmed experimentally.

```mermaid
flowchart LR
  TARGET["Target structure + pocket"] --> DOCK["Dock library (sample + score poses)"]
  DOCK --> RANK["Rank candidates (virtual screen)"]
  RANK --> TEST["Synthesize and assay top hits"]
  TEST --> XRAY["Co-crystal / cryo-EM of complex"]
  XRAY --> OPT["Optimize affinity (design cycle)"]
  OPT --> DOCK
```

Binding strength follows simple mass-action: fractional occupancy of the target
rises hyperbolically with inhibitor concentration relative to its $K_d$:

```plot
{"title": "Target occupancy vs inhibitor concentration", "xLabel": "inhibitor / K_d", "yLabel": "fractional occupancy", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "occupancy = [I]/([I]+K_d)", "color": "#2563eb"}]}
```

**Next:** AI structure prediction and design.
