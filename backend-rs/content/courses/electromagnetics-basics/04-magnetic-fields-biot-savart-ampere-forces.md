# Magnetic fields: Biot-Savart, Ampere & forces

**Moving** charge - a current - creates a **magnetic field** $\vec{B}$. Unlike
electric field lines, magnetic field lines form **closed loops** (there are no
magnetic monopoles).

## Two ways to find B

**Biot-Savart law** - sum the contribution of every current element (the
magnetic analogue of Coulomb's law):

$$d\vec{B} = \frac{\mu_0}{4\pi}\,\frac{I\,d\vec{l} \times \hat{r}}{r^2}, \qquad \mu_0 = 4\pi \times 10^{-7}\ \text{T m/A}.$$

**Ampere's law** - for symmetric geometries, the line integral of $\vec{B}$
around a loop equals the enclosed current (the magnetic Gauss):

$$\oint \vec{B}\cdot d\vec{l} = \mu_0 I_{enc}.$$

A long straight wire gives $B = \mu_0 I / (2\pi r)$ - falling off as $1/r$.
Slide the current and watch the field grow:

```plot
{"title": "Field around a long straight wire: B = mu0 I/(2 pi r)", "xLabel": "distance from wire r (mm)", "yLabel": "B (uT)", "xRange": [1, 50], "yRange": [0, 60], "grid": true, "controls": [{"name": "I", "range": [1, 20], "value": 5, "label": "current I (A)"}], "functions": [{"expr": "200*I/x", "label": "B(r)"}]}
```

## Forces: the Lorentz law

A magnetic field pushes on moving charge and on current-carrying wires:

$$\vec{F} = q\,\vec{v} \times \vec{B}, \qquad \vec{F} = I\,\vec{L} \times \vec{B}.$$

The force is **perpendicular** to both velocity and field (right-hand rule), so a
charge in a uniform field travels in a **circle** at the cyclotron frequency
$\omega_c = qB/m$. The magnetic force does **no work** (it only steers).

```mermaid
flowchart LR
  I["current I in wire"] --> B["external field B"]
  B --> F["force F = I L x B (sideways)"]
```

## Where this shows up

This is the heart of every **electric motor** (force on a current loop),
**loudspeaker** (force on a voice coil), **MRI scanner** (huge superconducting
$B$), **mass spectrometer** and **cyclotron** (circular charge paths), and the
**maglev** train.

```matlab
mu0 = 4*pi*1e-7; I = 10; r = 0.05;
B = mu0*I/(2*pi*r);       % field of a long wire (T)
F = I*0.2*B;              % force on a 0.2 m wire (N)
```

```python
import numpy as np
mu0, I, r = 4*np.pi*1e-7, 10, 0.05
B = mu0*I/(2*np.pi*r)     # field of a long wire (T)
F = I*0.2*B               # force on a 0.2 m wire (N)
```

**Next:** changing fields make voltage - induction.
