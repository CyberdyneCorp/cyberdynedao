# Clock & data recovery

A high-speed serial link (SerDes, USB, Ethernet, PCIe) sends **data with no
separate clock**. The receiver must extract timing from the data edges
themselves — **clock and data recovery (CDR)** — then sample each bit at its
centre.

A CDR is a PLL whose phase detector looks at **data transitions** instead of a
clean reference:

```mermaid
flowchart LR
  RX["incoming serial data"] --> PD["phase detector (e.g. bang-bang / Hogge)"]
  PD --> LF["loop filter"]
  LF --> VCO["VCO / phase interpolator"]
  VCO --> SMP["sampler"]
  RX --> SMP
  SMP --> DATA["recovered data"]
  VCO --> CLK["recovered clock"]
```

Key issues unique to CDR:

- **No transitions, no information** — long runs of identical bits starve the
  loop, so links use **8b/10b** or scrambling to guarantee edge density, and the
  loop filter must hold frequency through the gaps.
- **Jitter tolerance / transfer** — the CDR must track slow input jitter (wander)
  but reject fast jitter; this is exactly a PLL bandwidth choice.
- **The eye diagram** — overlaying many bit periods shows the **eye**; the CDR
  aims to sample at its widest, most open point, and jitter/ISI closing the eye
  is what limits the bit-error rate.

A **bang-bang** (Alexander) phase detector only reports *early or late* (a 1-bit
quantizer in the loop), giving a nonlinear but robust, low-power CDR that
dominates multi-Gb/s links.

**Next:** keeping all this clean on silicon — layout.
