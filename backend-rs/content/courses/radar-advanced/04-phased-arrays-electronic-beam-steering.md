# Phased arrays & electronic beam steering

A **phased array** replaces a single dish with many small radiating elements whose
relative **phases** are controlled electronically. Adding a progressive phase shift
across the elements tilts the combined wavefront, steering the beam **without
moving the antenna** — in microseconds.

For elements spaced $d$ apart, a phase increment $\Delta\phi$ between adjacent
elements steers the main beam to

$$\sin\theta = \frac{\lambda\,\Delta\phi}{2\pi d}.$$

Electronic steering enables agile multifunction radar: interleave search and track,
revisit threats instantly, and form **multiple simultaneous beams**. Modern systems
are **active electronically scanned arrays (AESA)**, with a transmit/receive module
behind every element — graceful degradation, high reliability, and adaptive nulling
of jammers.

Two constraints shape the design. **Grating lobes**: if elements are spaced more
than about $\lambda/2$, the array radiates strong spurious beams (the spatial
analogue of aliasing) — so element spacing must stay near a half wavelength.
**Scan loss**: as the beam steers off broadside, the projected aperture shrinks,
so gain falls and the beam broadens roughly as $1/\cos\theta$, limiting useful
scan to roughly ±60°.

Element-level phase control also enables **digital beamforming** and adaptive
arrays that place pattern nulls on interference directions — the bridge from
hardware steering to the space-time adaptive processing used against clutter and
jamming.

**Next:** keeping a track on a target over time.
