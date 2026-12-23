# Mixed-signal layout & noise coupling

A beautiful ADC or PLL schematic can be ruined by layout. Fast digital switching
injects current spikes that couple into sensitive analog nodes through shared
**supplies**, the **substrate** and **parasitic capacitance** — turning into
spurs, raised noise floors and degraded ENOB.

Defensive practice:

- **Separate analog and digital domains** — split supplies (AVDD/DVDD) and grounds
  (AGND/DGND), joining at a single star point so digital return current never flows
  under analog circuits.
- **Guard rings and substrate taps** — surround sensitive blocks with grounded
  rings to collect substrate noise; use many well/substrate ties.
- **Decoupling** — local bypass caps right at each supply pin to give switching
  current a short local loop instead of a long noisy one.
- **Differential signalling** — sensitive analog runs differentially so coupled
  noise is common-mode and rejected.
- **Floorplan and clock routing** — keep noisy clocks and digital buses away from
  the converter's reference, VCO and S/H; shield with grounded traces.

```plot
{"title": "Decoupling: supply bounce vs power-supply rejection (PSRR)", "xLabel": "frequency / corner", "yLabel": "noise coupled to analog node", "xRange": [0, 4], "yRange": [0, 1.1], "functions": [{"expr": "1/sqrt(1+(x)^4)", "label": "poor PSRR / weak decoupling", "color": "#dc2626"}, {"expr": "0.15/sqrt(1+(x)^4)", "label": "good decoupling + guarding", "color": "#2563eb"}]}
```

The discipline matters most where it is least visible: a converter's last bit and
a PLL's phase noise are decided as much by grounding and guarding as by the
circuit itself. **Power-supply rejection (PSRR)** and **substrate isolation** are
first-class specs, not afterthoughts.

**Next:** test what you've learned.
