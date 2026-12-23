
# Pose validation and metrics

A docking engine returns many scored poses; deciding which to trust requires
**validation metrics** beyond the raw score. The workhorse is **re-docking**: dock
a ligand whose bound structure is known and measure the **RMSD** of the top pose to
the crystal pose. Success is usually $\text{RMSD} < 2\,\text{Å}$.

For benchmarking across a target, the **success rate** is the fraction of cases
where a near-native pose appears at rank 1 (pose-prediction power), or anywhere in
the top $N$ (sampling power). Beyond geometry, **interaction fingerprints** encode
which contacts a pose makes (H-bonds, hydrophobic, ionic) as a bit vector, letting
you compare a pose to a known binding mode by similarity.

```mermaid
flowchart LR
  POSES["Scored poses"] --> CLUST["Cluster by RMSD"]
  CLUST --> REDOCK["Re-dock validation"]
  REDOCK --> IFP["Interaction fingerprint match"]
  IFP --> TRUST["Trust a recurring,\ncontact-consistent pose"]
```

A recurring trap is **score-RMSD discordance**: the best-scoring pose is not always
the most native-like. Clustering poses and inspecting the most populated cluster
often beats taking the single top score.

```plot
{"title": "Top-pose success vs RMSD cutoff (benchmark)", "xLabel": "RMSD cutoff (Angstrom)", "yLabel": "success rate", "xRange": [0, 5], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+(1.8/x)^4)", "label": "cumulative success", "color": "#2563eb"}]}
```

**Next:** scaling a single target up toward screening.
