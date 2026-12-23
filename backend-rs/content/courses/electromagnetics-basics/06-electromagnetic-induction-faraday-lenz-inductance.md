# Electromagnetic induction: Faraday, Lenz & inductance

A static field stores energy; a **changing** magnetic field *generates*
electricity. This is the principle behind every generator and transformer.

## Faraday's law

A changing magnetic **flux** $\Phi_B = \int \vec{B}\cdot d\vec{A}$ through a
loop induces a voltage (electromotive force):

$$\mathcal{E} = -\frac{d\Phi_B}{dt}.$$

The flux changes if the field changes, the loop area changes, or the loop
rotates. A coil spun in a field gives a **sinusoidal** voltage - the AC
generator. Slide the rotation speed and see the induced EMF amplitude grow:

```plot
{"title": "Induced EMF from a coil spinning in a field (slide speed)", "xLabel": "time (s)", "yLabel": "EMF (V)", "xRange": [0, 6.2832], "yRange": [-12, 12], "grid": true, "controls": [{"name": "w", "range": [1, 4], "value": 2, "label": "angular speed w (rad/s)"}], "functions": [{"expr": "3*w*sin(w*x)", "label": "EMF = -d(phi)/dt"}]}
```

## Lenz's law: the minus sign

The minus sign in Faraday's law is **Lenz's law**: the induced current flows to
**oppose** the change that made it. Push a magnet into a coil and the coil pushes
back - that opposition is where the mechanical work goes (and why a generator is
hard to turn under load). It is conservation of energy enforced.

## Inductance

A coil resists changes in its own current by inducing a back-EMF; the
proportionality is the **inductance** $L$:

$$v = L\,\frac{di}{dt}, \qquad U = \tfrac{1}{2} L i^2, \qquad L_{solenoid} = \frac{\mu_0 N^2 A}{\ell}.$$

## Transformers

Two coils sharing a magnetic core: a changing current in the primary induces a
voltage in the secondary, scaled by the **turns ratio**:

$$\frac{V_s}{V_p} = \frac{N_s}{N_p}, \qquad \frac{I_s}{I_p} = \frac{N_p}{N_s}.$$

```mermaid
flowchart LR
  VP["primary Vp, Np turns"] --> CORE["shared iron core (flux)"]
  CORE --> VS["secondary Vs, Ns turns"]
```

## Where this shows up

Induction runs the **power grid** (generators and transformers step voltage up
for transmission, down for homes), **induction cooktops** and **wireless
chargers** (changing field heats/powers a coil), **electric guitar pickups**,
**metal detectors**, and **regenerative braking** in EVs.

```matlab
Np = 1000; Ns = 100; Vp = 230;
Vs = Vp*Ns/Np;            % step-down transformer -> 23 V
L = 1e-3; didt = 500;
vL = L*didt;              % back-EMF across an inductor
```

```python
Np, Ns, Vp = 1000, 100, 230
Vs = Vp*Ns/Np             # step-down -> 23 V
L, didt = 1e-3, 500
vL = L*didt               # back-EMF (V)
```

**Next:** how matter responds to fields.
