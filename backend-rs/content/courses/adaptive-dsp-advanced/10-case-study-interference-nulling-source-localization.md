# Case study: interference nulling & source localization

A capstone tying every thread together. Scenario: an $N=8$ element ULA
($d=\lambda/2$) on a radio receiver must (a) **find** where signals are coming from,
(b) **lock onto** the wanted one, and (c) **null** a strong jammer — all online,
all from the array data.

**Step 1 — estimate the covariance.** Collect $L$ snapshots and form
$\hat{\mathbf{R}}=\frac1L\sum_n\mathbf{x}[n]\mathbf{x}^\mathsf{H}[n]$. Everything below is a
function of $\hat{\mathbf{R}}$ — the spatial analogue of the time-domain $\mathbf{R}$
that built the Wiener filter.

**Step 2 — localize the sources (DOA).** Eigen-decompose $\hat{\mathbf{R}}$; use
AIC/MDL on the eigenvalues to decide there are $K=2$ sources. Run **MUSIC** to get
two sharp peaks: the **signal of interest** at $\theta_s$ and a **jammer** at
$\theta_j$. (ESPRIT would give the same angles in closed form, cheaper.)

**Step 3 — beamform with a null on the jammer.** Build the **MVDR** weights toward
$\theta_s$:

$$\mathbf{w}=\frac{\hat{\mathbf{R}}^{-1}\mathbf{a}(\theta_s)}{\mathbf{a}^\mathsf{H}(\theta_s)\hat{\mathbf{R}}^{-1}\mathbf{a}(\theta_s)}.$$

Because the jammer dominates $\hat{\mathbf{R}}$, minimising output power *forces a
deep null* onto $\theta_j$ while the constraint holds unit gain on $\theta_s$. Add
**diagonal loading** $\hat{\mathbf{R}}+\gamma\mathbf{I}$ so a small steering-vector error
doesn't self-null the wanted signal. The resulting pattern: mainlobe on the signal,
deep notch on the jammer — slide the jammer angle and watch the null track it:

```plot
{"title": "Final pattern: mainlobe on signal (ψ=0), deep adaptive null on the jammer", "xLabel": "angle variable ψ", "yLabel": "|array response|", "xRange": [-3.14, 3.14], "yRange": [0, 1.05], "controls": [{"name": "jam", "range": [-2.5, 2.5], "value": 1.6, "label": "jammer angle ψ_j"}], "functions": [{"expr": "abs(sin(8*x/2)/(8*sin(x/2))) * abs(sin((x-jam)/2))/abs(sin(jam/2) + 0.05)", "label": "MVDR pattern", "color": "#2563eb"}], "points": [{"x": 0, "y": 1, "label": "signal of interest", "color": "#16a34a", "size": 7}, {"xExpr": "jam", "y": 0, "label": "jammer (nulled)", "color": "#dc2626", "size": 7}]}
```

**Step 4 — track.** Sources move, so re-estimate $\hat{\mathbf{R}}$ over a sliding
window (or update it with a forgetting factor — exactly the **RLS** mechanism) and
recompute. The array continuously re-points and re-nulls.

**The big picture.** Spatial processing is temporal adaptive filtering with
geometry: $\mathbf{R}^{-1}\mathbf{p}$ becomes $\mathbf{R}^{-1}\mathbf{a}(\theta)$, taps in
time become sensors in space, frequency becomes angle, and the periodogram-vs-AR
resolution story repeats as beamforming-vs-MUSIC. Master one and you have the
other. This is the engine behind phased-array radar, 5G massive MIMO, GPS
anti-jam, sonar, ultrasound and radio astronomy.

**Next:** the final quiz.
