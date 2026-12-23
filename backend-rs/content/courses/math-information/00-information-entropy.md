# Information & entropy

How much **information** is in a message? Shannon's answer: information is
*surprise*. A certain event tells you nothing; a rare one tells you a lot. The
information content of an outcome with probability $p$ is

$$I = -\log_2 p \quad \text{(bits)}.$$

Probability 1 → 0 bits; probability $\tfrac12$ → 1 bit; rarer events carry more:

```plot
{"title": "Surprise of an event: −log₂(p)", "xLabel": "p (probability)", "yLabel": "bits of information", "xRange": [0.01, 1], "yRange": [0, 7], "functions": [{"expr": "-log2(x)", "label": "−log₂ p", "color": "#16a34a"}]}
```

## Entropy: average information

**Entropy** is the *expected* surprise of a source — the average bits per symbol:

$$H(X) = -\sum_x p(x)\,\log_2 p(x).$$

It's maximised when every outcome is equally likely (most uncertain) and zero
when one outcome is certain. For a coin with bias $p$, the **binary entropy** is

```plot
{"title": "Binary entropy H(p): uncertainty of a coin", "xLabel": "p (probability of heads)", "yLabel": "H(p) (bits)", "xRange": [0, 1], "yRange": [0, 1.1], "functions": [{"expr": "-(x*log2(x) + (1-x)*log2(1-x))", "label": "H(p)", "color": "#2563eb"}], "points": [{"x": 0.5, "y": 1, "label": "max = 1 bit at p = 0.5", "color": "#dc2626", "size": 7}]}
```

A fair coin carries a full bit; a predictable (biased) coin carries less. Entropy
is the floor on lossless compression and the currency of decision trees
(information gain), cryptography and thermodynamics.

**Next:** turning entropy into actual codes.
