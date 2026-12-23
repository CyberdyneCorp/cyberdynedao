
# Iterative learning control

When a machine repeats the *same* trajectory over and over (a pick-and-place
cycle, a laser scan), **iterative learning control (ILC)** uses the tracking
error from one run to improve the feedforward command for the next. Over a few
iterations it drives repeatable error toward zero — beating any feedback
controller on repetitive disturbances.

The canonical first-order update on the feedforward $u_k$ over the error $e_k$:

$$u_{k+1}(t) = Q\big(u_k(t) + L\,e_k(t+\delta)\big)$$

where $L$ is the learning gain, $\delta$ a phase-lead, and $Q$ a low-pass
filter that bounds learning to frequencies where the plant model is trustworthy
(the robustness/convergence tradeoff).

```mermaid
flowchart LR
    MEM[memory: u_k, e_k] --> UPD[u_{k+1} = Q(u_k + L*e_k)]
    UPD --> RUN[run trajectory k+1]
    RUN --> ERR[measure e_{k+1}]
    ERR --> MEM
```

```python
import numpy as np
def ilc_update(u_k, e_k, L=0.5):
    # zero-phase low-pass Q as a simple moving average
    Q = np.convolve(u_k + L*e_k, np.ones(5)/5, mode='same')
    return Q

# error norm shrinks geometrically across iterations when |1 - L*G| < 1
```

```plot
{"title": "ILC tracking-error norm across iterations", "xLabel": "iteration k", "yLabel": "||e_k|| (norm)", "xRange": [0,10], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "geometric convergence", "color": "#16a34a"}]}
```

Modern variants fold in a learned plant model or even a neural feedforward, but
the convergence condition $|1 - LG(j\omega)| < 1$ over the passband of $Q$
remains the governing stability test.

**Next:** optimization-based sizing and co-design.
