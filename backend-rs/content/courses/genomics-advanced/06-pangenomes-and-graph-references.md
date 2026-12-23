
# Pangenomes and graph references

A single **linear reference** (like GRCh38) carries one allele at each locus and
suffers **reference bias**: reads matching non-reference alleles map worse,
distorting variant calls. A **pangenome** represents many genomes together. The
**core genome** is shared by all individuals; the **accessory/dispensable
genome** is present in only some — a distinction first formalized in bacteria.

**Graph genomes** encode variation as a **sequence graph**: nodes are sequence
segments, and alternative alleles appear as parallel paths (bubbles). Tools like
**vg** and the **Human Pangenome Reference Consortium** (HPRC) build and align to
these graphs, reducing reference bias and capturing **structural variants** and
diverse haplotypes that a linear reference cannot.

```mermaid
flowchart LR
  GENOMES["Many genomes"] --> GRAPH["Sequence graph (nodes + paths)"]
  GRAPH --> CORE["Core genome (shared)"]
  GRAPH --> ACC["Accessory genome (variable)"]
  GRAPH --> ALIGN["Graph alignment (vg)"]
  ALIGN --> NOBIAS["Reduced reference bias"]
```

As more genomes are added, the **pangenome** (union of genes) keeps growing while
the **core genome** (shared by all) shrinks toward a plateau:

```plot
{"title": "Pangenome grows as genomes are added (open pangenome)", "xLabel": "number of genomes", "yLabel": "gene families (relative)", "xRange": [1, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1-exp(-0.4*x)", "label": "pangenome size", "color": "#2563eb"}, {"expr": "exp(-0.4*x)", "label": "core fraction", "color": "#16a34a"}]}
```

**Next:** turning genomes into clinical decisions.
