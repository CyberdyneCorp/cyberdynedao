
# Medical genetics and pharmacogenomics

**Medical genetics** spans the disease architecture from single-gene to complex.
**Monogenic (Mendelian)** disorders — cystic fibrosis (*CFTR*), Huntington
disease (*HTT* CAG repeat), sickle-cell anaemia (*HBB*) — follow clear
inheritance and are diagnosed by sequencing. **Complex** diseases (type 2
diabetes, coronary disease) are polygenic plus environmental.

```mermaid
flowchart TB
  DIS["Genetic disease"] --> MONO["Monogenic: high penetrance, rare"]
  DIS --> COMPLEX["Complex: many small effects, common"]
  MONO --> DIAG["Diagnostic sequencing (panels, WES, WGS)"]
  COMPLEX --> PRS["Polygenic risk + lifestyle"]
```

Variants are interpreted against the **ACMG** criteria into classes from benign
to pathogenic, using population frequency (gnomAD), computational predictors and
segregation. **Genetic counselling** translates risk for families.

**Pharmacogenomics** matches drug to genotype: *CYP2D6* and *CYP2C19* metaboliser
status guides dosing; *TPMT* variants flag thiopurine toxicity; *HLA-B\*57:01*
predicts abacavir hypersensitivity. As more risk alleles are catalogued, the
fraction of patients with at least one actionable pharmacogenomic variant rises
and saturates near one:

```plot
{"title": "Patients with an actionable variant vs genes screened", "xLabel": "pharmacogenes screened (relative)", "yLabel": "fraction actionable", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1-exp(-0.4*x)", "label": "cumulative coverage", "color": "#16a34a"}]}
```

**Next:** rewriting the genome itself.
