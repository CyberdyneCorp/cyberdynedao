# Radar cross-section (RCS)

The **radar cross-section** $\sigma$ (units: square metres) measures how much
power a target scatters *back toward the radar* — not its physical size. A flat
metal plate facing the radar has a huge RCS; angle it away and the RCS collapses
because the energy reflects elsewhere. Formally,

$$\sigma = \lim_{R\to\infty} 4\pi R^2 \frac{S_{\text{scattered}}}{S_{\text{incident}}},$$

the equivalent area that would scatter isotropically to give the observed echo.

RCS depends on **geometry, material and aspect angle**, and varies enormously:

| Target | Typical RCS (m²) |
| --- | --- |
| Insect / small bird | 0.00001 – 0.01 |
| Human | ~1 |
| Car | ~100 |
| Cargo ship | thousands |
| Stealth aircraft | 0.001 or less |

Because the range equation carries $\sigma$ linearly while range enters as $R^4$,
**halving a target's RCS only cuts detection range by about 16%** ($2^{-1/4}$).
This is exactly the stealth design principle: shape facets to deflect energy
away from the radar, and coat surfaces with radar-absorbent material, to drive
$\sigma$ down by orders of magnitude.

A real target's RCS also **fluctuates** pulse-to-pulse (Swerling models) as its
aspect and the interference of its scattering centres change — which is why
detection is treated statistically (Intermediate course).

**Next:** how the antenna sets where the radar looks and how finely it resolves
angle.
