
# Transfer learning and foundation models

Labelled biological data is scarce, but unlabelled data (billions of protein
sequences, millions of cells) is abundant. **Self-supervised** pretraining learns
general representations from unlabelled data; **transfer learning** then
fine-tunes them on a small labelled task.

**Foundation models** scale this idea: **ESM** and protein language models learn
from sequence databases and predict structure, function and the effect of
mutations; **scGPT** and **Geneformer** pretrain on tens of millions of single
cells; **AlphaFold** leverages evolutionary couplings for structure. Downstream,
a tiny labelled set can reach high accuracy by standing on these representations.

```mermaid
flowchart LR
  BIG["Massive unlabelled data"] --> PRE["Self-supervised pretraining"]
  PRE --> FM["Foundation model (ESM / scGPT)"]
  FM --> FT["Fine-tune on small labelled task"]
  FT --> APP["Application: function, effect, cell type"]
```

The payoff is sample efficiency: a fine-tuned foundation model reaches good
accuracy with far fewer labels than training from scratch, with accuracy rising
steeply at first then saturating as labels accumulate:

```plot
{"title": "Accuracy vs labelled examples (fine-tuning)", "xLabel": "labelled examples (relative)", "yLabel": "accuracy", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "high accuracy from few labels", "color": "#16a34a"}]}
```

Still, distribution shift between pretraining and clinical data demands careful
validation.

**Next:** opening the black box with interpretability.
