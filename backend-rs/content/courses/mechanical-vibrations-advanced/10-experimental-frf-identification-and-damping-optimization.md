
# Experimental FRF identification and damping optimization

Models must meet measurements. In **experimental modal analysis**, you excite a structure (impact hammer or shaker), record input force and output acceleration, and estimate the **frequency-response function** $H(\omega)=\dfrac{\text{output}}{\text{input}}$. Curve-fitting the peaks recovers natural frequencies, damping ratios and mode shapes (algorithms: peak-picking, rational-fraction polynomial, PolyMAX / LSCF). The estimate $H_1=S_{fx}/S_{ff}$ from cross/auto power spectra is robust to output noise; coherence flags bad bands.

The data-driven payoff is **optimization**: choose damping-treatment parameters (constrained-layer thickness, TMD tuning, mount stiffness) to minimize a vibration objective — peak response, RMS acceleration, or transmitted energy — subject to mass and cost constraints. Gradient or surrogate-based optimizers (and increasingly Bayesian optimization / ML surrogates over FE results) drive the iteration, converging the objective as below.

```plot
{"title": "Optimization convergence of an RMS-vibration objective", "xLabel": "iteration", "yLabel": "objective", "xRange": [0,12], "yRange": [0,1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "objective", "color": "#16a34a"}]}
```

```python
import numpy as np
from scipy.optimize import minimize_scalar
# tune absorber natural-frequency ratio to minimize primary peak response
def peak_response(beta, mu=0.05, z2=0.1):
    r = np.linspace(0.5, 1.5, 800)
    num = np.sqrt((beta**2 - r**2)**2 + (2*z2*beta*r)**2)
    den = np.abs((1 - r**2)*(beta**2 - r**2) - mu*beta**2*r**2
                 + 1j*2*z2*beta*r*(1 - r**2 - mu*r**2))
    return np.max(num/den)
res = minimize_scalar(peak_response, bounds=(0.8, 1.1), method='bounded')
print(f"optimal tuning ratio beta={res.x:.3f}, peak={res.fun:.2f}")
```

**Next:** check your understanding of multi-DOF and applied methods.
