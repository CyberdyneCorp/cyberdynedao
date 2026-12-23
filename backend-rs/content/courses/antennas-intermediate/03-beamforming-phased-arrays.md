# Beamforming & phased arrays

A **phased array** is an array whose element **phases (and amplitudes) are
controlled electronically**, so the beam can be **steered, shaped, and split**
**instantly, with no moving parts**. It's the technology behind modern radar, 5G
base stations, satellite terminals (Starlink), and Wi-Fi beamforming.

**Beam steering** (from the last lab): applying a **progressive phase shift β**
across the elements tilts the wavefront, pointing the main beam to any angle —
changed in **microseconds** by updating phase shifters, vs mechanically rotating a
dish. One array can **track** multiple targets by time-slicing or form **multiple
simultaneous beams**.

**Beam shaping with amplitude taper.** A *uniform* array has the narrowest beam but
relatively high **side lobes** (first side lobe only −13 dB). Tapering the element
**amplitudes** (more in the center, less at the edges — e.g. **Chebyshev, Taylor,
Hamming** weightings) **lowers the side lobes** (crucial for radar to reject
clutter/jamming) at the cost of a **slightly wider main beam** and a bit of gain.
The classic trade-off:

```
uniform:        narrowest beam, highest side lobes (-13 dB)
tapered (e.g.   wider beam, much lower side lobes (-20 to -40 dB)
 Chebyshev):    -> reject interference / clutter at the cost of resolution
```

**Key practical issues:**

- **Grating lobes** — keep element spacing **≤ λ/2** (especially when steering far
  off broadside, the effective spacing grows), or duplicate main lobes appear and
  waste power / cause ambiguity.
- **Scan loss** — steering far off broadside reduces the effective aperture
  (projected area shrinks as cosθ), so gain drops and the beam widens at wide scan
  angles.
- **Calibration** — every element's phase/amplitude must be accurate; real arrays
  need careful calibration, and element/feed errors raise side lobes.

**Analog vs digital beamforming:**

- **Analog** — phase shifters in RF; one beam (or a few), cheap, low power.
- **Digital** — each element has its own transceiver/ADC, so you form **many beams
  in software** and do advanced processing (**MIMO**, null-steering). Powerful but
  power-hungry; **hybrid** beamforming (analog sub-arrays + digital combining) is the
  5G mmWave compromise.

**Adaptive / smart beamforming** goes further: the array **measures the
environment** and adapts weights to **maximize signal** toward the user and place
**nulls toward interferers** (null-steering / MVDR/MUSIC) — the basis of smart
antennas (advanced course). The big idea: a phased array turns the antenna pattern
into a **software-controlled, real-time variable** — point it, shape it, null
interference, track users — which is exactly why 5G and modern radar are built on
arrays. Next: what the channel does to the beam once it leaves.
