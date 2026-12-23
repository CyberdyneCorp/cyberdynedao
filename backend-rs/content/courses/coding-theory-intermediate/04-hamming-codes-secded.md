# Hamming codes & SECDED

The **Hamming codes** are the classic single-error-correcting linear codes. The
$(7,4)$ Hamming code carries 4 data bits in 7, with $d_{\min} = 3$. Its genius:
arrange the columns of $H$ to be the binary numbers $1$ through $7$. Then the
syndrome read as a binary number **is the position of the flipped bit** — flip it
back and you are done.

```mermaid
flowchart LR
  D["4 data bits"] --> ENC["add 3 parity bits<br/>(positions 1,2,4)"]
  ENC --> C7["7-bit codeword"]
  C7 --> CH["channel (≤1 flip)"]
  CH --> SYN["syndrome = bit position"]
  SYN --> CORR["flip that bit → corrected"]
```

Hamming codes are **perfect**: every 7-bit word is either a codeword or exactly one
flip from a unique codeword — no waste. Their rate is high ($4/7 \approx 0.57$),
which is why they beat repetition for the same protection.

Add **one more overall parity bit** to get the $(8,4)$ **SECDED** code with
$d_{\min} = 4$: it **S**ingle-**E**rror **C**orrects *and* **D**ouble-**E**rror
**D**etects. This is the workhorse of ECC memory — every DRAM error-correcting
DIMM uses a SECDED (often extended Hamming) code to silently fix the single-bit
flips that cosmic rays cause.

**Next:** codes built from polynomials — cyclic codes and CRC.
