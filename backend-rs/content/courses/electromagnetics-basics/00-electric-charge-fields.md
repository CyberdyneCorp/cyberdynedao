# Electric charge & fields

Electromagnetics is the physics of **electric charge** and the fields it makes.
Charge comes in two signs (positive, negative), is **conserved**, and is
**quantized** in units of the electron charge $e \approx 1.602 \times 10^{-19}$ C.

## Coulomb's law

Two point charges push or pull along the line joining them, with a force that
falls off as the inverse square of distance:

$$\vec{F} = \frac{1}{4\pi\varepsilon_0}\,\frac{q_1 q_2}{r^2}\,\hat{r}, \qquad \frac{1}{4\pi\varepsilon_0} \approx 8.99 \times 10^9\ \text{N m}^2/\text{C}^2.$$

Like charges repel, opposites attract. The inverse-square fall-off is steep -
slide the test charge and watch the force collapse with distance:

```plot
{"title": "Coulomb force vs separation (slide the charge q)", "xLabel": "separation r (m)", "yLabel": "force (N)", "xRange": [0.1, 3], "yRange": [0, 10], "grid": true, "controls": [{"name": "q", "range": [0.2, 2], "value": 1, "label": "charge q (uC)"}], "functions": [{"expr": "8.99*q/(x^2)", "label": "F = k q^2 / r^2"}]}
```

## The electric field

Rather than track every pairwise force, we say a charge fills space with an
**electric field** $\vec{E}$ - the force per unit positive test charge:

$$\vec{E} = \frac{\vec{F}}{q_{test}}, \qquad E = \frac{1}{4\pi\varepsilon_0}\,\frac{Q}{r^2}\ \text{(point charge)}.$$

**Field lines** point the way a positive charge would be pushed: out of positive
charges, into negative ones. Their density encodes field strength.

```mermaid
flowchart LR
  POS["+Q (source)"] -->|field lines out| SPACE["surrounding space"]
  SPACE -->|field lines in| NEG["-Q (sink)"]
```

## Gauss's law

A beautiful shortcut: the **electric flux** through any closed surface depends
only on the charge **inside** it:

$$\oint \vec{E}\cdot d\vec{A} = \frac{Q_{enc}}{\varepsilon_0}.$$

For symmetric problems (spheres, infinite lines, infinite planes) Gauss's law
gives the field in one line. A line of charge gives $E \propto 1/r$; a sheet
gives a field that is **constant** with distance:

```plot
{"title": "Gauss's law: how E falls off by geometry", "xLabel": "distance r (m)", "yLabel": "E (relative)", "xRange": [0.2, 4], "yRange": [0, 6], "grid": true, "functions": [{"expr": "1/(x^2)", "label": "point charge ~ 1/r^2", "color": "#2563eb"}, {"expr": "1/x", "label": "line charge ~ 1/r", "color": "#16a34a"}, {"expr": "1 + 0*x", "label": "infinite sheet ~ const", "color": "#dc2626"}]}
```

## Where this shows up

Coulomb forces hold every **atom and molecule** together, drive **xerography**
and laser printers (charged toner), separate particles in **electrostatic
precipitators** (smokestack scrubbers), and explain why you get a **static
shock** after walking on carpet.

```matlab
k = 8.99e9; q1 = 1e-6; q2 = 2e-6; r = 0.1;
F = k*q1*q2/r^2;          % Coulomb force (N)
E = k*q1/r^2;             % field from q1 at r
```

```python
k, q1, q2, r = 8.99e9, 1e-6, 2e-6, 0.1
F = k*q1*q2/r**2          # Coulomb force (N)
E = k*q1/r**2             # field from q1 at r
```

**Next:** the energy view - potential and capacitance.
