# The decibel link & SNR view

Radar quantities span many orders of magnitude, so engineers work in
**decibels**. A power ratio becomes

$$X_{\text{dB}} = 10\log_{10}\!\left(\frac{P}{P_{\text{ref}}}\right),$$

which turns the range equation's products and divisions into additions and
subtractions — a **link budget** you can do on paper.

What matters for detection is not raw echo power but the **signal-to-noise
ratio** (SNR). The receiver itself generates **thermal noise** of power
$N = k T_s B$, where $k$ is Boltzmann's constant, $T_s$ the system noise
temperature and $B$ the bandwidth. Combining with the range equation:

$$\text{SNR} = \frac{P_t\,G^2\,\lambda^2\,\sigma}{(4\pi)^3\,R^4\,k T_s B\,L},$$

with $L$ lumping system losses. Detection requires SNR above a threshold set by
the tolerable false-alarm rate (detection theory, Intermediate course).

Two free wins fall out of dB thinking:

- **Pulse integration.** Summing $n$ echoes coherently raises SNR by a factor
  $n$ (10·log₁₀ n dB) — collecting more looks beats raising power.
- **Lowering noise.** Every dB shaved off the noise figure is a dB of SNR, often
  cheaper than a dB of transmit power.

Since SNR ∝ 1/R⁴, in dB the SNR falls **40·log₁₀** per decade of range — a steep
but *linear-in-dB* line that makes range/power trade-offs easy to read off a
budget.

**Next:** test what you've learned.
