
# Scoring functions

A **scoring function** estimates binding affinity (or a proxy) for a pose. Three
families exist. **Force-field-based** scores sum physics terms — van der Waals,
electrostatics, hydrogen bonds — from molecular mechanics. **Empirical** scores
(e.g. Glide SP/XP, Vina) fit weighted terms to experimental affinities.
**Knowledge-based** scores derive statistical potentials from observed atom-pair
distances in crystal structures (PMF, DrugScore).

A typical empirical form is
$$\Delta G_{bind} = \Delta G_{vdW} + \Delta G_{Hbond} + \Delta G_{elec} +
\Delta G_{desolv} + \Delta G_{rot},$$
where the last penalises lost rotational entropy on binding. No single function
is universally accurate; **consensus scoring** averages several to reduce error.
Scoring is the weakest link in docking — good at finding poses, poorer at
ranking affinities.

```mermaid
flowchart TB
  POSE["Docked pose"] --> FF["Force-field terms"]
  POSE --> EMP["Empirical fitted terms"]
  POSE --> KB["Knowledge-based potentials"]
  FF --> CS["Consensus score"]
  EMP --> CS
  KB --> CS
  CS --> RANK["Ranked compounds"]
```

The van der Waals contribution follows a Lennard-Jones-like well — attractive
at moderate distance, sharply repulsive on clash:

```plot
{"title": "van der Waals interaction energy", "xLabel": "interatomic distance (relative)", "yLabel": "energy", "xRange": [1, 6], "yRange": [-2, 4], "grid": true, "functions": [{"expr": "1/x^6*40-1/x^3*8", "label": "Lennard-Jones-like", "color": "#2563eb"}]}
```

**Next:** describing what a binder must look like with pharmacophores.
