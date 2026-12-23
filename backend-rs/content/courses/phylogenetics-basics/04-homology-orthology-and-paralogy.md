
# Homology, orthology and paralogy

Phylogenetics compares **homologous** features — characters derived from a common
ancestor. For sequences, homology means the residues descend from the *same*
ancestral position. Similarity is *evidence* for homology but is not identical to
it: convergence can produce similarity without common ancestry (**homoplasy**).

Homologous genes come in two flavours that matter enormously. **Orthologs** arise
by **speciation** and tend to keep the ancestral function; **paralogs** arise by
**gene duplication** within a genome and often diverge in function. Building a
species tree from accidentally-sampled paralogs gives the *gene* history, not the
*species* history — a classic error.

```mermaid
flowchart TB
  ANC["Ancestral gene"] --> DUP["Duplication"]
  DUP --> P1["copy alpha"]
  DUP --> P2["copy beta"]
  P1 --> S1["alpha in species A (ortholog)"]
  P1 --> S2["alpha in species B (ortholog)"]
  P2 --> S3["beta in species A (paralog of alpha)"]
```

We also distinguish **positional homology** (the aligned column) from **gene
orthology**. Tools such as OrthoFinder, OMA and reciprocal-best-BLAST-hit
heuristics try to identify orthologs; getting this right is the first quality
control step of any molecular phylogeny.

**Next:** turning raw sequences into an alignment of homologous columns.
