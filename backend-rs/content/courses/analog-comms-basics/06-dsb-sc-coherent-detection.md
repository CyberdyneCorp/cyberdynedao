# DSB-SC & coherent detection

Standard AM wastes power on a carrier line. **Double-sideband suppressed-carrier
(DSB-SC)** simply multiplies the message by the carrier with no added DC:

$$s(t) = A_c\,m(t)\cos(2\pi f_c t).$$

The spectrum keeps both sidebands but the carrier line vanishes, so all
transmitted power carries information. The catch: the envelope no longer tracks
the message (it follows $|m(t)|$ and flips phase whenever $m(t)$ crosses zero),
so a simple envelope detector fails.

To recover $m(t)$ we use **coherent (synchronous) detection**: multiply the
received signal by a *local* carrier of the same frequency **and phase**, then
low-pass filter. Using $\cos^2\theta = \tfrac12(1+\cos 2\theta)$:

$$s(t)\cos(2\pi f_c t) = \tfrac{A_c}{2}m(t) + \tfrac{A_c}{2}m(t)\cos(4\pi f_c t).$$

The low-pass filter keeps the first term ($\propto m(t)$) and discards the term
near $2f_c$:

```mermaid
flowchart LR
  RX["received s(t)"] --> MIX["× local cos(2π fc t)"]
  LO["local oscillator (phase-locked)"] --> MIX
  MIX --> LPF["low-pass filter"]
  LPF --> OUT["recovered m(t)"]
```

The price of efficiency is a **phase-coherent** local oscillator. A phase error
$\phi$ scales the output by $\cos\phi$ — at $\phi = 90°$ the signal disappears
entirely (the *quadrature-null* effect). Generating that synchronized reference
is the hard part, and motivates the carrier-recovery loops used in real receivers.

**Next:** the cheap detector that made AM radio ubiquitous.
