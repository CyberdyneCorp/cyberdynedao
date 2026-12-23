# What is an antenna?

An **antenna** is a **transducer** between guided waves and free space: it converts
the currents and voltages travelling on a transmission line into **electromagnetic
waves** radiating through space (transmit), and vice-versa (receive). Without it,
the energy your transmitter generates would never leave the wire.

**The physics in one idea:** radiation comes from **accelerating charges**. A
steady DC current doesn't radiate; a **time-varying** current (especially where it
changes direction, like the ends of a wire) launches EM waves. So an antenna is
shaped to make currents oscillate over a structure comparable in size to the
**wavelength** λ = c/f — which is why antenna size scales with wavelength (a
half-wave dipole at 100 MHz is 1.5 m; at 6 GHz it's 2.5 cm).

**Reciprocity** is a beautiful and practical theorem: an antenna's properties
(pattern, gain, impedance) are **identical** whether it transmits or receives. So
you can analyze whichever is easier, and a good transmit antenna is an equally good
receive antenna. (This is why we draw one radiation pattern and use it both ways.)

**Near field vs far field.** Close to the antenna (the **reactive near field**) the
fields are complex and store energy; what we usually care about is the **far field**
(the **Fraunhofer region**), beyond roughly `2D²/λ` (D = antenna size), where the
wave looks like a clean outgoing spherical wave, the pattern shape is fixed, and
power falls off as **1/r²**. Antenna specs (gain, pattern) are far-field quantities.

```
  transmission line          antenna           free space
  ───────────────────►   [ oscillating ]   ~~~~~► EM wave (far field, ∝ 1/r)
   guided wave             current
```

**Key intuition for the whole track:** an antenna doesn't *amplify* — it **shapes
and directs** the energy it's given. A "high-gain" antenna isn't louder overall;
it **concentrates** radiation into a narrower beam (more in one direction, less in
others), exactly like a flashlight reflector focuses the same bulb. Everything that
follows — patterns, directivity, arrays, beamforming — is about **controlling where
the energy goes** and understanding **how it propagates** once it leaves. We start
by quantifying the radiation pattern.
