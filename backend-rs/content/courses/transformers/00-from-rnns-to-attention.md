# From RNNs to attention

RNNs read a sequence one step at a time, squeezing the whole past into a single
hidden vector. Two problems: that bottleneck loses detail over long ranges, and
the step-by-step recurrence **can't be parallelised** — fatal when you want to
train on trillions of tokens.

**Attention** throws out recurrence. Process the whole sequence at once and let
every position look **directly** at every other position, pulling in whatever
is relevant — no matter how far away. "The animal didn't cross the street
because **it** was tired": to resolve *it*, the model attends straight to
*animal*, however many words back.

This gives three wins at once:

1. **Long-range** dependencies in a single hop.
2. **Full parallelism** — every position computed simultaneously (GPU-friendly).
3. **Interpretability** — the attention weights show what attended to what.

The 2017 paper that did this was literally titled *"Attention Is All You
Need"* — it dropped recurrence entirely. The rest of this course builds that
mechanism up from scratch.
