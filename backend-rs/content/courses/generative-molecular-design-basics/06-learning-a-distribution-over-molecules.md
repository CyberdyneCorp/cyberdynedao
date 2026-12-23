
# Learning a distribution over molecules

The core idea of a generative model is to learn the **probability
distribution** $p(x)$ of molecules in a dataset, so that new samples
$x \sim p(x)$ look like real chemistry. Training typically **maximizes the
likelihood** of the observed molecules, equivalently minimizing the negative
log-likelihood

$$\mathcal{L} = -\frac{1}{N}\sum_{i=1}^{N} \log p(x_i).$$

For a SMILES model, $p(x)$ factorizes over tokens autoregressively:
$p(x) = \prod_t p(x_t \mid x_{<t})$, so the model predicts each next character
given the prefix — exactly like a language model trained on chemistry.

```mermaid
flowchart LR
  TRAIN["Training molecules"] --> FIT["Fit p(x): maximize likelihood"]
  FIT --> LATENT["Learned distribution"]
  LATENT --> SAMPLE["Sample new molecules"]
  SAMPLE --> EVAL["Validity / novelty checks"]
```

As training proceeds the loss (negative log-likelihood) falls and then
flattens; the gap to its floor reflects what the model still cannot capture.

```plot
{"title": "Negative log-likelihood during training", "xLabel": "training epochs", "yLabel": "NLL loss", "xRange": [0, 10], "yRange": [0, 5], "grid": true, "functions": [{"expr": "0.5 + 4*exp(-0.5*x)", "label": "NLL", "color": "#2563eb"}]}
```

Once trained, **conditional** generation $p(x \mid c)$ lets us bias samples on a
property $c$ (e.g. high solubility) — the bridge from "make any molecule" to
"make a useful molecule."

**Next:** the family tree of generative models you'll meet.
