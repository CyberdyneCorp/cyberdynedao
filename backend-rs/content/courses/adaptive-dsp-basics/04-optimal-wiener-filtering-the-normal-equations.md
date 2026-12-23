# Optimal Wiener filtering & the normal equations

Suppose we want an FIR filter $\mathbf{w}$ whose output $y[n]=\mathbf{w}^\mathsf{T}\mathbf{x}[n]$
best matches a **desired signal** $d[n]$. "Best" means minimum **mean-square
error** (MSE):

$$J(\mathbf{w}) = \mathbb{E}\{e^2[n]\}, \qquad e[n] = d[n] - \mathbf{w}^\mathsf{T}\mathbf{x}[n].$$

Expanding the square gives a clean quadratic in $\mathbf{w}$:

$$J(\mathbf{w}) = \sigma_d^2 - 2\,\mathbf{w}^\mathsf{T}\mathbf{p} + \mathbf{w}^\mathsf{T}\mathbf{R}\,\mathbf{w},$$

where $\mathbf{R}=\mathbb{E}\{\mathbf{x}\mathbf{x}^\mathsf{T}\}$ is the input
**autocorrelation matrix** (built from $r_{xx}$) and
$\mathbf{p}=\mathbb{E}\{d\,\mathbf{x}\}$ is the **cross-correlation vector**
(built from $r_{dx}$).

**The normal equations.** Setting the gradient to zero, $\nabla J = -2\mathbf{p} + 2\mathbf{R}\mathbf{w}=0$,
gives the **Wiener–Hopf** solution:

$$\boxed{\;\mathbf{R}\,\mathbf{w}_{\!o} = \mathbf{p} \quad\Longrightarrow\quad \mathbf{w}_{\!o}=\mathbf{R}^{-1}\mathbf{p}.\;}$$

This is the gold standard: the single best linear filter, expressed purely in
correlations. The minimum error is $J_{\min}=\sigma_d^2-\mathbf{p}^\mathsf{T}\mathbf{w}_{\!o}$.

**Why we still need to adapt.** Computing $\mathbf{w}_{\!o}$ needs $\mathbf{R}$ and
$\mathbf{p}$ in advance — i.e. the statistics — and inverting $\mathbf{R}$. In the
real world the statistics are unknown and *changing*. Adaptive algorithms find
$\mathbf{w}_{\!o}$ **from data, online, without inverting anything** — they are
iterative solvers for the normal equations.

**Next:** picture the cost we are minimising — the MSE surface.
