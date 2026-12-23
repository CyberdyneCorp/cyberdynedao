
# Molecular spectroscopy

**Spectroscopy** measures transitions between quantized states by absorption or
emission of light, with the resonance condition $\Delta E = h\nu$. Different
energy scales probe different motions: **microwave** (rotational), **infrared**
(vibrational), **UV–visible** (electronic), and **NMR** (nuclear spin in a
magnetic field).

For a **harmonic vibration**, allowed transitions are $\Delta v = \pm 1$ and
require a changing dipole moment; the fundamental appears at the vibrational
frequency $\tilde\nu = (1/2\pi c)\sqrt{k/\mu}$, where $\mu$ is the reduced mass.
**Rotational** levels are $E_J = h c B J(J+1)$, giving evenly spaced lines in a
rigid rotor. A spectral peak is well modelled by a Lorentzian/Gaussian band
centred at the transition frequency:

```plot
{"title": "Absorption band (Gaussian line shape) centred at ν0=5", "xLabel": "frequency (relative)", "yLabel": "absorbance", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-(x-5)^2)", "label": "absorption band", "color": "#dc2626"}]}
```

Selection rules, peak positions and intensities are computed directly from the
electronic-structure and partition-function machinery, making spectroscopy the
key validation of molecular models.

```mermaid
flowchart LR
  MW["Microwave → rotational"] --> SP["Spectrum"]
  IR["Infrared → vibrational"] --> SP
  UV["UV–Vis → electronic"] --> SP
  NMR["NMR → nuclear spin"] --> SP
  SP --> ID["Structure & dynamics"]
```

**Next:** learning the energy surface itself — ML interatomic potentials.
