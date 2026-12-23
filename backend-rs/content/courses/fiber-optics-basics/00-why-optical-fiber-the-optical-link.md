# Why optical fiber & the optical link

Every long-distance call, streamed video and cloud request travels — for most of
its journey — as **pulses of light inside a glass fiber**. Optical fiber won
because it offers what copper cannot:

- **Enormous bandwidth.** The optical carrier sits near $200\,$THz, so even a
  tiny fractional bandwidth is *terabits per second* on one fiber.
- **Low loss.** Good fiber attenuates only $\approx 0.2\,$dB/km — light travels
  tens of kilometres before needing a boost. Coaxial cable loses that much in
  metres.
- **Immunity & size.** Glass is an insulator: no electromagnetic interference, no
  crosstalk, no ground loops, and a hair-thin fiber replaces a thick cable.

Every fiber link, from a 2 m datacenter patch to a transoceanic cable, is the
same three blocks: a **transmitter** turns electrical bits into light, the
**fiber** carries that light, and a **receiver** turns it back into bits.

```mermaid
flowchart LR
  DATA["data in (bits)"] --> TX["transmitter\n(laser/LED + driver)"]
  TX -->|optical power| FIBER["optical fiber\n(attenuation + dispersion)"]
  FIBER --> RX["receiver\n(photodiode + amplifier)"]
  RX --> OUT["data out (bits)"]
```

Two impairments dominate the rest of this course: the fiber **attenuates** the
signal (it gets weaker) and **disperses** it (pulses spread and blur). Manage
those two and you have a working link.

**Next:** how the glass traps the light in the first place.
