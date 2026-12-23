# Syndrome decoding

The receiver gets $\mathbf{r} = \mathbf{c} \oplus \mathbf{e}$, where $\mathbf{e}$ is
the (unknown) error pattern. Multiply by $H$:

$$\mathbf{s} = H\mathbf{r}^{\top} = H(\mathbf{c}\oplus\mathbf{e})^{\top}
= \underbrace{H\mathbf{c}^{\top}}_{=\,0} \oplus\, H\mathbf{e}^{\top}
= H\mathbf{e}^{\top}.$$

The **syndrome** $\mathbf{s}$ depends only on the *error*, not the message — a huge
simplification. If $\mathbf{s} = \mathbf{0}$, no (detectable) error. Otherwise the
syndrome points at the most likely error pattern:

```mermaid
flowchart LR
  R["received r"] --> CALC["s = H rᵀ"]
  CALC --> Z{"s = 0 ?"}
  Z -->|"yes"| OK["accept r"]
  Z -->|"no"| LUT["syndrome → error e"]
  LUT --> FIX["correct: ĉ = r ⊕ e"]
```

For a single-error-correcting code, each single-bit error gives a **distinct**
syndrome equal to the corresponding **column of $H$** — so the syndrome literally
*is* the address of the flipped bit. A small lookup table (standard array) maps
syndrome → most-likely error, the decoder XORs it out, and the codeword is
restored. This is **maximum-likelihood decoding** done cheaply.

**Next:** the most famous instance — Hamming codes.
