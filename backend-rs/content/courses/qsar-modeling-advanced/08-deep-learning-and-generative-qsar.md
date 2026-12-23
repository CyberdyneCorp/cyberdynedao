
# Deep learning and generative QSAR

Modern QSAR increasingly *learns the representation*. **Graph neural networks
(GNNs)** — message-passing networks, Chemprop's D-MPNN, attentive FP — treat the
molecule as a graph of atoms and bonds and learn task-specific descriptors end to
end, often outperforming fixed fingerprints when data are abundant. **Transformer**
models pretrained on SMILES/SELFIES (ChemBERTa, MolFormer) bring self-supervised
representation learning to chemistry.

Two ideas stretch data efficiency. **Transfer learning / pretraining** initializes
on millions of unlabeled molecules then fine-tunes on a small activity set.
**Multitask learning** trains one network on many endpoints at once, borrowing
statistical strength across assays. Accuracy improves with data but with
diminishing returns, so pretraining shifts the whole curve upward:

```plot
{"title": "Pretraining lifts the data-efficiency curve", "xLabel": "labeled training data (x100)", "yLabel": "accuracy", "xRange": [0, 10], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "1 - 0.9*exp(-0.7*x)", "label": "pretrained + fine-tuned", "color": "#16a34a"}, {"expr": "1 - exp(-0.4*x)", "label": "from scratch", "color": "#2563eb"}]}
```

**Generative** models invert QSAR: variational autoencoders, recurrent SMILES
generators and reinforcement-learning agents *design* new molecules optimized for
a predicted activity, closing an autonomous design-make-test-analyze loop.

```mermaid
flowchart LR
  PRE["Pretrain on unlabeled molecules"] --> FT["Fine-tune on activity"]
  FT --> PRED["GNN/transformer prediction"]
  PRED --> GEN["Generative design (VAE/RL)"]
  GEN --> DMTA["Design-Make-Test-Analyze loop"]
```

**Next:** interpreting models and meeting regulatory standards.
