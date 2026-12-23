# Maxwell's equations

Four equations, written together by James Clerk Maxwell in the 1860s, contain
**all** of classical electromagnetism. In differential form:

| # | Equation | What it says |
|---|----------|--------------|
| 1 | $\nabla\cdot\vec{E} = \dfrac{\rho}{\varepsilon_0}$ | Gauss: charge makes diverging E |
| 2 | $\nabla\cdot\vec{B} = 0$ | no magnetic monopoles (B loops close) |
| 3 | $\nabla\times\vec{E} = -\dfrac{\partial \vec{B}}{\partial t}$ | Faraday: changing B makes E |
| 4 | $\nabla\times\vec{B} = \mu_0\vec{J} + \mu_0\varepsilon_0\dfrac{\partial \vec{E}}{\partial t}$ | Ampere-Maxwell: current **and** changing E make B |

## The crucial addition: displacement current

Ampere's original law ($\nabla\times\vec{B} = \mu_0\vec{J}$) fails for a
charging capacitor - no current flows through the gap, yet there is clearly a
magnetic field around it. Maxwell's fix was the **displacement current** term
$\mu_0\varepsilon_0\,\partial\vec{E}/\partial t$: a **changing electric
field** acts like a current and makes a magnetic field.

This is the linchpin. Equations 3 and 4 now feed each other: a changing $E$ makes
$B$, a changing $B$ makes $E$ - a self-sustaining **wave** that needs no wires
and no charges to keep going. Light was suddenly an electromagnetic phenomenon.

```mermaid
flowchart LR
  E["changing E field"] -->|Ampere-Maxwell| B["makes B field"]
  B -->|Faraday| E2["changing B makes E field"]
  E2 --> E
```

## The same physics, two scales

The differential form (above) is local; the **integral form** is what you use by
hand:

$$\oint \vec{E}\cdot d\vec{A} = \frac{Q_{enc}}{\varepsilon_0}, \qquad \oint \vec{B}\cdot d\vec{l} = \mu_0 I_{enc} + \mu_0\varepsilon_0\frac{d\Phi_E}{dt}.$$

The displacement current scales with frequency, so it is negligible at DC and
**dominant** at radio and optical frequencies. Slide the frequency to see the
displacement current density grow:

```plot
{"title": "Displacement current density vs frequency (slide field amplitude)", "xLabel": "frequency f (MHz)", "yLabel": "Jd (relative)", "xRange": [0, 100], "yRange": [0, 100], "grid": true, "controls": [{"name": "E0", "range": [0.2, 2], "value": 1, "label": "E amplitude (relative)"}], "functions": [{"expr": "E0*x", "label": "Jd = eps0 dE/dt ~ f"}]}
```

## Where this shows up

Maxwell's equations underpin **all** of radio, optics, microwaves, and antennas.
Every simulation tool (Ansys HFSS, CST, COMSOL) numerically solves exactly these
equations - which is the Advanced course's numerical-EM topic.

```matlab
eps0 = 8.854e-12; mu0 = 4*pi*1e-7;
c = 1/sqrt(mu0*eps0);     % speed of light from Maxwell (~3e8 m/s)
```

```python
import numpy as np
eps0, mu0 = 8.854e-12, 4*np.pi*1e-7
c = 1/np.sqrt(mu0*eps0)   # speed of light (~3e8 m/s)
```

**Next:** the wave that falls out of these equations.
