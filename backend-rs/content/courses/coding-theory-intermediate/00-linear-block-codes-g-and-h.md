# Linear block codes: G and H

A **linear block code** maps $k$ message bits to $n$ codeword bits so that any sum
(XOR) of codewords is again a codeword. That linearity makes everything computable
with two matrices over $\mathbb{F}_2$ (arithmetic mod 2):

- The **generator matrix** $G$ ($k \times n$) encodes: $\mathbf{c} = \mathbf{m}\,G$.
- The **parity-check matrix** $H$ ($(n-k) \times n$) validates: $\mathbf{c}$ is a
  valid codeword **iff** $H\mathbf{c}^{\top} = \mathbf{0}$.

In **systematic** form $G = [\,I_k \mid P\,]$, so the first $k$ codeword bits are
the message verbatim and the rest are parity. Then $H = [\,P^{\top} \mid I_{n-k}\,]$.

```mermaid
flowchart LR
  M["message m (k bits)"] --> G["× G  (encode)"]
  G --> C["codeword c (n bits)"]
  C --> CH["channel"]
  CH --> R["received r = c ⊕ e"]
  R --> H["× Hᵀ  (check)"]
  H --> S["syndrome s"]
```

The minimum distance equals the **smallest number of columns of $H$ that sum to
zero**. Notation $(n, k, d_{\min})$ summarises a code — e.g. a $(7,4,3)$ code carries
4 bits in 7 and corrects one error.

**Next:** using the syndrome to actually locate the error.
