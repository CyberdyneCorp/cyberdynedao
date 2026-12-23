
# Multispecies coalescent and gene-tree discordance

Concatenating all genes into one "supermatrix" assumes every gene shares one
history. They often do not. **Incomplete lineage sorting (ILS)** — ancestral
polymorphism that fails to sort before the next speciation — makes individual
**gene trees** disagree with the true **species tree**, especially after rapid
radiations with short internal branches.

The **multispecies coalescent (MSC)** models this by embedding coalescent
population genetics inside the species tree: the probability that lineages fail to
coalesce within a branch depends on its length in **coalescent units**
($t/2N_e$). The most probable gene tree can even differ from the species tree (the
**anomaly zone**) when internal branches are very short.

```mermaid
flowchart TB
  ST["Species tree (population branches)"] --> COAL["Coalescent within branches"]
  COAL --> G1["gene tree 1"]
  COAL --> G2["gene tree 2 (discordant)"]
  COAL --> G3["gene tree 3"]
  G1 --> SUM["Summary species-tree method"]
  G2 --> SUM
  G3 --> SUM
  SUM --> EST["Estimated species tree (ASTRAL)"]
```

**Summary methods** like **ASTRAL** estimate the species tree that agrees with the
most quartets across many gene trees — statistically consistent under the MSC.
Full-likelihood/Bayesian MSC methods (**BPP**, **\*BEAST**) co-estimate gene trees
and the species tree but scale to fewer taxa. ILS also confounds **introgression**;
distinguishing them (e.g. the ABBA-BABA / D-statistic) is an active field.

**Next:** scaling inference to whole genomes.
