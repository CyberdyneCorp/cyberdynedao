
# Comparative and evolutionary genomics

**Comparative genomics** aligns genomes across species to find what is conserved
(and therefore functional) and what has changed. **Orthologs** (genes separated
by speciation) and **paralogs** (separated by duplication) are distinguished by
phylogeny; tools like **OrthoFinder** infer orthogroups. **Whole-genome
alignment** (e.g. **Cactus**, **LASTZ**) reveals **synteny** — conserved gene
order — and rearrangements such as inversions and translocations.

Selection is read from substitution patterns in coding DNA. The ratio of
non-synonymous to synonymous changes, **dN/dS** (omega), classifies pressure:
$\omega < 1$ purifying (constraint), $\omega = 1$ neutral, $\omega > 1$ positive
selection. **Phylogenetic models** (**PAML**, **HyPhy**) estimate omega per
branch or per site to localize adaptive evolution.

```mermaid
flowchart LR
  GENOMES["Multiple genomes"] --> WGA["Whole-genome alignment"]
  WGA --> SYNTENY["Synteny / rearrangements"]
  GENOMES --> ORTHO["Orthology inference"]
  ORTHO --> DNDS["dN/dS selection test"]
  DNDS --> SEL["Constraint vs adaptation"]
```

Conserved sites accumulate fewer substitutions over evolutionary time than
neutral sites — the basis of conservation scores like phyloP:

```plot
{"title": "Substitutions accumulate slower under constraint", "xLabel": "divergence time (relative)", "yLabel": "substitutions per site", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "0.5*(1-exp(-0.2*x))", "label": "constrained site", "color": "#2563eb"}]}
```

**Next:** measuring genome activity with functional genomics.
