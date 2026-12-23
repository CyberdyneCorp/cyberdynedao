
# Protein engineering and de novo design

We reshape proteins two ways. **Directed evolution** (Frances Arnold, Nobel
2018) mimics natural selection in the lab: diversify a gene by error-prone PCR or
DNA shuffling, screen or select for an improved variant, and iterate. It needs no
mechanistic model — only a good assay — and has produced enzymes for non-natural
chemistry and improved stability.

**Rational and computational design** instead reason from structure. **Rosetta**
optimises sequence on a fixed backbone; deep learning now leads: **ProteinMPNN**
designs sequences for a target backbone, and **RFdiffusion** generates entirely
new backbones by denoising diffusion, enabling **de novo** binders, enzymes and
scaffolds validated experimentally.

```mermaid
flowchart LR
  DE["Directed evolution: mutate -> screen -> select"] --> VAR["Improved variant"]
  CD["Computational: RFdiffusion backbone"] --> MP["ProteinMPNN sequence"]
  MP --> AF["AlphaFold filter"] --> LAB["Express & test"]
```

Each round of directed evolution gives diminishing-returns gains as a property
approaches its functional ceiling — fitness rises and saturates:

```plot
{"title": "Fitness gain across evolution rounds", "xLabel": "round", "yLabel": "relative activity", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+2)", "label": "activity", "color": "#16a34a"}]}
```

**Next:** designing inhibitors and drugs against protein targets.
