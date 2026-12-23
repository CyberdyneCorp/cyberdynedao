# Emerging photonics: LiDAR, sensing and quantum

Beyond communications and power, light is becoming a universal sensor and even a
computing medium. Three frontiers stand out.

## LiDAR: seeing with light

**LiDAR (Light Detection and Ranging)** fires laser pulses and times the echo to
build a 3D point cloud. The range follows the simplest physics in photonics:

$$d = \frac{c\,\Delta t}{2}.$$

Time-of-flight LiDAR resolves distance to centimetres; **FMCW LiDAR** (frequency-
modulated continuous wave, borrowed from coherent optics) also measures velocity
via Doppler. Slide the target distance and watch the round-trip time grow:

```plot
{"title": "LiDAR round-trip time vs distance (light travels 0.3 m/ns)", "xLabel": "target distance (m)", "yLabel": "round-trip time (ns)", "xRange": [0, 200], "yRange": [0, 1400], "grid": true, "controls": [{"name": "d", "range": [10, 200], "value": 100, "label": "target distance (m)"}], "functions": [{"expr": "2*x/0.3", "label": "round-trip time"}], "points": [{"xExpr": "d", "yExpr": "2*d/0.3", "label": "selected", "color": "#dc2626", "size": 7}]}
```

LiDAR guides self-driving cars and drones, maps terrain from aircraft, and the
small ToF sensor in your phone autofocuses the camera and powers face unlock.

## Optical sensing

Light is an exquisite probe because its wavelength and phase shift with tiny
changes in the environment:

- **Fiber-optic sensors** measure temperature, strain, and pressure along a whole
  cable - structural health of bridges, pipelines, and oil wells.
- **Interferometers** detect sub-wavelength displacement; LIGO used kilometre-scale
  ones to detect gravitational waves.
- **Spectroscopy** identifies gases and materials by the wavelengths they absorb -
  pulse oximeters, breath analyzers, environmental monitors.

```mermaid
flowchart LR
  LASER["laser"] --> SPLIT["beam splitter"]
  SPLIT --> REF["reference arm"]
  SPLIT --> SENSE["sensing arm (sees the world)"]
  REF --> COMB["recombine -> interference"]
  SENSE --> COMB
  COMB --> DET["detector reads phase shift"]
```

## Photonic and quantum computing

- **Photonic computing:** light does matrix multiplication by interference -
  fast, parallel, low-energy - attractive for AI accelerators and on-chip optical
  neural networks.
- **Quantum photonics:** single photons make excellent **qubits** that travel at
  light speed and barely decohere, powering **quantum key distribution** (provably
  secure communication) and one leading approach to quantum computing.

```matlab
c = 3e8; t_round = 666e-9;        % measured round-trip time
distance = c*t_round/2;           % ~100 m
```

```python
c, t_round = 3e8, 666e-9          # speed, round-trip time
distance = c*t_round/2            # ~100 m
```

> **Real-world hook:** LiDAR sits on robotaxis and iPhones; fiber sensors watch
> oil wells and bridges; quantum key distribution already secures some banking and
> government links over fiber. Photonic AI chips are an active commercial race.

**Next:** simulate a ring resonator and a solar cell in code.
