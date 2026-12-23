# Positional encoding

Attention is **permutation-invariant** — shuffle the tokens and the math is
unchanged, because it has no built-in notion of order. But "dog bites man" and
"man bites dog" are different! So we **add** position information to each token
embedding.

The original Transformer uses fixed **sinusoidal** encodings: each dimension is
a sine or cosine of the position at a different frequency.

$$ PE_{(pos,\,2i)} = \sin\!\left(\frac{pos}{10000^{2i/d}}\right),\quad PE_{(pos,\,2i+1)} = \cos\!\left(\frac{pos}{10000^{2i/d}}\right). $$

Low dimensions oscillate fast, high dimensions slowly — together they give every
position a unique, smoothly varying fingerprint that the model can use to reason
about relative distances. Slide the dimension to see how the frequency changes:

```plot
{"title": "Sinusoidal positional encoding (one dimension)", "xLabel": "position", "yLabel": "PE value", "xRange": [0, 50], "yRange": [-1.2, 1.2], "controls": [{"name": "i", "range": [0, 6], "value": 1, "step": 1, "label": "dimension i"}], "functions": [{"expr": "sin(x / pow(10000, 2*i/16))", "label": "sin(pos / 10000^(2i/d))", "color": "#2563eb"}]}
```

Modern LLMs often swap this for **learned** or **rotary (RoPE)** encodings, but
the goal is identical: give attention a sense of where each token sits.
