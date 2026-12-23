# Sensor arrays & the spatial signal model

So far the filter combined a signal with *past samples of itself* (taps in time).
A **sensor array** combines the *same instant across many sensors in space* — and
the maths is identical, with spatial position playing the role of time delay.

**The geometry.** Take a **uniform linear array (ULA)** of $N$ sensors spaced $d$
apart. A plane wave from angle $\theta$ (off broadside) reaches each sensor a
little later: sensor $m$ sees an extra path $m\,d\sin\theta$, i.e. a phase shift
$m\,\dfrac{2\pi d}{\lambda}\sin\theta$. Collect these into the **steering vector**:

$$\mathbf{a}(\theta) = \big[\,1,\; e^{j\phi},\; e^{j2\phi},\;\dots,\; e^{j(N-1)\phi}\,\big]^\mathsf{T},\qquad \phi = \tfrac{2\pi d}{\lambda}\sin\theta.$$

The steering vector is the spatial signature of a direction — the array's analogue
of a complex exponential in frequency.

**The data model.** With $K$ sources $s_k[n]$ arriving from angles $\theta_k$ plus
sensor noise $\mathbf{n}[n]$, the $N$-vector of sensor outputs is

$$\mathbf{x}[n] = \sum_{k=1}^{K}\mathbf{a}(\theta_k)\,s_k[n] + \mathbf{n}[n] = \mathbf{A}\,\mathbf{s}[n] + \mathbf{n}[n].$$

Everything downstream is built from the **spatial covariance matrix**
$\mathbf{R}=\mathbb{E}\{\mathbf{x}\mathbf{x}^\mathsf{H}\}=\mathbf{A}\mathbf{R}_s\mathbf{A}^\mathsf{H}+\sigma^2\mathbf{I}$,
estimated in practice by $\hat{\mathbf{R}}=\frac1L\sum_n\mathbf{x}[n]\mathbf{x}^\mathsf{H}[n]$.

**The half-wavelength rule.** Choose $d=\lambda/2$. Larger spacing causes
**spatial aliasing** — distinct directions share a steering vector, the spatial
twin of temporal aliasing from the FFT recap. Smaller spacing wastes aperture and
worsens resolution.

The **aperture** $Nd$ sets resolution exactly as observation time sets frequency
resolution: more sensors, finer angular detail.

**Next:** the simplest way to point an array — delay-and-sum.
