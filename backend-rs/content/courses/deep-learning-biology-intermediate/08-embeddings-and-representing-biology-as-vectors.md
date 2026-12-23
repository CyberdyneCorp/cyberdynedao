
# Embeddings and representing biology as vectors

Networks operate on numbers, so we must encode biology. **One-hot** encoding
maps each of the 4 nucleotides or 20 amino acids to a sparse vector — simple but
high-dimensional and ignorant of similarity. An **embedding** layer instead maps
each token to a learned dense vector, so chemically similar amino acids end up
near each other in vector space.

```mermaid
flowchart LR
  TOK["Token: amino acid"] --> LOOKUP["Embedding lookup table"]
  LOOKUP --> VEC["Dense vector (e.g. 128-d)"]
  VEC --> NET["Downstream network"]
```

Embeddings are central to representation learning: a protein language model
produces a per-residue embedding that encodes structure and function, usable for
contact prediction, mutation-effect scoring or as features for a small
classifier — **transfer learning**. Single-cell methods embed cells so that
cell types cluster.

Distances in embedding space carry meaning; similarity between two vectors
typically rises smoothly as they align (e.g. cosine similarity), behaving like a
saturating curve as overlap grows:

```plot
{"title": "Embedding similarity vs overlap", "xLabel": "shared features", "yLabel": "similarity", "xRange": [0,10], "yRange": [0,1], "grid": true, "functions": [{"expr": "x/(x+2)", "label": "similarity", "color": "#16a34a"}]}
```

**Next:** graph neural networks and biological language models.
