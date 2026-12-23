
# IUPAC nomenclature

A systematic name is a recipe for the structure. The IUPAC algorithm:

1. **Find the principal chain** — the longest carbon chain that contains the
   highest-priority functional group (the *principal characteristic group*,
   which becomes the suffix).
2. **Number** to give the lowest locants to that group, then to multiple bonds,
   then to substituents.
3. **Name and locate substituents** as prefixes, in alphabetical order
   (di-, tri- do not count for alphabetizing).
4. **Assemble:** locants-prefixes-parent-unsaturation-suffix, e.g.
   *4-methylpent-3-en-2-ol*.

Priority of the suffix group, high to low: carboxylic acid > ester > amide >
nitrile > aldehyde > ketone > alcohol > amine > alkene/alkyne. Everything below
the chosen principal group is cited as a prefix (e.g. hydroxy-, oxo-, amino-).

Stems encode chain length: meth- (1), eth- (2), prop- (3), but- (4), pent- (5),
hex- (6), and so on. Because the parent stem grows linearly with carbon count,
naming is fully algorithmic:

```plot
{"title": "Parent stem index vs carbon count", "xLabel": "carbons in principal chain", "yLabel": "stem index", "xRange": [1, 10], "yRange": [0, 11], "grid": true, "functions": [{"expr": "x", "label": "meth..dec", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  S["Structure"] --> P["1. Principal chain + top group"]
  P --> N["2. Number for lowest locants"]
  N --> SUB["3. Substituent prefixes A→Z"]
  SUB --> NAME["4. Assemble IUPAC name"]
```

**Next:** how shape and forces between molecules set physical properties.
