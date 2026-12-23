
# Gears, lead screws and motion conversion

Motors spin fast at low torque; loads usually want the opposite, or want linear
motion. **Transmission elements** bridge the gap.

A **gearbox** with ratio $N$ multiplies torque by $N$ and divides speed by $N$
(ignoring losses): $\tau_\text{out} = \eta N\,\tau_\text{motor}$ and
$\omega_\text{out} = \omega_\text{motor}/N$. It also reflects load inertia back
to the motor reduced by $N^2$, which is the key to **inertia matching**.

A **lead screw** or **ball screw** converts rotation to linear motion. With lead
$L$ (linear travel per revolution), the linear speed is $v = L\,\omega/2\pi$ and
the force is $F = 2\pi\,\eta\,\tau / L$. Ball screws reach 90%+ efficiency;
sliding lead screws are far lower and can be self-locking.

```mermaid
flowchart LR
    M[Motor: high speed, low torque] --> G[Gearbox ratio N]
    G --> S[Ball screw, lead L]
    S --> ST[Linear stage: force F, speed v]
```

The torque a screw demands from the motor rises with the load force; this is the
heart of actuator sizing:

```plot
{"title": "Required motor torque vs load force (ball screw, L=5mm)", "xLabel": "load force (kN)", "yLabel": "motor torque (N*m)", "xRange": [0,5], "yRange": [0,5], "grid": true, "functions": [{"expr": "0.884*x", "label": "torque = F*L/(2*pi*eta)", "color": "#2563eb"}]}
```

Choosing the ratio and lead is a tradeoff: more reduction means more torque but
lower top speed and more reflected friction. Sizing the whole chain — motor,
gearbox, screw, load — is the subject of the Intermediate course.

**Next:** check your understanding with a short quiz.
