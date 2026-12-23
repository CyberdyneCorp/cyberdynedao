# SSB & VSB modulation

DSB-SC sends *both* sidebands, but each is a mirror image of the other — so one
is redundant. **Single-sideband (SSB)** transmits just one, halving the occupied
bandwidth to $B$ (the message bandwidth) and concentrating all power there. It is
the workhorse of long-haul HF voice and amateur radio precisely because it is so
spectrum- and power-efficient.

Two ways to build SSB:

- **Filter method** — generate DSB-SC, then a sharp band-pass filter removes the
  unwanted sideband. Needs a steep filter, hard when the message has energy down
  near DC.
- **Phasing (Hartley) method** — combine two DSB-SC paths in phase quadrature
  ($90°$ shifts of carrier and message) so one sideband cancels.

SSB's weakness is that signals with energy at very low frequencies (video,
sharp edges) have sidebands that crowd the carrier, making the filter
impossible. **Vestigial-sideband (VSB)** is the compromise: pass one full
sideband plus a small *vestige* of the other, using a filter with odd symmetry
about the carrier so the overlapping parts add back to a flat response. VSB is
how analog TV sent its wideband video in a manageable channel:

```plot
{"title": "Sideband content: DSB vs SSB vs VSB (relative occupancy)", "xLabel": "offset from carrier (× B)", "yLabel": "magnitude", "xRange": [-1.5, 1.5], "yRange": [0, 1.2], "functions": [{"expr": "(x > -1)*(x < 0)*1 + (x > 0)*(x < 1)*1", "label": "DSB (both sidebands)", "color": "#94a3b8"}, {"expr": "(x > 0)*(x < 1)*1", "label": "SSB (upper only)", "color": "#2563eb"}, {"expr": "(x > 0)*(x < 1)*1 + (x > -0.25)*(x < 0)*0.5", "label": "VSB (USB + vestige)", "color": "#dc2626"}]}
```

The takeaway: **SSB buys bandwidth and power at the cost of harder hardware**;
VSB trades a little bandwidth back for a realizable filter.

**Next:** modulate the angle instead of the amplitude.
