# Foundation models and self-supervised pretraining

Labeled bioactivity data is scarce and expensive, but **unlabeled** molecules
number in the hundreds of millions. **Self-supervised pretraining** exploits
this: train on a pretext task (masked-atom prediction, contrastive learning, or
masked-SMILES language modeling à la **ChemBERTa**), then **fine-tune** on a
small labeled set.

This mirrors NLP: a model like **MolBERT**, **Grover** or **Uni-Mol** learns
general chemistry, transferring to downstream property tasks with far fewer
labels. The payoff is steepest exactly where data is smallest.

```plot
{"title": "Pretraining lifts skill most in the low-data regime", "xLabel": "labeled examples (x100)", "yLabel": "skill", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "8*x/(1+x)/9", "label": "pretrained", "color": "#16a34a"}, {"expr": "8*x/(4+x)/9", "label": "from scratch", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  U[100M+ unlabeled molecules] --> PT[Self-supervised pretrain]
  PT --> FM[Foundation model]
  FM --> FT[Fine-tune on small labeled set]
  FT --> Task[Property / activity head]
```

The caveat: pretrained molecular models still respect the applicability domain
and can encode dataset biases. Pretraining shifts the data-efficiency curve; it
does not remove the need for honest validation.

**Next:** predicting the protein side of the equation.
