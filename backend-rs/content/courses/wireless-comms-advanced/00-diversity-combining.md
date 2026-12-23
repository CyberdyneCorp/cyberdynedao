# Diversity & combining

Small-scale fading causes deep, random dips — but a dip is **localised**. If we
send the same information over *independent* channels, it's unlikely they all fade
at once. That is **diversity**, and it's the single most effective weapon against
fading.

Three axes of diversity:

- **Time diversity** — repeat / interleave + coding across time, so a burst fade
  hits only part of a codeword.
- **Frequency diversity** — spread the signal across frequencies wider than the
  coherence bandwidth (spread spectrum, OFDM with coding).
- **Space diversity** — multiple antennas separated by more than $\lambda/2$, so
  each sees a different fade. The cheapest and most common.

The receiver then **combines** the copies:

- **Selection combining** — just pick the strongest branch.
- **Maximal-ratio combining (MRC)** — weight each branch by its SNR and sum;
  optimal, and the combined SNR is the *sum* of branch SNRs.

The payoff is a steep BER improvement: each extra independent branch raises the
**diversity order** and bends the BER-vs-SNR curve sharply downward.

```plot
{"title": "Diversity bends BER down: more branches, steeper fall", "xLabel": "SNR (linear)", "yLabel": "bit error rate (relative)", "xRange": [0.3, 10], "yRange": [0, 0.55], "functions": [{"expr": "0.5/x", "label": "no diversity (1 antenna)", "color": "#dc2626"}, {"expr": "0.5/x^2", "label": "2-branch diversity", "color": "#16a34a"}, {"expr": "0.5/x^3", "label": "3-branch diversity", "color": "#2563eb"}]}
```

Diversity is also the conceptual bridge to MIMO: once you have several antennas,
you can do far more than just fight fading.

**Next:** turning multiple antennas into multiple parallel pipes.
