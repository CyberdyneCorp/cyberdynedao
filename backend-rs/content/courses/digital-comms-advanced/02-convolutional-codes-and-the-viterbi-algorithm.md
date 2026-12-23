# Convolutional codes and the Viterbi algorithm

Block codes chop data into independent blocks. **Convolutional codes** instead
slide a small **shift register** over the bit stream, so each output bit depends
on the current and a few past input bits -- coding *with memory*.

## The encoder and the trellis

A rate-1/2, constraint-length-3 encoder outputs 2 bits per input bit, computed
from the 2-bit register state. Because there are finitely many states, the
encoder is a **finite state machine**:

```mermaid
stateDiagram-v2
  [*] --> S00
  S00 --> S00: in 0 / out 00
  S00 --> S10: in 1 / out 11
  S10 --> S01: in 0 / out 10
  S10 --> S11: in 1 / out 01
  S01 --> S00: in 0 / out 11
  S01 --> S10: in 1 / out 00
  S11 --> S01: in 0 / out 01
  S11 --> S11: in 1 / out 10
```

Unrolling that machine over time gives the **trellis**: a grid of states across
time, with every valid bit sequence a path through it.

## The Viterbi algorithm: the best path through the trellis

Decoding asks: which transmitted path is *closest* to what I received? Brute
force is exponential, but the **Viterbi algorithm** finds the maximum-likelihood
path in *linear* time by keeping, at each state, only the single best surviving
path (dynamic programming). Its cost grows with the number of states, which is
exponential in constraint length -- the practical reason constraint lengths stay
around 7-9:

```plot
{"title": "Viterbi cost grows as 2^(K-1) states", "xLabel": "constraint length K", "yLabel": "trellis states 2^(K-1)", "xRange": [2, 10], "yRange": [0, 300], "grid": true, "functions": [{"expr": "pow(2, x-1)", "label": "states = 2^(K-1)"}]}
```

## Soft vs hard decision

- **Hard-decision**: the demodulator first slices each sample to a 0 or 1, then
  Viterbi uses **Hamming distance**.
- **Soft-decision**: Viterbi uses the *analog* received values (a confidence)
  with **Euclidean distance**. Soft decoding buys roughly **2 dB** of coding gain
  -- almost free, just keep more bits.

```matlab
K = 7; rate = 1/2;
states = 2^(K-1);             % 64-state trellis (the classic K=7 code)
```

```python
K = 7
states = 2**(K-1)            # 64-state trellis
```

> **Practical insight:** the K=7, rate-1/2 convolutional code with soft Viterbi
> was the workhorse of GSM, Wi-Fi (802.11a/g), and deep-space links for decades --
> often concatenated with a Reed-Solomon outer code (CD, DVB, Voyager).

**Next:** codes that reach the Shannon limit -- turbo, LDPC, polar.
