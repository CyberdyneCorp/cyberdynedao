# Applications & the throughline

You have walked from a single covalent bond to a billion-transistor chip. This
final lesson ties the physics to the devices that run the modern world, and to the
one idea that connects them all.

## One junction, a whole industry

Almost everything in this track is the **PN junction and the MOS structure**, used
in different ways:

| Device | Built from | Powers |
|--------|-----------|--------|
| Diode / rectifier | one PN junction | every power supply |
| BJT | two junctions, thin base | analog, RF, references |
| MOSFET / CMOS | MOS capacitor + channel | all digital, most analog |
| Power MOSFET / IGBT / SiC / GaN | thick drift + gate | EVs, grid, chargers, motors |
| LED / laser diode | direct-gap junction | lighting, displays, fiber, lidar |
| Photodiode / solar cell / image sensor | reverse junction + light | cameras, comms, photovoltaics |
| Memory cell (DRAM/Flash) | capacitor / floating gate | all storage |

```mermaid
flowchart TB
  PHYS["bands, doping, carriers, junctions"] --> DIODE["diodes"]
  PHYS --> BJT["BJTs"]
  PHYS --> MOS["MOSFETs / CMOS"]
  PHYS --> OPTO["optoelectronics"]
  MOS --> LOGIC["CPUs, GPUs, memory"]
  MOS --> POWER["power conversion (with SiC/GaN)"]
  OPTO --> LIGHT["lighting, displays, solar, sensors"]
```

## Worked theme: where the physics shows up in a phone

A single smartphone is this whole track at once:

- **CMOS logic** (the SoC) -- billions of scaled FinFET/GAA MOSFETs, every one a
  threshold-voltage and leakage trade-off (Advanced lessons 1 and 6).
- **Power management** -- buck converters using fast switching MOSFETs/GaN, junction
  capacitances and gate charge setting efficiency (Intermediate lesson 4).
- **Camera** -- a CMOS image sensor: millions of reverse-biased photodiodes
  (Intermediate lesson 6, Basics lesson 6).
- **Display** -- OLED/LED emission set by the bandgap (Basics lesson 1).
- **Radio (5G/Wi-Fi)** -- GaN and SiGe RF transistors chosen for $f_T$ (Intermediate
  lesson 4).
- **Battery charger brick** -- a GaN switch (Advanced lesson 2).

## The throughline

Charge in a periodic crystal forms **bands**; **doping** moves the Fermi level and
sets the carrier populations; carriers move by **drift and diffusion**, appear and
vanish by **generation and recombination**, all bookkept by the **continuity
equation**; joining n and p builds a **junction** with a built-in field; bias that
junction (or gate a channel) and you get **diodes, transistors, and light-emitters**;
**scale** them and the same physics gives both Moore's law and the leakage that
fights it; **build** them with litho/implant/oxide/etch; **model** them in SPICE; and
**keep** them alive against hot carriers, electromigration, and ESD.

The materials and dimensions change every few years. The physics -- bands, carriers,
junctions, and fields -- does not. Master it once and every new device, from a
GaN charger to a quantum dot to a 2D-material transistor, is a variation on a theme
you already know.

## Where to go next

Build the **circuits** around these devices (the Electronics track), the **signals**
they process, and the **control** loops they close. Device physics is the floor the
whole electronic world stands on.
