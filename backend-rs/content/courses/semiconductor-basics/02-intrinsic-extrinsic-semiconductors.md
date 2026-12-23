# Intrinsic & extrinsic semiconductors

Pure silicon is a poor conductor: at 300 K its **intrinsic carrier
concentration** is only

$$n_i \approx 1.0\times 10^{10}\ \text{cm}^{-3},$$

against ~$5\times 10^{22}$ atoms/cm^3. The art of device physics is changing that
by 10+ orders of magnitude -- on purpose, locally -- by **doping**.

## Doping: adding the right impurity

Replace a few silicon atoms with neighbours from group V or group III:

| Dopant | Group | Adds | Makes | Majority carrier |
|--------|-------|------|-------|------------------|
| Phosphorus, Arsenic | V (5 valence e) | spare electrons (donors) | **n-type** | electrons |
| Boron, Gallium | III (3 valence e) | spare holes (acceptors) | **p-type** | holes |

A donor density $N_D$ gives (at room temperature, fully ionised)
$n \approx N_D$ free electrons; an acceptor density $N_A$ gives $p \approx N_A$
holes. Doping levels of $10^{15}$ to $10^{20}$ cm^{-3} set everything from a
lightly-doped drift region to an ohmic contact.

## The law of mass action

Electrons and holes are always linked. In thermal equilibrium their product is
fixed by the material and temperature, not by the doping:

$$n\,p = n_i^2.$$

So doping n-type ($n \uparrow$) drives holes *down* ($p = n_i^2/n$), and vice
versa. The doped (boosted) carrier is the **majority**; the suppressed one is the
**minority** -- and minority carriers, scarce as they are, run diodes and
transistors. Slide the doping and watch the two populations trade off:

```plot
{"title": "Mass action n*p = ni^2 (log10 carriers vs log10 doping)", "xLabel": "log10 donor doping Nd (cm^-3)", "yLabel": "log10 carrier density (cm^-3)", "xRange": [12, 20], "yRange": [0, 21], "grid": true, "functions": [{"expr": "x", "label": "electrons n ~ Nd", "color": "#2563eb"}, {"expr": "20 - x", "label": "holes p = ni^2/n", "color": "#dc2626"}]}
```

(Using $n_i \approx 10^{10}$, so $\log_{10} n_i^2 = 20$; the two lines cross at
$\log_{10} N_D = 10$, i.e. intrinsic.)

## The Fermi level

The **Fermi level** $E_F$ is the energy at which a state has a 50% chance of being
filled. In intrinsic material it sits near mid-gap. Doping **moves** it:

- n-type: $E_F$ rises **toward the conduction band**,
- p-type: $E_F$ falls **toward the valence band**.

$$n = n_i\,e^{(E_F - E_i)/kT}, \qquad p = n_i\,e^{(E_i - E_F)/kT}.$$

That shift of $E_F$ is the lever every junction pulls -- when two materials with
different $E_F$ touch, charge flows until the levels line up, building the
**built-in field** that makes diodes and transistors work.

## Real-world hook

Doping is **lithographically patterned** (ion implantation, Advanced course) so a
single wafer holds billions of precisely-doped n and p regions -- the source,
drain, well, and channel of every transistor.

```matlab
ni = 1e10; Nd = 1e17;
n = Nd;                    % majority electrons (n-type)
p = ni^2 / Nd;             % minority holes -> ~1e3 cm^-3
```

```python
ni, Nd = 1e10, 1e17
n = Nd                     # majority electrons (n-type)
p = ni**2 / Nd             # minority holes -> ~1e3 cm^-3
```

**Next:** how those carriers actually move -- transport.
