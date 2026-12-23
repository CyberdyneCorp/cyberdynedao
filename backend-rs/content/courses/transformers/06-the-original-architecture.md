# The original architecture (2017)

The first Transformer was an **encoder–decoder** for translation:

- The **encoder** (a stack of blocks) reads the source sentence and produces a
  context-rich representation of every token. Its attention is
  **bidirectional** — each token sees the whole input.
- The **decoder** generates the translation one token at a time. It uses
  **masked** self-attention (a token may only attend to earlier positions, so
  it can't peek at the future it's trying to predict) plus **cross-attention**
  into the encoder's output.

Three attention flavours, then:

- **Encoder self-attention** — input attends to input (bidirectional).
- **Masked decoder self-attention** — output attends to earlier output only.
- **Cross-attention** — decoder queries attend to encoder keys/values.

From this base, two families split off: **encoder-only** models (BERT) great at
understanding/classification, and **decoder-only** models (GPT) great at
generation. The latter took over large language modelling — next.
