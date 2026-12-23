
# Genome assembly: de Bruijn and overlap graphs

**De novo assembly** reconstructs a genome from reads with no reference. Two
graph paradigms dominate. **Overlap-Layout-Consensus (OLC)**, used by long-read
assemblers (e.g. **Canu**, **hifiasm**), builds an **overlap graph** where nodes
are reads and edges are detected overlaps, then finds a path through them. OLC
suits long, noisier reads but is computationally heavy on many short reads.

**De Bruijn graphs (DBG)**, used by short-read assemblers (**SPAdes**,
**Velvet**), break reads into overlapping **k-mers**: nodes are length-$(k-1)$
words and edges are k-mers. A genome traversal becomes an **Eulerian path**.
Choosing $k$ trades off: small $k$ collapses repeats into tangles; large $k$
fragments coverage. Output **contigs** are ordered and oriented into
**scaffolds** using paired-end or long-read links.

```mermaid
flowchart LR
  READS["Reads"] --> KMERS["k-mers"]
  KMERS --> DBG["De Bruijn graph"]
  DBG --> CONTIG["Contigs (Eulerian path)"]
  CONTIG --> SCAF["Scaffolds (paired links)"]
```

Assembly contiguity is summarized by **N50**: the contig length such that 50% of
the assembly sits in contigs that long or longer. Distinct k values give
different N50, peaking at an intermediate value:

```plot
{"title": "Assembly N50 vs k-mer size (schematic)", "xLabel": "k-mer size (relative)", "yLabel": "relative N50", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-((x-5)^2)/5)", "label": "N50", "color": "#2563eb"}]}
```

**Next:** finding the genes and features in an assembled genome.
