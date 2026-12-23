\
# Thermal & electronic noise

Real devices add noise from physics, not bad design. **Thermal
(Johnson-Nyquist) noise** comes from the random thermal motion of charge carriers
in any resistor at temperature $T$. Its open-circuit voltage PSD is essentially
white over all useful frequencies:

$$\overline{v_n^2} = 4 k_B T R\, B, \qquad \overline{i_n^2} = \frac{4 k_B T B}{R},$$

with $k_B = 1.38\times10^{-23}\,\text{J/K}$, $R$ the resistance and $B$ the
bandwidth. The **available noise power** is beautifully simple — independent of
$R$:

$$P_{\text{avail}} = k_B T B.$$

At room temperature this is $-174\ \text{dBm/Hz}$, the noise floor every RF
engineer memorises. Thermal noise is **Gaussian and white**, so the
Intermediate-track LTI tools apply directly: a filter of noise bandwidth $B$
passes power $k_B T B$.

**Noise figure** measures how much a stage degrades the signal-to-noise ratio:

$$F = \frac{\mathrm{SNR}_{\text{in}}}{\mathrm{SNR}_{\text{out}}}, \qquad NF = 10\log_{10} F \ \text{dB}.$$

A noiseless stage has $F = 1$ (0 dB); any real amplifier adds its own
$\overline{v_n^2}$ and so $F > 1$. Cascaded stages follow **Friis' formula**, where
the first stage dominates — hence the low-noise amplifier comes first.

Noise power grows linearly with bandwidth (and with temperature):

```plot
{"title": "Thermal noise power P = kT·B grows with bandwidth", "xLabel": "bandwidth B (arb. units)", "yLabel": "noise power (arb.)", "xRange": [0, 10], "yRange": [0, 12], "controls": [{"name": "T", "range": [0.5, 2], "value": 1, "label": "temperature factor"}], "functions": [{"expr": "T*x", "label": "P = kT·B", "color": "#2563eb"}]}
```

**Next:** how to pull a known signal out of this white noise optimally.
