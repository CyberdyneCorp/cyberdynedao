
# Contact and distance prediction

DCA gives noisy contacts; the next advance was to feed coevolution features into
**deep convolutional networks** that predict a full **contact map** — a residue×
residue matrix of contact probabilities. Treating the map like an image,
**RaptorX-Contact** and **DeepContact** used residual networks to dramatically
improve precision, evaluated as **top-L/n precision** on long-range pairs.

The field then moved from binary contacts to predicting full **distance
distributions** (distograms): for each residue pair, a probability over binned
distances. Richer distance restraints fold proteins far more reliably, a step
that **AlphaFold 1** pioneered and that links directly to the next course.

```mermaid
flowchart LR
  COEV["Coevolution + profile features"] --> CNN["Deep residual network"]
  CNN --> MAP["Contact / distance map"]
  MAP --> RESTR["Distance restraints"]
  RESTR --> FOLD["3D structure"]
```

A contact map is sparse: most residue pairs are far apart. The number of true
contacts grows roughly linearly with chain length, while possible pairs grow
quadratically — so precision on the **top predicted** pairs matters more than
recall. Predicted-contact yield versus model confidence is a saturating curve:

```plot
{"title": "Usable contacts vs predictor confidence", "xLabel": "confidence threshold (arb.)", "yLabel": "fraction true positives", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "true-positive fraction", "color": "#2563eb"}]}
```

**Next:** test the quantitative methods.
