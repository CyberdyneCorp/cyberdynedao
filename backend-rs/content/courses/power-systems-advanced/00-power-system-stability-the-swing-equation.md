# Power system stability & the swing equation

A grid generator is a spinning mass locked in step with the whole system at
50/60 Hz. **Stability** asks: after a disturbance (a fault, a sudden load change),
do the generators **stay in synchronism** or do they slip apart?

## The swing equation

A generator's rotor angle $\delta$ (its electrical position relative to the
system reference) obeys Newton's law for rotation - the **swing equation**:

$$\frac{2H}{\omega_s}\frac{d^2\delta}{dt^2} = P_m - P_e
= P_m - \frac{V_s V_r}{X}\sin\delta.$$

Here $H$ is the **inertia constant** (stored kinetic energy per MVA), $P_m$ is the
mechanical input power, and $P_e$ is the electrical output power. When $P_m \neq
P_e$, the rotor **accelerates or decelerates** - it "swings".

The electrical power follows the same $\sin\delta$ curve from line modeling, and
the steady operating point is where $P_m$ crosses it:

```plot
{"title": "Power-angle curve: operating point where Pm meets Pe (slide Pm)", "xLabel": "rotor angle delta (deg)", "yLabel": "power (pu)", "xRange": [0, 180], "yRange": [0, 2.2], "grid": true, "controls": [{"name": "Pm", "range": [0.2, 1.8], "value": 0.8, "label": "mechanical power Pm (pu)"}], "functions": [{"expr": "2*sin(rad(x))", "label": "Pe = Pmax sin(delta)"}, {"expr": "Pm", "label": "Pm (input)", "color": "#dc2626"}]}
```

## Transient vs rotor-angle stability

- **Small-signal (rotor-angle) stability** - does the rotor settle (damped
  oscillation) after a tiny nudge? Poorly damped systems show growing inter-area
  oscillations.
- **Transient stability** - does the machine survive a **large** disturbance like
  a fault followed by a line trip? This is where the swing equation is integrated
  numerically.

## Real-world example

When a major line trips, generators swing against each other for a few seconds.
If protection clears the fault fast enough, they settle; if not, machines lose
synchronism and **out-of-step protection** islands them to save the rest. As the
grid adds inverter-based renewables (which have **no spinning inertia**), the
total system $H$ falls and frequency moves faster after a disturbance - a leading
concern for modern grid operators.

```matlab
H = 4; ws = 2*pi*50; Pmax = 2.0; Pm = 0.8;
delta0 = asin(Pm/Pmax);            % steady operating angle (rad)
accel = (ws/(2*H))*(Pm - Pmax*sin(delta0));   % ~0 at equilibrium
```

```python
import numpy as np
H, ws, Pmax, Pm = 4, 2*np.pi*50, 2.0, 0.8
delta0 = np.arcsin(Pm/Pmax)        # steady operating angle (rad)
accel = (ws/(2*H))*(Pm - Pmax*np.sin(delta0))  # ~0 at equilibrium
```

**Next:** the graphical stability test - the equal-area criterion.
