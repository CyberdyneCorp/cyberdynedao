# Regenerative braking & energy recovery

When a drive **decelerates** a load or holds an overhauling load (a descending
hoist, a braking EV), the motor runs as a **generator**: speed and torque have
opposite signs, power is negative, and energy flows *back* from the motor into the
DC link (quadrants II and IV from the Basics course).

That energy has to go somewhere. Three options:

- **Brake resistor (dynamic braking)** — when the DC-link voltage rises, a
  chopper dumps the energy into a resistor as heat. Simple and cheap, but the
  energy is wasted.
- **Regenerative front-end** — an *active* rectifier (or a back-to-back inverter)
  returns the energy to the AC mains. Efficient; standard in elevators, cranes and
  test rigs that brake often.
- **Energy storage** — a battery or supercapacitor on the DC link absorbs the
  energy and reuses it. This is exactly **EV regenerative braking**, recharging
  the pack on every slowdown.

```plot
{"title": "DC-link voltage rises during regen until the brake chopper acts", "xLabel": "time (s)", "yLabel": "DC-link voltage (per-unit)", "xRange": [0, 1.0], "yRange": [0.9, 1.25], "functions": [{"expr": "1 + 0.18*(1 - exp(-12*x))*exp(-3*x)", "label": "V_dc during braking", "color": "#2563eb"}, {"expr": "1.15", "label": "chopper threshold", "color": "#dc2626"}]}
```

A diode-rectifier drive **cannot** push energy back to the mains, so without a
brake resistor the DC link would overvoltage and trip. Recovering braking energy
can cut total system energy use substantially in cyclic applications.

**Next:** test what you've learned.
