# The Doppler effect & moving targets

A target moving relative to the radar shifts the echo's frequency — the **Doppler
effect**. For a radial velocity $v_r$ (closing positive) at wavelength $\lambda$,
the round-trip Doppler shift is

$$f_d = \frac{2 v_r}{\lambda}.$$

The factor of **2** is the round trip: the moving target both receives a
Doppler-shifted wave and re-radiates a further-shifted one. A closing target
raises the echo frequency; a receding one lowers it. Stationary clutter sits at
$f_d = 0$, so Doppler is what lets radar pull a moving car out of a mountain of
ground return.

The Doppler frequency is linear in velocity — and the slope steepens at shorter
wavelength (higher carrier), which is why automotive radars at 77 GHz measure
velocity so cleanly:

```plot
{"title": "Doppler shift vs radial velocity (fd = 2v/λ)", "xLabel": "radial velocity v (m/s)", "yLabel": "Doppler shift (kHz)", "xRange": [0, 60], "yRange": [-2, 32], "functions": [{"expr": "0.2*x", "label": "λ = 10 cm (S-band)", "color": "#2563eb"}, {"expr": "0.5*x", "label": "λ = 4 cm (X-band)", "color": "#dc2626"}], "points": [{"x": 30, "y": 6, "label": "S-band: 30 m/s → 6 kHz", "color": "#2563eb", "size": 6}, {"x": 30, "y": 15, "label": "X-band: 30 m/s → 15 kHz", "color": "#dc2626", "size": 6}]}
```

A processed Doppler spectrum shows targets as peaks displaced from the zero-Doppler
clutter spike — measuring a peak's offset reads out velocity directly. This is the
foundation of MTI and pulse-Doppler processing (Advanced course).

**Next:** measuring range continuously with CW and FMCW radar.
