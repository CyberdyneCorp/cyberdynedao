
# What a phylogenetic tree means

A **phylogenetic tree** is a hypothesis about the evolutionary relationships among
**taxa** — species, genes or populations. The tips (**leaves**) are the taxa we
observe today; **internal nodes** represent inferred common ancestors; **branches**
(edges) represent lineages through time. The point where a lineage splits is a
**bifurcation** (speciation or gene duplication).

Trees are read by **shared ancestry**, not by tip order. Two taxa are close
relatives if their most recent common ancestor (**MRCA**) is recent — i.e. few
nodes back — regardless of how near they are drawn on the page. Rotating the two
children of any node gives an *identical* tree.

```mermaid
flowchart TB
  ROOT["Root (oldest ancestor)"] --> A["ancestor of B,C"]
  ROOT --> D["taxon D"]
  A --> B["taxon B"]
  A --> C["taxon C"]
```

A **clade** (monophyletic group) is an ancestor plus *all* its descendants — the
only kind of group that reflects real evolutionary history. Groups that omit some
descendants are **paraphyletic** (e.g. "reptiles" excluding birds); groups built
from unrelated lineages are **polyphyletic**. Branch lengths may be arbitrary
(a **cladogram**) or scaled to amount of change or to time (a **phylogram** or
**chronogram**).

**Next:** rooting trees and the polarity of evolutionary change.
