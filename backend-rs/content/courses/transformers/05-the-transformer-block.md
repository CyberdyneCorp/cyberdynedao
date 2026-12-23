# The Transformer block

A Transformer layer wraps multi-head attention in two more ideas that make deep
stacks trainable:

1. **Residual connections** — add the input back to each sublayer's output
   ($x + \text{Sublayer}(x)$). Gradients get a direct path, so you can stack
   dozens of layers without them vanishing.
2. **Layer normalisation** — normalise each token's vector (per sample, not per
   batch) to stabilise training.

A full block is two sublayers, each residual-and-normed:

$$ a = \text{LayerNorm}\big(x + \text{MultiHead}(x)\big), $$
$$ y = \text{LayerNorm}\big(a + \text{FFN}(a)\big). $$

The **feed-forward network (FFN)** is a small per-token MLP (expand to ~4× width
with a non-linearity, then project back). Intuition: attention **mixes
information across tokens**; the FFN **processes each token's gathered
information**. Alternating them, layer after layer, is the whole recipe.

Stack $N$ identical blocks and you have a Transformer encoder (or, with masking,
a decoder).
