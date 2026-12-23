# Self-attention: queries, keys, values

Each token emits three vectors, all learned linear projections of its
embedding:

- **Query** $q$ — what this token is looking for.
- **Key** $k$ — what this token offers.
- **Value** $v$ — the information it passes on if attended to.

A token's query is compared against **every** token's key by dot product
(higher = more relevant). Those scores are scaled and softmax-ed into weights
that sum to 1, then used to take a weighted average of the **values**. In
matrix form, for the whole sequence at once:

$$ \text{Attention}(Q, K, V) = \text{softmax}\!\left(\frac{Q K^{\top}}{\sqrt{d_k}}\right) V. $$

Why divide by $\sqrt{d_k}$? With large key dimension $d_k$, the dot products
grow large, pushing softmax into saturated regions where gradients vanish.
Scaling keeps them well-behaved.

So each output is a **content-based blend** of the whole sequence's values,
weighted by relevance — computed for every position in parallel with two matrix
multiplies and a softmax. You'll code exactly this in two lessons.
