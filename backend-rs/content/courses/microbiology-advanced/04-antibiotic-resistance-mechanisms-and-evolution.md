
# Antibiotic resistance: mechanisms and evolution

Resistance is biochemistry plus evolution. The biochemical strategies are few
but powerful:

```mermaid
flowchart TB
  RES["Resistance mechanisms"] --> ENZ["Enzymatic destruction (beta-lactamases)"]
  RES --> EFF["Efflux pumps export the drug"]
  RES --> TGT["Target modification (PBP2a, ribosomal methylation)"]
  RES --> PERM["Reduced permeability (porin loss)"]
```

**Enzymatic inactivation** (beta-lactamases, including ESBLs and carbapenemases
like NDM-1), **efflux pumps**, **target alteration** (MRSA's altered PBP2a;
methylation of rRNA), and **decreased uptake** each blunt a drug. Genes spread
on **plasmids, transposons and integrons** by horizontal transfer.

Evolution does the rest. Under drug pressure, resistant clones are selected;
the **selection window** between the MIC of susceptible and resistant cells is
where resistance enriches fastest. Resistance often carries a **fitness cost**,
so the resistant fraction grows logistically toward fixation once selection
begins, but compensatory mutations can erase the cost:

```plot
{"title": "Resistant fraction under selection over time", "xLabel": "generations under drug (relative)", "yLabel": "fraction resistant", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-4)))", "label": "logistic enrichment", "color": "#2563eb"}]}
```

Stewardship — combination therapy, cycling, dose optimisation and rapid
diagnostics — slows resistance. **WGS-based surveillance** now tracks resistance
genes globally in near real time.

**Next:** the microbiome and metagenomics.
