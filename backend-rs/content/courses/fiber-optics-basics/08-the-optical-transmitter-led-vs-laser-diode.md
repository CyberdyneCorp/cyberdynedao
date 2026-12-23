# The optical transmitter: LED vs laser diode

The transmitter converts an electrical bit stream into modulated light. Two
semiconductor sources dominate, both built from direct-bandgap III–V materials.

**LED (light-emitting diode)**
- Spontaneous emission: **broad spectrum** (tens of nm), **incoherent**, emits in
  many directions.
- Cheap and robust, but the wide spectrum causes lots of chromatic dispersion and
  little power couples into a fiber.
- Limited to low bit rates over MMF (short links).

**Laser diode (LD)**
- Stimulated emission in an optical cavity: **narrow spectrum**, **coherent**,
  directional beam that couples efficiently into SMF.
- **DFB lasers** emit essentially one wavelength — essential for high-speed and
  WDM systems.
- Faster modulation, higher power, longer reach.

A key transmitter parameter is the **L–I curve**: output optical power vs drive
current. A laser stays dark until the **threshold current** $I_{th}$, then power
rises steeply and almost linearly. We bias just above threshold and swing the
current to send 1s and 0s:

```plot
{"title": "Laser L–I curve: output power vs drive current", "xLabel": "drive current I (mA)", "yLabel": "optical power (mW)", "xRange": [0, 60], "yRange": [0, 6], "functions": [{"expr": "0.02*x", "label": "LED (gradual, low power)", "color": "#94a3b8"}, {"expr": "(x>15)*0.16*(x-15)", "label": "laser (threshold then linear)", "color": "#2563eb"}], "points": [{"x": 15, "y": 0, "label": "threshold I_th", "color": "#dc2626", "size": 6}]}
```

For most modern links the source is **directly modulated** (switch the laser
current) or driven through an **external modulator** for the highest speeds —
more on intensity modulation in the Intermediate track.

**Next:** the far end — detecting the light.
