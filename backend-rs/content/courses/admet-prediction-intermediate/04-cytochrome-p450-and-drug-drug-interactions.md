# Cytochrome P450 and drug-drug interactions

The **cytochrome P450 (CYP)** superfamily performs most Phase I oxidative
metabolism. A handful of isoforms handle the majority of drugs — **CYP3A4**
(~50%), **CYP2D6**, **CYP2C9**, **CYP2C19** and **CYP1A2**.

Trouble arises when drugs **inhibit** or **induce** these enzymes:

- An **inhibitor** (e.g. ketoconazole on CYP3A4) slows metabolism of co-dosed
  substrates, raising their levels — possibly to toxic concentrations.
- An **inducer** (e.g. rifampicin) increases enzyme expression, lowering
  substrate levels and risking loss of efficacy.

These are **drug-drug interactions (DDIs)**, a major safety concern.

```mermaid
flowchart TB
  S[Substrate drug] --> C[CYP3A4]
  I[Inhibitor] -.blocks.-> C
  N[Inducer] -.upregulates.-> C
  C --> M[Metabolites]
```

Inhibition is quantified by $K_i$ (or IC50); the predicted interaction scales
with $\frac{[I]}{K_i}$. **Pharmacogenomics** adds a layer: CYP2D6 has poor-,
intermediate-, extensive- and ultrarapid-metabolizer genotypes, so the same dose
behaves very differently between patients. ML classifiers (e.g. trained on
PubChem CYP-inhibition bioassays) predict isoform inhibition directly from
structure to flag DDI risk early.

**Next:** how much drug is actually free to act.
