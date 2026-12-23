# In-silico ADMET pipelines and design triage

In modern discovery, ADMET prediction is woven into the **design-make-test-
analyze (DMTA)** loop *before* synthesis. A production pipeline scores every
proposed molecule across many endpoints and surfaces trade-offs to the chemist.

```mermaid
flowchart LR
  D[Designed molecule] --> Filt[Drug-likeness filters]
  Filt --> Phys[Solubility / logP / PSA]
  Phys --> Perm[Permeability / P-gp]
  Perm --> Met[Metabolism / CYP]
  Met --> Tox[hERG / DILI / Ames]
  Tox --> Score[Multi-parameter score]
  Score --> Chem[Chemist decision]
```

Rather than pass/fail on each axis, teams use **multi-parameter optimization
(MPO)** — e.g. the CNS MPO score — combining endpoints into a single desirability
that respects the trade-offs (a fix for one property must not wreck another).

```plot
{"title": "Desirability vs an ADMET property", "xLabel": "Property value", "yLabel": "Desirability", "xRange": [0,10], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "exp(-((x-5)/2)^2)", "label": "Gaussian desirability", "color": "#16a34a"}]}
```

Best practices that make these pipelines trustworthy: report **uncertainty and
applicability domain** with every prediction; track **prospective** accuracy as
new assay data arrives (closing the loop); and treat predictions as *prioritizers*
that focus expensive experiments, not replacements for them. Open tools like
**ADMET-AI**, **SwissADME**, **pkCSM** and **TDC** make these workflows
accessible.

**Next:** test your advanced ADMET mastery.
