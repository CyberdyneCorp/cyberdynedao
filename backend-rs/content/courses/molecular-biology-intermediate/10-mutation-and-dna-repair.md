
# Mutation and DNA repair

A **mutation** is a heritable change in DNA sequence. **Point mutations** swap
one base (**transitions** within purines/pyrimidines, **transversions** across);
**insertions/deletions (indels)** can cause **frameshifts**. By effect on coding,
substitutions are **silent**, **missense** or **nonsense**.

Mutations come from replication errors, **deamination**, **oxidation** (8-oxoG),
UV-induced **pyrimidine dimers**, and chemical mutagens. Cells defend with
dedicated repair pathways:

```mermaid
flowchart TB
  DAMAGE["DNA damage"] --> MMR["Mismatch repair (replication errors)"]
  DAMAGE --> BER["Base excision repair (small lesions)"]
  DAMAGE --> NER["Nucleotide excision repair (bulky/UV)"]
  DAMAGE --> DSB["Double-strand breaks"]
  DSB --> NHEJ["NHEJ (error-prone)"]
  DSB --> HR["Homologous recombination (accurate)"]
```

Repair efficiency matters: defects cause disease (xeroderma pigmentosum from NER
loss; Lynch syndrome from MMR loss; BRCA-related cancers from HR loss). With
functioning repair, the fraction of lesions remaining falls exponentially over
time as repair enzymes act, $f(t) = e^{-k t}$:

```plot
{"title": "Lesion removal by DNA repair over time", "xLabel": "time (relative)", "yLabel": "fraction of lesions remaining", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "first-order repair", "color": "#2563eb"}]}
```

**Next:** test the quantitative core.
