# Materials: dielectrics, conductors & boundaries

Fields behave differently inside matter. Two material constants capture the
response: the **permittivity** $\varepsilon$ (electric) and the **permeability**
$\mu$ (magnetic), usually written relative to vacuum:

$$\varepsilon = \varepsilon_r\,\varepsilon_0, \qquad \mu = \mu_r\,\mu_0.$$

## Dielectrics: insulators that polarize

A **dielectric** has no free charge, but its molecules **polarize** in a field,
partly cancelling it. This lets a capacitor store more charge at the same
voltage: filling the gap with a dielectric of constant $\varepsilon_r$ multiplies
capacitance by $\varepsilon_r$:

$$C = \varepsilon_r\,\frac{\varepsilon_0 A}{d}.$$

```plot
{"title": "A dielectric multiplies capacitance (slide eps_r)", "xLabel": "plate gap d (mm)", "yLabel": "capacitance (pF)", "xRange": [0.2, 5], "yRange": [0, 400], "grid": true, "controls": [{"name": "epsr", "range": [1, 10], "value": 4, "label": "relative permittivity eps_r"}], "functions": [{"expr": "8.854*epsr*100/x", "label": "C = eps_r eps0 A / d"}]}
```

Common values: vacuum 1, air ~1, paper ~3, glass ~5, water ~80. Every dielectric
also has a **breakdown field** above which it arcs (air ~3 MV/m).

## Conductors: free charge moves

Inside a conductor in **electrostatic** equilibrium, charges rearrange until the
internal field is **zero** and all the excess charge sits on the **surface**.
That is why a metal box (a **Faraday cage**) shields its interior from external
fields - the basis of EMI shielding and why you are safe in a car during
lightning.

## Magnetic materials

| Class | $\mu_r$ | Example |
|-------|---------|---------|
| Diamagnetic | slightly < 1 | copper, water |
| Paramagnetic | slightly > 1 | aluminum |
| **Ferromagnetic** | huge (100s-1000s) | iron, steel, ferrite |

Ferromagnets concentrate flux (transformer and motor cores) and show
**hysteresis** - they remember their magnetization (permanent magnets, data
storage).

## Boundary behaviour

At an interface between two media, the fields jump in a fixed way: the
**tangential E** and **tangential H** are continuous, while the **normal D** and
**normal B** are continuous. These boundary conditions are what bend light and
radio waves at surfaces - the subject of the Intermediate course.

```mermaid
flowchart LR
  M1["medium 1 (eps1, mu1)"] --> BC["boundary: tangential E, normal D continuous"]
  BC --> M2["medium 2 (eps2, mu2)"]
```

```matlab
eps0 = 8.854e-12; epsr = 4; A = 0.01; d = 1e-3;
C = epsr*eps0*A/d;        % capacitance with dielectric (F)
```

```python
eps0, epsr, A, d = 8.854e-12, 4, 0.01, 1e-3
C = epsr*eps0*A/d         # capacitance with dielectric (F)
```

**Next:** map the field of point charges yourself.
