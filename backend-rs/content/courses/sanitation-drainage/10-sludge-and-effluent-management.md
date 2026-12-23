# Sludge and effluent management

Treating sewage does not make pollutants vanish - it **concentrates** them
into two output streams that must themselves be managed: the **treated
effluent** (the clarified liquid returned to the environment) and the
**sludge** (the solids removed along the way, called lodo in Brazil).

**Sludge** is the harder problem: it leaves the process as a thin slurry
(often 1 to 3% solids) that is bulky, odorous, and biologically active. The
standard processing train reduces its volume and stabilizes it:

- **Thickening** - concentrate the solids (gravity thickener or flotation),
  cutting volume before anything else.
- **Digestion/stabilization** - **anaerobic** or **aerobic** digestion (or
  lime/alkaline stabilization) reduces volatile solids, destroys pathogens,
  and cuts odor. Anaerobic digestion also yields **biogas** (methane) that can
  power the plant.
- **Dewatering** - centrifuges, belt/plate filter presses, or drying beds
  remove water to produce a spadable **cake** (15 to 30% solids).
- **Final disposal** - sanitary landfill, or beneficial reuse as agricultural
  **biosolids** where stabilization meets standards (in Brazil, CONAMA 375).

The **effluent** side is about meeting the discharge permit for the receiving
water: residual BOD, suspended solids, nutrients, coliforms, pH. Where the
receiving body is sensitive, an extra **disinfection** or **polishing** step
is added, or the effluent is reused (irrigation, industrial cooling).

```mermaid
graph TD
    ETE["Treatment process"] --> EFF["Effluent stream"]
    ETE --> RAW["Raw sludge stream"]
    EFF --> DISC["Discharge or reuse"]
    RAW --> THK["Thickening"]
    THK --> DIG["Digestion and stabilization"]
    DIG --> DEW["Dewatering to cake"]
    DEW --> DISP["Landfill or biosolids reuse"]
```

**Worked example - dewatering shrinks the volume.** A plant produces sludge at
1.5% solids and dewaters it to a 25% cake. How much does the volume shrink,
for the same mass of dry solids?

```text
Volume is inversely proportional to solids concentration (same dry mass, water ~ constant density):

  V.cake / V.slurry = Cs.slurry / Cs.cake = 1.5% / 25% = 0.06

So the cake is about 6% of the original slurry volume - a ~94% reduction.

If the slurry stream is 50 m3/day:
  Cake volume = 0.06 * 50 = 3 m3/day to haul away.
```

Remember: sanitation moves and concentrates pollution - the plant is only
finished when both streams are dealt with. Thicken, stabilize, and dewater the
sludge; meet the permit (or reuse it) for the effluent.
