# Optimal & adaptive beamforming (MVDR / LCMV)

Delay-and-sum ignores the actual interference. **Adaptive beamforming** shapes the
weights from the measured covariance $\mathbf{R}$ to *place nulls on interferers*
while keeping the look direction intact.

**MVDR / Capon.** The **Minimum Variance Distortionless Response** beamformer
minimises total output power subject to **unit gain** toward the look direction
$\theta_0$ — so it suppresses everything *except* the signal of interest:

$$\min_{\mathbf{w}}\;\mathbf{w}^\mathsf{H}\mathbf{R}\,\mathbf{w}\quad\text{s.t.}\quad \mathbf{w}^\mathsf{H}\mathbf{a}(\theta_0)=1\;\;\Longrightarrow\;\; \boxed{\;\mathbf{w}_{\text{MVDR}}=\frac{\mathbf{R}^{-1}\mathbf{a}(\theta_0)}{\mathbf{a}^\mathsf{H}(\theta_0)\mathbf{R}^{-1}\mathbf{a}(\theta_0)}.\;}$$

It is the spatial Wiener filter — same $\mathbf{R}^{-1}(\cdot)$ structure as the
normal equations. The result: the mainlobe stays on $\theta_0$ but a **deep null**
is steered onto each interferer automatically. Slide the interferer angle and watch
the adaptive pattern's null lock onto it (DAS, grey, cannot):

```plot
{"title": "Adaptive (MVDR) pattern steers a deep null onto the interferer; DAS cannot", "xLabel": "angle variable ψ", "yLabel": "|response|", "xRange": [-3.14, 3.14], "yRange": [0, 1.05], "controls": [{"name": "ji", "range": [-2.5, 2.5], "value": 1.4, "label": "interferer angle ψ_i"}], "functions": [{"expr": "abs(sin(6*x/2)/(6*sin(x/2)))", "label": "delay-and-sum (fixed)", "color": "#94a3b8"}, {"expr": "abs(sin(6*x/2)/(6*sin(x/2))) * abs(sin((x-ji)/2))", "label": "adaptive: null at interferer", "color": "#2563eb"}], "points": [{"xExpr": "ji", "y": 0, "label": "interferer", "color": "#dc2626", "size": 7}]}
```

**LCMV.** **Linearly Constrained Minimum Variance** generalises MVDR to *several*
linear constraints $\mathbf{C}^\mathsf{H}\mathbf{w}=\mathbf{f}$ — e.g. hold gain on
two friendly directions, or force exact nulls on known jammers:

$$\mathbf{w}_{\text{LCMV}}=\mathbf{R}^{-1}\mathbf{C}\big(\mathbf{C}^\mathsf{H}\mathbf{R}^{-1}\mathbf{C}\big)^{-1}\mathbf{f}.$$

The **generalized sidelobe canceller (GSC)** reformulates LCMV as an *unconstrained*
adaptive filter — letting LMS/RLS from the Intermediate course run the array online.

**The catch — robustness.** MVDR is brutal when the look-direction steering vector
is even slightly wrong (array calibration error, look-angle mismatch): it can
**self-null the desired signal**. **Diagonal loading** ($\mathbf{R}+\gamma\mathbf{I}$)
and robust-Capon variants tame this and are essential in practice.

**Next:** instead of steering, *estimate* the angles — DOA.
