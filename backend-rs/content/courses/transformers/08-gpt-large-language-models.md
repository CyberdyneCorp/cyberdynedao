# GPT & large language models

GPT-style models are **decoder-only** Transformers trained on one
breathtakingly simple objective: **predict the next token**. Feed in a stretch
of text with masked self-attention (each position sees only what came before)
and ask, at every position, "what comes next?" — billions of times over the
internet.

Pipeline:

1. **Tokenisation** — text is split into subword **tokens** (e.g. byte-pair
   encoding); each maps to an embedding.
2. **Forward pass** — stacked decoder blocks produce, at the last position, a
   distribution over the vocabulary.
3. **Sampling** — pick the next token (greedy, or with **temperature**/top-p
   randomness), append it, and repeat **autoregressively** to generate text.

That's it — no task-specific labels, just next-token prediction at scale. The
striking result is **emergence**: a model trained only to continue text turns
out to translate, summarise, write code, and reason, because doing those well
helps predict the next token. Scale (parameters × data × compute) reliably
improves capability, which is why these models — and the infrastructure to
serve them — became the centre of modern AI.
