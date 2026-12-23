# The need for error control

A real channel flips bits. With no protection, a single flip silently corrupts
your data. **Error control** adds structured redundancy so the receiver can either
*notice* or *fix* the damage. Two regimes:

- **Error detection** — enough redundancy to *spot* that something is wrong (e.g. a
  parity bit, a checksum, a CRC). Cheap. Response: ask for a retransmission (ARQ).
- **Error correction** — enough redundancy to *reconstruct* the original without
  asking again (forward error correction, FEC). More overhead, but essential when
  there is no back-channel (deep space, storage, broadcast).

```mermaid
flowchart LR
  SRC["message k bits"] --> ENC["encoder: add redundancy"]
  ENC --> TX["codeword n bits"]
  TX --> CH["noisy channel"]
  CH --> RX["received word"]
  RX --> DEC["decoder: detect / correct"]
  DEC --> OUT["recovered message"]
```

A **single parity bit** detects any one bit-flip (the parity no longer matches) but
cannot say *which* bit or fix it, and misses an even number of flips. To **correct**,
you need a code where each valid message maps to a codeword that stays
recognisable even after a few flips. The **code rate** $R = k/n$ measures the price:
$k$ message bits carried in $n$ transmitted bits.

**Next:** the geometry that makes correction possible — Hamming distance.
