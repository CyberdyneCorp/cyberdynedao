
# Cryo-electron microscopy

**Cryo-EM** images molecules directly with an electron beam, no crystal needed.
Purified particles are flash-frozen in a thin film of **vitreous (glassy) ice** —
so fast that water cannot crystallise and the molecules are trapped in random
orientations. A transmission electron microscope records thousands of noisy 2D
projection images.

The breakthrough **single-particle reconstruction** workflow aligns and averages
millions of particles: software assigns each image an orientation, then
back-projects them to rebuild the 3D **Coulomb potential** density. Two advances
drove the "resolution revolution" of the 2010s — **direct electron detectors**
(fast, low-noise, enabling motion correction of beam-induced drift) and better
software (RELION, cryoSPARC). Cryo-EM excels at large, flexible assemblies
(ribosomes, membrane proteins, viruses) that resist crystallisation, and can
even resolve multiple conformational states from one sample.

```mermaid
flowchart LR
  SAMPLE["Purified particles"] --> FREEZE["Plunge-freeze in vitreous ice"]
  FREEZE --> IMG["Many noisy 2D projections"]
  IMG --> ALIGN["Assign orientations and classify"]
  ALIGN --> RECON["3D reconstruction (back-projection)"]
  RECON --> MAP["Coulomb-potential map -> atomic model"]
```

Signal-to-noise — and thus achievable resolution — improves as more particles
are averaged, scaling roughly with the square root of particle count (diminishing
returns):

```plot
{"title": "Map quality vs number of averaged particles", "xLabel": "particles (x10^3)", "yLabel": "relative SNR / quality", "xRange": [0, 100], "yRange": [0, 12], "grid": true, "functions": [{"expr": "sqrt(x)", "label": "SNR ~ sqrt(N)", "color": "#16a34a"}]}
```

**Next:** model building, refinement and validation.
