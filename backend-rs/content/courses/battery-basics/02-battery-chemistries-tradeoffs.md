# Battery chemistries & tradeoffs

The electrode and electrolyte materials are the **chemistry**, and they decide
everything: voltage, energy density, cost, safety, and lifetime. There is no
"best" battery - only the right tradeoff for the job.

| Chemistry | Cell V | Energy density | Strengths | Weaknesses | Typical use |
|-----------|--------|----------------|-----------|------------|-------------|
| **Lead-acid** | 2.0 | low | cheap, robust, high surge current | heavy, short cycle life | car starter, UPS |
| **NiMH** | 1.2 | medium | safe, tolerant of abuse | self-discharge, memory-ish | hybrids, AA cells |
| **Li-ion (NMC/LCO)** | 3.7 | high | best energy density, light | costlier, thermal-runaway risk | phones, laptops, EVs |
| **LiFePO4 (LFP)** | 3.2 | medium-high | very safe, long cycle life, cheap | lower energy density | stationary storage, EVs, tools |

## Reading an energy-vs-power map (the Ragone idea)

Designers plot **energy density** (how much you can store, Wh/kg) against
**power density** (how fast you can deliver it, W/kg). Chemistries occupy
different corners - and a **supercapacitor** sits at the extreme high-power, low-
energy end. Slide the discharge time to see the energy-power tradeoff a single
device faces:

```plot
{"title": "Energy vs power tradeoff (a Ragone-style curve, slide stored energy)", "xLabel": "specific power (W/kg)", "yLabel": "specific energy (Wh/kg)", "xRange": [10, 3000], "yRange": [0, 260], "grid": true, "controls": [{"name": "Emax", "range": [100, 250], "value": 200, "label": "max specific energy (Wh/kg)"}], "functions": [{"expr": "Emax/(1 + x/300)", "label": "deliver faster -> usable energy drops"}]}
```

## The Li-ion family alone is a spectrum

- **LCO** (cobalt) - highest energy, used in phones; least safe.
- **NMC / NCA** - the EV workhorses; high energy, good power.
- **LFP** (LiFePO4) - flatter, safer, longer-lived; now dominant in stationary
  storage and many EVs.
- **LTO** (titanate) - very long life and fast charge, lower energy.

```matlab
% Energy stored in a 5 kg pack at different specific energies
mass = 5;                        % kg
specE = [35, 80, 150, 250];      % Wh/kg: lead-acid, NiMH, LFP, NMC
Etot = mass .* specE;            % Wh
```

```python
mass = 5                          # kg
specE = [35, 80, 150, 250]        # Wh/kg: lead-acid, NiMH, LFP, NMC
Etot = [mass*e for e in specE]    # Wh
```

> **Practical insight:** for a phone you maximise Wh/kg (NMC/LCO); for a home
> battery you maximise safety and cycle life at low cost (LFP); for engine
> cranking you maximise surge power (lead-acid). The application picks the
> chemistry.

**Next:** how a real cell behaves as you draw current.
