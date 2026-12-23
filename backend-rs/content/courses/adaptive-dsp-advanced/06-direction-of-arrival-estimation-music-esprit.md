# Direction-of-arrival estimation (MUSIC, ESPRIT)

A beamformer's angular resolution is capped by its aperture (the
**Rayleigh limit**). **Subspace methods** shatter that limit, resolving sources far
closer than a beamwidth apart — *super-resolution* DOA.

**The subspace idea.** Eigen-decompose the spatial covariance
$\mathbf{R}=\mathbf{A}\mathbf{R}_s\mathbf{A}^\mathsf{H}+\sigma^2\mathbf{I}$. Its $N$
eigenvectors split into two orthogonal groups:

- a **signal subspace** — the $K$ largest eigenvalues, spanned by the source
  steering vectors $\mathbf{a}(\theta_k)$;
- a **noise subspace** $\mathbf{E}_n$ — the remaining $N-K$, **orthogonal** to every
  true steering vector.

**MUSIC.** MUltiple SIgnal Classification exploits that orthogonality: a steering
vector pointing at a true source is orthogonal to $\mathbf{E}_n$, so the
**pseudo-spectrum**

$$P_{\text{MUSIC}}(\theta)=\frac{1}{\mathbf{a}^\mathsf{H}(\theta)\,\mathbf{E}_n\mathbf{E}_n^\mathsf{H}\,\mathbf{a}(\theta)}$$

**spikes** (denominator → 0) at each true angle. Two closely spaced sources show
two sharp peaks where a beamformer would show one blur. Slide the source
separation and watch the two MUSIC peaks resolve:

```plot
{"title": "MUSIC pseudo-spectrum: two sharp peaks resolve closely spaced sources", "xLabel": "angle θ", "yLabel": "P_MUSIC(θ)", "xRange": [-2, 2], "yRange": [0, 12], "controls": [{"name": "sep", "range": [0.15, 1.2], "value": 0.5, "label": "source separation"}], "functions": [{"expr": "1/((x-sep)^2 + 0.01) * 0.1 + 1/((x+sep)^2 + 0.01) * 0.1", "label": "P_MUSIC(θ)", "color": "#2563eb"}], "points": [{"xExpr": "sep", "y": 0, "label": "source 1", "color": "#dc2626", "size": 6}, {"xExpr": "0-sep", "y": 0, "label": "source 2", "color": "#dc2626", "size": 6}]}
```

**ESPRIT.** Estimation of Signal Parameters via Rotational Invariance Techniques
avoids the spectral *search* entirely. Split the ULA into two identical subarrays
shifted by one element; the signal subspaces of the two are related by a diagonal
matrix $\boldsymbol{\Phi}$ whose phases are *exactly* the DOAs. Solving a small
eigenvalue problem yields the angles in **closed form** — cheaper than MUSIC's grid
search and with no need for a calibrated array manifold.

**Caveats:** both need the **number of sources $K$** (estimated by AIC/MDL on the
eigenvalues), enough **snapshots** to estimate $\mathbf{R}$ well, and **uncorrelated**
sources — coherent multipath collapses the signal subspace and needs *spatial
smoothing* to repair.

**Next:** the same subspace/parametric thinking, applied to frequency.
