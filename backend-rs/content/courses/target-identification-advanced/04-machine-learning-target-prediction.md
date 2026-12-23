
# Machine-learning target prediction

When evidence is sparse, **machine learning** ranks genes by their resemblance to
known successful targets. Features span sequence, expression, network topology,
genetic association, tissue specificity and tractability; models range from
gradient-boosted trees to graph methods. The setup is typically **positive-
unlabelled**: known drug targets are positives, but unlabelled genes are a mix of
true negatives and undiscovered targets.

**Graph representation learning** — node2vec embeddings, and especially **graph
neural networks (GNNs)** — learns a vector per gene from the topology of PPI,
regulatory and knowledge graphs, then predicts disease links. **Knowledge-graph
embedding** (e.g. over the Open Targets / Hetionet graph) frames target discovery
as **link prediction** between gene and disease nodes.

```mermaid
flowchart LR
  KG["Biological knowledge graph"] --> EMB["GNN / KG embedding"]
  FEAT["Omics + genetics + tractability features"] --> MODEL["Classifier / ranker"]
  EMB --> MODEL
  MODEL --> PRED["Ranked candidate targets"]
  PRED --> EVAL["Cross-validation / temporal holdout"]
```

Because positives are rare, accuracy is misleading; we evaluate with **precision–
recall** and **AUPRC**, and guard against leakage with **temporal validation**
(train on targets known before year Y, test on those discovered after). Precision
typically falls as we recall more candidates — the precision–recall trade-off
that governs how deep into the ranked list a programme can afford to go.

```plot
{"title": "Precision-recall trade-off in target ranking", "xLabel": "recall", "yLabel": "precision", "xRange": [0, 1], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1-x^2", "label": "PR curve", "color": "#2563eb"}]}
```

**Next:** structure-based druggability with deep learning.
