# Cables, connectors & common-mode chokes

By the time you reach advanced EMC, one lesson dominates real products: **the
cables are the antennas.** A PCB by itself is electrically small and often radiates
poorly; attach a cable and you've bolted on a **highly efficient antenna** tens of
centimetres long. The overwhelming majority of radiated-emissions failures (and many
immunity failures) involve **common-mode current on cables**.

**Why cables radiate.** Any **common-mode voltage** between the PCB ground and the
"outside world" drives a **common-mode current** down the cable, which radiates like
a monopole/dipole. Even **millivolts** of common-mode noise on a 1 m cable can
exceed limits at VHF. The common-mode voltage comes from **ground noise**, imperfect
return paths, and the very SI/PI problems of the other tracks — which is why
**cables expose your internal EMC sins**.

**The control toolkit, at the cable boundary:**

- **Common-mode choke (CMC)** — the workhorse. All conductors of the cable pass
  through one ferrite core; **differential** (wanted) current's fields cancel (it
  passes freely), while **common-mode** current sees a high impedance and is choked.
  A clip-on **ferrite** is a one-turn CMC; a wound CMC gives more impedance. Pick the
  ferrite material for the **offending frequency band**.
- **Filter at the connector** — Y-caps to chassis, pi-filters, filtered connectors —
  shunt common-mode noise to chassis **before** it reaches the cable.
- **Shielded cable, bonded 360°** — the shield carries common-mode current on its
  *outside* and keeps it off the inner conductors — **but only if bonded properly at
  both ends** (the 360° vs pigtail rule). A shield grounded at one end only does
  little for radiated emissions.
- **Reduce the source** — fix the ground noise / return path so there's little
  common-mode voltage to begin with (the real cure).

**The chassis is the reference.** At the system level, the **metal chassis** (not
the PCB ground) is the high-frequency reference that cables and shields bond to;
getting **PCB ground → chassis** bonding right (low inductance, at the I/O area) is
what stops internal noise from driving the cables.

The advanced view: **manage every cable penetration as an EMC port** — choke and/or
filter common-mode current, bond shields 360° to chassis, and above all **minimise
the common-mode voltage** that drives them. Control the cables and you've controlled
most of your radiated emissions; ignore them and no internal fix will save you.
