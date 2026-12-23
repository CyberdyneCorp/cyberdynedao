# Viterbi decoding

The **Viterbi algorithm** finds the single most likely path through the trellis —
i.e. the maximum-likelihood codeword — without enumerating the exponentially many
paths. It is dynamic programming on the trellis.

At each time step, for **every** state, it keeps only the **best surviving path**
reaching that state (the one with smallest accumulated *branch metric* — Hamming
distance for hard decisions, Euclidean for soft). Paths that arrive at the same
state with worse cost are discarded immediately, so the work per step is constant
in the message length.

```mermaid
flowchart LR
  R["received symbols"] --> BM["branch metrics<br/>(distance to each edge)"]
  BM --> ACS["add–compare–select<br/>(keep best survivor per state)"]
  ACS --> TB["traceback<br/>(follow survivors back)"]
  TB --> OUT["most-likely message"]
```

**Soft-decision** Viterbi — feeding the decoder the analog confidence of each bit
rather than a hard 0/1 — buys roughly **2 dB** of coding gain over hard decision,
a recurring theme: never throw away the channel's confidence too early. Viterbi
decoders shipped in modems, GSM, Wi-Fi and deep-space links for decades and remain
the reference for short-memory convolutional codes.

**Next:** combining codes to approach capacity — turbo codes.
