# Multi-head attention

One attention pattern is limiting — a token may need to track several
relationships at once (syntax, coreference, topic). **Multi-head attention**
runs $h$ attention operations in parallel, each with its **own** learned
$Q,K,V$ projections into a smaller subspace:

$$ \text{head}_i = \text{Attention}(QW_i^Q,\, KW_i^K,\, VW_i^V), $$
$$ \text{MHA} = \text{Concat}(\text{head}_1,\dots,\text{head}_h)\,W^O. $$

Each head can specialise — one might attend to the previous word, another to
the verb a phrase depends on, another to matching brackets. Their outputs are
concatenated and mixed by a final projection $W^O$. Because each head works in
a $d/h$-dimensional subspace, multi-head costs about the same as one full-width
head but is far more expressive.

This is the core building block. Wrap it with a feed-forward network, residual
connections, and normalisation and you have a Transformer layer — next.
