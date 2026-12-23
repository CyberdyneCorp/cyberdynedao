
# Distance-based tree building: UPGMA and Neighbor-Joining

Given a distance matrix, **distance methods** cluster taxa into a tree in
polynomial time — fast enough for thousands of taxa. **UPGMA** (unweighted pair
group method with arithmetic mean) repeatedly joins the closest pair and places
their ancestor at half their distance. It produces a **rooted, ultrametric** tree
but *assumes a strict molecular clock*: equal rates in all lineages. When rates
vary, UPGMA misplaces long branches.

**Neighbor-Joining (NJ)** drops the clock assumption. It does not just join the
nearest pair; it minimizes total branch length using a corrected criterion
$$Q(i,j) = (n-2)\,d_{ij} - \sum_k d_{ik} - \sum_k d_{jk}$$
choosing the pair with the smallest $Q$. NJ is **consistent**: given additive
distances it recovers the true tree, and it handles unequal rates well.

```mermaid
flowchart LR
  MAT["Distance matrix"] --> Q["Compute Q(i,j)"]
  Q --> JOIN["Join min-Q pair into new node"]
  JOIN --> UPD["Recompute distances to new node"]
  UPD -->|more than 3 taxa| Q
  UPD -->|done| TREE["Unrooted NJ tree"]
```

NJ is a workhorse for quick trees and for building the guide tree that seeds
alignment. Its weakness: it commits to a single tree from summary distances,
discarding site-by-site information that **character-based** methods (parsimony,
likelihood) exploit — the subject of the next course.

**Next:** test your understanding of the basics.
