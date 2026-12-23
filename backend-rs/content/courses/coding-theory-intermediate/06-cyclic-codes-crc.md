# Cyclic codes & CRC

A **cyclic code** is a linear code where any cyclic shift of a codeword is again a
codeword. This extra structure lets us treat bit strings as **polynomials** over
$\mathbb{F}_2$ and reduces encoding/decoding to polynomial division — implementable
with a tiny **shift register with XOR taps**, which is why it is everywhere in
hardware.

A codeword polynomial is a multiple of a fixed **generator polynomial** $g(x)$.
Encoding the message $m(x)$:

$$c(x) = m(x)\,x^{r} \;\oplus\; \big[\,m(x)\,x^{r} \bmod g(x)\,\big],$$

appending the remainder as check bits. The **CRC (cyclic redundancy check)** is
exactly this used for *detection*: transmit data + remainder; the receiver divides
by $g(x)$ and expects remainder zero.

```mermaid
flowchart LR
  MSG["message bits"] --> SR["LFSR: divide by g(x)"]
  SR --> REM["remainder = CRC bits"]
  REM --> FRAME["message ‖ CRC on the wire"]
  FRAME --> RXDIV["receiver divides by g(x)"]
  RXDIV --> CHK{"remainder = 0 ?"}
  CHK -->|"yes"| ACCEPT["accept"]
  CHK -->|"no"| DROP["error → reject / resend"]
```

A well-chosen $g(x)$ catches all single and double-bit errors, all odd numbers of
errors, and any burst shorter than the CRC length. CRC-32 guards Ethernet frames,
ZIP files and PNG chunks; it **detects** corruption (then you retransmit) rather
than correcting it.

**Next:** correcting whole symbols and bursts — Reed–Solomon.
