
# AI-era resources: AlphaFold DB and embeddings

Machine learning has created entirely new database categories. **AlphaFold DB**
(DeepMind / EMBL-EBI) holds **predicted** 3D structures for over 200 million
UniProt proteins — orders of magnitude beyond the ~200k experimental PDB
entries — closing the sequence/structure gap. Predicted models are not
ground truth, so each carries per-residue confidence (**pLDDT**) and a
**Predicted Aligned Error (PAE)** matrix; treating low-confidence regions as
reliable coordinates is a classic misuse.

```mermaid
flowchart LR
  SEQ["UniProt sequence"] --> AF["AlphaFold prediction"]
  AF --> MODEL["3D model + pLDDT + PAE"]
  MODEL --> AFDB["AlphaFold DB (200M+ models)"]
  AFDB -. complements .- PDB["Experimental PDB"]
```

The second shift is **embedding-based search**. Protein language models
(ESM, ProtT5) map a sequence to a dense vector so that similar proteins lie
close in vector space; **vector databases** with approximate-nearest-neighbour
indexes (HNSW, IVF) then retrieve homologues that classical BLAST misses,
sub-linearly in the collection size.

```plot
{"title": "Search cost: exact scan vs ANN vector index", "xLabel": "database size (millions)", "yLabel": "comparisons (relative)", "xRange": [1, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "x", "label": "exact / BLAST O(n)", "color": "#dc2626"}, {"expr": "log(x)+1", "label": "ANN index ~O(log n)", "color": "#16a34a"}]}
```

Structure-aware tools (**Foldseek**) and predicted-interaction resources extend
this further. The lasting lesson: AI does not replace databases — it produces
vast new data that still needs FAIR identifiers, confidence metadata and
scalable, queryable storage.

**Next:** test your mastery of modern biological data management.
