# Frequency synthesis: integer-N & fractional-N

A **frequency synthesizer** generates a programmable output from one fixed
reference using a PLL with a divider.

**Integer-N.** Put a ÷N in the feedback and the loop locks to

$$f_{out} = N\,f_{ref}.$$

The output can only change in steps of $f_{ref}$ — the **channel spacing**. Fine
resolution therefore needs a **small** $f_{ref}$, which forces a narrow loop
bandwidth (slow lock) and multiplies reference noise by the large $N$. A built-in
tension.

```mermaid
flowchart LR
  REF["reference"] --> PFD["PFD + charge pump"]
  PFD --> LF["loop filter"]
  LF --> VCO["VCO"]
  VCO --> OUT["f_out = N * f_ref"]
  VCO --> DIV["divider control"]
  DIV --> MOD["integer N (or sigma-delta modulated N)"]
  MOD --> PFD
```

**Fractional-N.** Make the *average* divide ratio fractional, $N.f$, by
**dithering** the integer divider between $N$ and $N{+}1$. Now $f_{ref}$ can be
large (fast lock, low noise multiplication) while resolution is fine. The dither
pattern would create **fractional spurs**, so a **sigma-delta modulator** shapes
the divider sequence — pushing the resulting noise to high offsets where the loop
filter removes it (the same noise-shaping idea as the $\Sigma\Delta$ ADC).

The catch is exactly that quantization noise from the modulator; careful loop-
bandwidth and modulator-order choices keep in-band phase noise low. Fractional-N
synthesizers are the workhorse of modern radios and clock generators.

**Next:** recovering a clock that was never sent — CDR.
