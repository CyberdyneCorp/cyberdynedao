# Radiation pattern, beamwidth, directivity & gain

The **radiation pattern** is the antenna's signature: how radiated power varies
with **direction**. Plotted (often in polar form) it shows a **main lobe** (the
beam), **side lobes**, and **nulls** (directions of (near-)zero radiation).

**Beamwidth** measures how focused the main lobe is:

- **HPBW (Half-Power Beamwidth)** — the angular width between the points where power
  drops to **half** its peak (**−3 dB**). The headline "how narrow is the beam"
  number.
- **FNBW** — first-null beamwidth (between the nulls bounding the main lobe).

**Directivity (D)** quantifies focusing: how much more power the antenna radiates in
its best direction than an **isotropic** radiator (a hypothetical point that
radiates equally everywhere) would, for the **same total power**:

$$ D = \frac{4\pi \cdot U_{\max}}{P_{\text{rad}}} = \frac{4\pi}{\Omega_A} $$

where Ω_A is the **beam solid angle**. Narrower beam → smaller Ω_A → **higher
directivity**. A handy estimate for a pencil beam: `D ≈ 41253 / (HPBW_E · HPBW_H)`
(beamwidths in degrees). Directivity is **dimensionless**; in dB it's **dBi**
("dB relative to isotropic").

**Gain (G)** is directivity **including losses**: `G = e · D`, where **e** is the
**radiation efficiency** (fraction of input power actually radiated, not lost to
conductor/dielectric heating). Gain is what a link budget uses. So:

```
Directivity  = pure focusing (ideal, lossless)
Gain         = focusing × efficiency  (what you actually get)  → dBi
```

Two reference units you'll see: **dBi** (vs isotropic) and **dBd** (vs a half-wave
dipole); `dBi = dBd + 2.15` (a dipole has 2.15 dBi gain).

**The conservation principle:** an antenna can't create energy, so **higher gain
means a narrower beam** — you buy directivity in one direction by giving it up
elsewhere. A satellite dish (huge gain, pencil beam) must be aimed precisely; a
phone antenna (low gain, near-omnidirectional) works in any orientation but reaches
less far. Choosing the pattern/gain is a fundamental antenna design trade-off.

You'll compute directivity and HPBW from a pattern next — and the relationship
"narrower beam ⇒ higher directivity" is the thread running through arrays and
beamforming later.
