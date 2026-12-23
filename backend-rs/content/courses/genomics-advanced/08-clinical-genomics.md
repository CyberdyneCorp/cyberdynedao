
# Clinical genomics

**Clinical genomics** applies sequencing to diagnosis and treatment. **Whole-
exome (WES)** and **whole-genome sequencing (WGS)** diagnose rare Mendelian
disease by finding the causal variant among millions. Candidate variants are
**annotated** (**VEP**, **ANNOVAR**) for predicted effect, population frequency
(**gnomAD**) and disease databases (**ClinVar**), then classified by **ACMG/AMP**
criteria into **pathogenic, likely pathogenic, VUS, likely benign, benign**.

In oncology, **somatic** variant calling compares tumor to matched normal to find
driver mutations and inform **targeted therapy**; **tumor mutational burden** and
signatures guide immunotherapy. **Pharmacogenomics** uses germline variants
(e.g. *CYP2D6*) to dose drugs. **Liquid biopsy** detects circulating tumor DNA
for non-invasive monitoring. Throughout, **clinical-grade** pipelines demand
validated accuracy, reproducibility and reporting standards.

```mermaid
flowchart LR
  SAMPLE["Patient sample"] --> SEQ["WES / WGS"]
  SEQ --> VAR["Variant calling"]
  VAR --> ANNOT["Annotation: gnomAD, ClinVar, VEP"]
  ANNOT --> ACMG["ACMG classification"]
  ACMG --> REPORT["Clinical report"]
```

The **prior probability** a rare variant is causal climbs sharply as its
population frequency drops — rarity is strong evidence under ACMG:

```plot
{"title": "Variant rarity raises pathogenicity prior (schematic)", "xLabel": "-log10 population frequency", "yLabel": "relative pathogenicity prior", "xRange": [0, 8], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-4)))", "label": "prior", "color": "#dc2626"}]}
```

**Next:** deep learning that predicts function from sequence.
