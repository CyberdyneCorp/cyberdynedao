# Fault current & the role of impedance

How large is a fault current? In the simplest model it is just Ohm's law: the
source voltage divided by the impedance between the source and the fault,

$$I_\text{fault} = \frac{V}{Z_\text{source} + Z_\text{line}}.$$

A fault **close to the source** sees little line impedance, so the current is
huge; a fault far down a long feeder sees more $Z_\text{line}$ and the current is
smaller. This falling-current-with-distance relationship is what lets a relay
*locate* and *grade* faults. Watch fault current drop as the fault moves away:

```plot
{"title": "Fault current falls as the fault moves down the feeder", "xLabel": "distance to fault (km)", "yLabel": "fault current (kA)", "xRange": [0, 40], "yRange": [0, 14], "functions": [{"expr": "12/(1 + 0.18*x)", "label": "I_fault = V/(Z_src + Z_line)", "color": "#2563eb"}], "points": [{"x": 0, "y": 12, "label": "fault at the bus (max)", "color": "#dc2626", "size": 7}]}
```

Two more effects matter:

- **The DC offset.** At the instant of the fault the current cannot jump
  instantly, so a decaying **DC component** rides on top of the AC, making the
  first peak (the *asymmetrical* current) larger than the steady value. Breakers
  must be rated for it.
- **Synchronous-machine decay.** A generator's contribution starts at a high
  *sub-transient* level and decays to a lower *steady-state* value over many
  cycles.

```plot
{"title": "Fault-current envelope decays after the instant of fault", "xLabel": "time (cycles)", "yLabel": "current magnitude (kA)", "xRange": [0, 12], "yRange": [0, 16], "functions": [{"expr": "5 + 10*exp(-x/3)", "label": "rms envelope (sub-transient -> steady)", "color": "#2563eb"}, {"expr": "5", "label": "steady-state level", "color": "#16a34a"}]}
```

Relays exploit the difference between **load current** (amps) and **fault
current** (kiloamps): a fault is simply far more current than the line ever
carries normally.

**Next:** how relays actually measure those kiloamps safely.
