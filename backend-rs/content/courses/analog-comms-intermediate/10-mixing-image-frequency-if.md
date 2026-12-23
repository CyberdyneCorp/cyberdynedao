# Mixing, image frequency & IF

A **mixer** multiplies two signals; for inputs at $f_{\mathrm{RF}}$ and
$f_{\mathrm{LO}}$ the output contains the **sum** $f_{\mathrm{RF}}+f_{\mathrm{LO}}$
and **difference** $|f_{\mathrm{RF}}-f_{\mathrm{LO}}|$. The IF stage keeps the
difference and rejects the rest. But the difference relation has a sting: **two**
input frequencies map to the same IF.

If the LO is set so that $f_{\mathrm{LO}} = f_{\mathrm{RF}} + f_{\mathrm{IF}}$,
then both the wanted $f_{\mathrm{RF}}$ **and** the **image**

$$f_{\mathrm{image}} = f_{\mathrm{LO}} + f_{\mathrm{IF}} = f_{\mathrm{RF}} + 2f_{\mathrm{IF}}$$

produce the same difference frequency and fall straight into the IF passband. A
strong station at the image would interfere with the one you want. Below, the
wanted signal and its image sit symmetrically about the LO, both $f_{\mathrm{IF}}$
away:

```plot
{"title": "Image frequency: wanted and image straddle the LO, both at fIF offset", "xLabel": "frequency (MHz)", "yLabel": "level", "xRange": [98, 122], "yRange": [0, 1.1], "points": [{"x": 100, "y": 1, "label": "wanted fRF = 100", "color": "#2563eb", "size": 7}, {"x": 110.7, "y": 0.6, "label": "LO = 110.7", "color": "#16a34a", "size": 7}, {"x": 121.4, "y": 0.8, "label": "image = 121.4 (= fRF + 2·fIF)", "color": "#dc2626", "size": 7}]}
```

Two defences, both before the mixer:

- **RF preselector filter** — a band-pass at the front end that passes
  $f_{\mathrm{RF}}$ but attenuates the image $2f_{\mathrm{IF}}$ away.
- **Higher IF** — pushes the image *further* from the wanted signal, so the
  preselector has an easier job. (This fights the conflicting wish for a *low* IF
  where selectivity between adjacent channels is easiest — hence many receivers
  use **two** conversions: a high first IF for image rejection, a low second IF
  for selectivity.)

Choosing the IF is therefore a balance: **image rejection vs adjacent-channel
selectivity**. That trade defines superheterodyne design.

**Next:** test what you've learned.
