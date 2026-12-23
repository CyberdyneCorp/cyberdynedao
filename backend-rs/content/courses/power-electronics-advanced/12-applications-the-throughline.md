# Applications & the throughline

Power electronics is the quiet enabler of the electrified, efficient world:

- **Electric vehicles** - traction inverter (SiC), DC-DC for the 12 V system,
  the on-board charger, and fast DC chargers are all power electronics; they set
  range, charge time, and cost.
- **Renewables & grid** - solar/wind inverters turn DC and variable AC into
  grid-quality AC; HVDC links and grid-forming inverters increasingly run the
  grid itself.
- **Data centers** - cascaded conversions (AC->DC->DC) feed the CPUs/GPUs;
  every efficiency point saved is megawatts and millions.
- **Consumer** - phone/laptop chargers (GaN flyback/LLC), LED drivers, class-D
  audio, and every appliance with a motor.
- **Industry** - VFDs on pumps, fans, and conveyors are the biggest single
  energy-saving technology deployed.

```mermaid
flowchart LR
  SRC["source: grid / battery / PV"] --> CONV["convert: rectify / DC-DC / invert"]
  CONV --> CTRL["control duty/frequency (feedback)"]
  CTRL --> LOAD["load: CPU / motor / grid"]
  CONV --> THERM["manage heat + EMI"]
```

## The throughline

Every converter in this track is the same idea: **switch** a device fully on and
off (low loss), **store and filter** energy with inductors, capacitors, and
transformers, **control the duty cycle or frequency** with a feedback loop to set
the output, and **manage the heat and EMI** that the switching creates. Buck,
boost, flyback, LLC, inverter - they differ in topology, but that recipe, and the
relentless pursuit of efficiency, is the whole field. And whether you prototype
in MATLAB or Python, the models and the math are identical; only the syntax
changes.

**Next:** the final check.
