# Linear block and cyclic codes

**Channel coding** adds *structured* redundancy so the receiver can detect and
correct errors -- trading a little rate for a lot of reliability. The simplest
family is **linear block codes**: take $k$ data bits, append $n-k$ parity bits to
make an $n$-bit codeword.

## Parity, distance, and what you can fix

A code's power is its **minimum Hamming distance** $d_{min}$ -- the fewest bit
flips between any two codewords. It can:

$$\text{detect } d_{min}-1 \text{ errors}, \qquad
\text{correct } \left\lfloor \frac{d_{min}-1}{2} \right\rfloor \text{ errors}.$$

A single parity bit has $d_{min} = 2$: detects one error, corrects none. The
**Hamming(7,4)** code has $d_{min} = 3$: corrects any single-bit error in 7.

## The generator and parity-check matrices

Encoding is $\mathbf{c} = \mathbf{m}\,G$ over GF(2); checking is the **syndrome**
$\mathbf{s} = \mathbf{r}\,H^\top$. If $\mathbf{s} = 0$ the word is valid; otherwise
the syndrome **points at the error location**:

```mermaid
flowchart LR
  M["message m (k bits)"] --> ENC["encode c = m G"]
  ENC --> CH["channel (flips some bits)"]
  CH --> SYN["syndrome s = r H^T"]
  SYN --> DEC["s -> error position -> correct"]
```

## Cyclic codes and the CRC

**Cyclic codes** are linear codes where any cyclic shift of a codeword is also a
codeword -- which lets you encode with simple shift-register polynomial division
instead of matrix math. The everyday workhorse is the **CRC** (Cyclic Redundancy
Check): treat the message as a polynomial, divide by a generator polynomial, and
append the remainder. CRCs guard Ethernet frames, ZIP files, and disk sectors --
they **detect** errors (you retransmit) rather than correct them.

Coding gives you a **coding gain**: the dB of $E_b/N_0$ you save at a target BER.
More redundancy buys more gain but costs rate -- a tradeoff curve:

```plot
{"title": "Coding gain vs code rate (illustrative)", "xLabel": "code rate k/n", "yLabel": "coding gain (dB, illustrative)", "xRange": [0.2, 1], "yRange": [0, 8], "grid": true, "functions": [{"expr": "7*(1 - x)", "label": "more redundancy -> more gain"}]}
```

```matlab
% Hamming(7,4) single-error correction
n = 7; k = 4; dmin = 3;
t = floor((dmin-1)/2);        % corrects t = 1 error
```

```python
n, k, dmin = 7, 4, 3
t = (dmin - 1)//2             # corrects 1 error
```

> **Practical insight:** detection (CRC + retransmit) is cheap and perfect when a
> back-channel exists (Wi-Fi, TCP); correction (FEC) is essential when it does not
> (broadcast, deep space, storage).

**Next:** coding that works on a continuous stream -- convolutional codes.
