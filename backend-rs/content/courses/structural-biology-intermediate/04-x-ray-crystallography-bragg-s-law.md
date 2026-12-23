
# X-ray crystallography: Bragg's law

X-ray crystallography has solved the majority of known atomic structures. The
sample is a **crystal** — a periodic 3D array of identical molecules — because a
single molecule scatters far too few X-rays to detect; the crystal lattice
amplifies scattering into discrete **diffraction spots (reflections)**.
Constructive interference occurs only at angles satisfying **Bragg's law**,
$$n\lambda = 2d\sin\theta,$$
where $d$ is the spacing between lattice planes, $\theta$ the incidence angle and
$\lambda$ the X-ray wavelength (~1 Å). Smaller $d$ (finer detail) diffracts to
larger $\theta$, so high-resolution data sit at the edge of the detector.

Each reflection has a measurable **intensity** (giving the amplitude) but the
**phase is lost** — the famous *phase problem*, solved by molecular replacement,
heavy-atom (isomorphous replacement) or anomalous methods. Combining amplitudes
and phases via a Fourier transform yields the **electron-density map**, into
which the atomic model is built.

```mermaid
flowchart LR
  XTAL["Protein crystal"] --> BEAM["X-ray beam"]
  BEAM --> DIFF["Diffraction pattern (reflections)"]
  DIFF --> AMP["Intensities -> amplitudes"]
  DIFF --> PHASE["Phase problem -> MR / SAD / MIR"]
  AMP --> FT["Fourier transform"]
  PHASE --> FT
  FT --> MAP["Electron-density map -> atomic model"]
```

Bragg's law ties diffraction angle to plane spacing; for fixed $\lambda$ the
required $\sin\theta$ rises as spacing shrinks:

```plot
{"title": "Bragg condition: sin(theta) vs 1/d", "xLabel": "1/d (1/Angstrom)", "yLabel": "sin(theta) (lambda=1.5 A)", "xRange": [0, 1], "yRange": [0, 1], "grid": true, "functions": [{"expr": "0.75*x", "label": "sin(theta) = lambda/(2d)", "color": "#2563eb"}]}
```

**Next:** cryo-electron microscopy and resolution.
