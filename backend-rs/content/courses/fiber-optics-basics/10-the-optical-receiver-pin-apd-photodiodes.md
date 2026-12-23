# The optical receiver: PIN & APD photodiodes

At the far end a **photodiode** converts the arriving light back to current. An
incoming photon with enough energy lifts an electron across the bandgap, creating
a measurable photocurrent. The efficiency is the **responsivity**:

$$R = \frac{I_{ph}}{P_{opt}} \;[\text{A/W}], \qquad R = \eta\,\frac{q\lambda}{hc},$$

where $\eta$ is the quantum efficiency. Two detectors dominate:

**PIN photodiode** — an intrinsic region between p and n layers widens the
absorption zone. Simple, fast, low-noise, no internal gain. The default receiver.

**APD (avalanche photodiode)** — a high reverse bias makes carriers **multiply**
by impact ionisation, giving internal gain $M$ (typically $\times 10$). It improves
sensitivity when the following electronics are noisy, at the cost of extra
**excess noise** and temperature sensitivity.

After the photodiode comes a **transimpedance amplifier (TIA)** that turns the
small photocurrent into a usable voltage, then a decision circuit that recovers
the bits.

```mermaid
flowchart LR
  LIGHT["arriving light"] --> PD["photodiode\n(PIN or APD) → I_ph"]
  PD --> TIA["transimpedance amp"]
  TIA --> DEC["decision / clock recovery"]
  DEC --> BITS["recovered bits"]
```

The smallest optical power a receiver can still decode reliably is its
**sensitivity** — set by noise and the required error rate, which the
Intermediate track quantifies with the Q-factor and BER.

**Next:** test what you've learned.
