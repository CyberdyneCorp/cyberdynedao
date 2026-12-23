
# Disease biology as perturbed networks

Disease is rarely one broken gene acting alone. It is a **perturbation of a
biological system**: a mutation, an environmental insult or an ageing process
shifts the activity of many genes and proteins, and the phenotype emerges from
the altered network. To find a target we ask which node, if nudged, would push
the system back toward health.

The **central dogma** — DNA → RNA → protein — is also a chain of *interventable
steps*. We can silence a transcript (antisense, siRNA), block a protein's active
site (small molecule), or neutralise a secreted protein (antibody). The level we
choose constrains the modality.

```mermaid
flowchart LR
  DNA["Gene (DNA)"] -->|transcription| RNA["mRNA"]
  RNA -->|translation| PROT["Protein"]
  PROT --> FUNC["Function / phenotype"]
  ASO["Antisense / siRNA"] -. blocks .-> RNA
  SM["Small molecule"] -. inhibits .-> PROT
  AB["Antibody"] -. neutralises .-> PROT
```

A central concept is the **dose–response** relationship: as we increase the
strength of an intervention, the phenotype changes, often as a sigmoid. The
midpoint (the EC50 or IC50) tells us the potency required, and the steepness
tells us how switch-like the response is — both matter when judging whether a
target is worth pursuing.

```plot
{"title": "Sigmoidal dose-response of a phenotype to intervention", "xLabel": "intervention strength (log scale)", "yLabel": "phenotypic effect", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "response", "color": "#2563eb"}]}
```

**Next:** the major classes of druggable targets.
