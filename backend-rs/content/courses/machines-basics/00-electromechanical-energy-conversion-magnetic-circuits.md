# Electromechanical energy conversion & magnetic circuits

An electric **machine** is an energy-conversion device: it turns electrical
energy into mechanical energy (a **motor**) or the reverse (a **generator**). The
bridge between the two worlds is the **magnetic field**, so every machine is
really a cleverly arranged **magnetic circuit**.

## Flux, MMF and reluctance - the "Ohm's law" of magnetism

A coil of $N$ turns carrying current $I$ drives a **magnetomotive force**
$\mathcal{F} = N I$ (amp-turns) around an iron core, pushing magnetic **flux**
$\Phi$ through it against the core's **reluctance** $\mathcal{R}$:

$$\Phi = \frac{\mathcal{F}}{\mathcal{R}} = \frac{N I}{\mathcal{R}}, \qquad \mathcal{R} = \frac{l}{\mu A}.$$

The analogy is exact: MMF is like voltage, flux like current, reluctance like
resistance. Iron has high permeability $\mu$ (low reluctance), so it **guides**
flux the way a wire guides current - which is why motor cores are iron.

| Magnetic | Symbol | Electrical analogue |
|----------|--------|---------------------|
| MMF $\mathcal{F} = NI$ | amp-turns | voltage |
| flux $\Phi$ | weber | current |
| reluctance $\mathcal{R}$ | A-t/Wb | resistance |
| permeability $\mu$ | H/m | conductivity |

## Faraday & Lenz: a changing flux makes a voltage

A flux that **changes** through a coil induces a voltage (Faraday's law); Lenz's
law fixes the sign so the induced effect **opposes** the change:

$$e = -N\,\frac{d\Phi}{dt}.$$

This single law is behind transformers, generators, and the **back-EMF** of every
motor. Slide the frequency and watch a sinusoidal flux produce a voltage that is
bigger when the flux changes faster (and a quarter-cycle ahead):

```plot
{"title": "Faraday: induced EMF leads flux and grows with frequency (slide f)", "xLabel": "time (s)", "yLabel": "normalized", "xRange": [0, 2], "yRange": [-3.5, 3.5], "grid": true, "controls": [{"name": "f", "range": [0.5, 3], "value": 1, "label": "frequency f (Hz)"}], "functions": [{"expr": "sin(2*pi*f*x)", "label": "flux", "color": "#2563eb"}, {"expr": "f*cos(2*pi*f*x)", "label": "induced EMF ~ d(flux)/dt", "color": "#dc2626"}]}
```

## Force and torque: where the motion comes from

A current $I$ in a wire of length $l$ inside a field $B$ feels a force
$F = B I l$; arranged on a rotor at radius $r$, those forces make **torque**
$T = F r$. Equivalently, machines move toward the state of **minimum reluctance**
(maximum stored magnetic energy alignment) - the principle behind reluctance and
stepper motors.

```matlab
N = 200; I = 2; mu = 1.0e-3; A = 1e-4; len = 0.2;   % core geometry
Rel = len/(mu*A);            % reluctance
flux = N*I/Rel;              % Wb
B = flux/A; F = B*I*len;     % force on a conductor
```

```python
N, I, mu, A, length = 200, 2, 1.0e-3, 1e-4, 0.2
Rel = length/(mu*A)          # reluctance
flux = N*I/Rel               # Wb
B = flux/A; F = B*I*length   # force on a conductor
```

> **Real-world insight:** the same magnetic-circuit math sizes the iron in a phone
> charger's transformer, a hard-drive voice-coil actuator, and a 10 MW wind
> generator. Iron saturates near ~1.5-2 T, which caps how much flux (and torque)
> a given machine can produce.

**Next:** the first practical machine - the DC motor.
