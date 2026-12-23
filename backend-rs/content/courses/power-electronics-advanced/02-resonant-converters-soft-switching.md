# Resonant converters & soft switching

In a hard-switched converter, voltage and current overlap during each transition
- **switching loss** that grows with frequency and caps how high you can push
$f_{sw}$ (and thus how small the magnetics get). **Resonant converters** use an
LC tank to shape the waveforms so a switch turns on at **zero voltage** (ZVS) or
off at **zero current** (ZCS) - **soft switching**, with near-zero transition
loss.

That lets resonant converters run at **high frequency** (smaller, lighter) and
**high efficiency** at once - which is why the **LLC resonant converter**
dominates modern high-efficiency isolated supplies (server/telecom, LED, OLED TV,
EV on-board chargers).

The LLC is controlled by **frequency**, not duty cycle: its gain peaks near the
resonant frequency and you move around it to regulate:

```plot
{"title": "LLC resonant converter gain vs frequency (slide Q)", "xLabel": "frequency / f_resonant", "yLabel": "voltage gain", "xRange": [0.4, 2.2], "yRange": [0, 2.2], "grid": true, "controls": [{"name": "Q", "range": [2, 8], "value": 4, "label": "tank quality factor Q"}], "functions": [{"expr": "1/sqrt(1 + Q^2*(x - 1/x)^2)*2", "label": "gain |M(f)|"}]}
```

Lower $Q$ (lighter load) gives a taller, sharper gain peak; the controller picks
the switching frequency to land on the gain it needs.

## ZVS vs ZCS

- **ZVS (zero-voltage switching)** - the switch turns on when the voltage across
  it is already zero. Favoured for MOSFETs (avoids dumping the output
  capacitance's energy). LLC is a ZVS topology.
- **ZCS (zero-current switching)** - the switch turns off at zero current.
  Favoured for IGBTs/thyristors with slow turn-off tails.

> **Practical insight:** resonant/soft-switching is how you get *both* high
> frequency and high efficiency - but the gain is nonlinear in frequency and the
> design is trickier than a PWM buck. It pays off in high-density, high-efficiency
> supplies; for simple rails a hard-switched buck is fine.

**Next:** going the other way - DC to AC, the inverter.
