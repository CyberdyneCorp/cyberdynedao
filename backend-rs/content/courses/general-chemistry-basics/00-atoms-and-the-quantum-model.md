
# Atoms and the quantum model

All matter is built from **atoms**: a tiny, dense **nucleus** of positively
charged **protons** and neutral **neutrons**, surrounded by **electrons**. The
number of protons is the **atomic number** $Z$ and defines the element; protons
plus neutrons give the **mass number** $A$. Atoms of one element with different
neutron counts are **isotopes** (e.g. $^{12}$C and $^{14}$C).

Electrons do not orbit like planets. The **quantum model** describes them by
**orbitals** — regions of space where an electron is likely to be found,
governed by four quantum numbers $(n, \ell, m_\ell, m_s)$. The principal number
$n$ sets the shell and energy; $\ell$ sets the subshell shape (s, p, d, f).

The energy of a hydrogen level falls off as $1/n^2$:

$$E_n = -\frac{13.6\ \text{eV}}{n^2}$$

so levels crowd together as $n$ grows — the basis of atomic spectra.

```plot
{"title": "Hydrogen energy levels E_n = -13.6/n^2", "xLabel": "principal quantum number n", "yLabel": "energy (eV)", "xRange": [1, 6], "yRange": [-15, 1], "grid": true, "functions": [{"expr": "-13.6/(x*x)", "label": "E_n", "color": "#2563eb"}]}
```

Electrons fill orbitals following the **Aufbau** order, the **Pauli exclusion
principle** (two electrons per orbital, opposite spin) and **Hund's rule**. This
electron configuration drives everything chemical.

**Next:** how the periodic table organises these configurations.
