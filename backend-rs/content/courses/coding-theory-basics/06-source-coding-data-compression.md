# Source coding & data compression

Before fighting noise, remove **waste**. Source coding (compression) represents a
source in as few bits as possible — ideally close to its entropy $H$, the
information-theoretic floor (Shannon's *source coding theorem*).

The trick: give **short codewords to frequent symbols, long ones to rare symbols**.
A **prefix code** (no codeword is the start of another) can be decoded instantly,
with no separators. **Huffman coding** builds the optimal prefix code by repeatedly
merging the two least-likely symbols into a binary tree:

```mermaid
flowchart TB
  ROOT(( )) -->|"0"| A["A  (p = 0.5)"]
  ROOT -->|"1"| N1(( ))
  N1 -->|"0"| B["B  (p = 0.25)"]
  N1 -->|"1"| N2(( ))
  N2 -->|"0"| C["C  (p = 0.125)"]
  N2 -->|"1"| D["D  (p = 0.125)"]
```

Reading root-to-leaf gives `A=0`, `B=10`, `C=110`, `D=111`. Frequent `A` costs one
bit; rare `C`/`D` cost three. The average length here, $1.75$ bits, equals the
source entropy exactly — Huffman is optimal among symbol codes.

This is the *opposite* of error coding: compression **strips** redundancy, error
correction **adds it back** in a controlled, useful form. Real systems do both,
in that order.

**Next:** why we need to add redundancy back.
