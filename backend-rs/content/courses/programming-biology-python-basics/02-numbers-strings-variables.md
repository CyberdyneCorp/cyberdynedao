
# Numbers, strings & variables

A **variable** is a name bound to an object. Assignment uses `=`:

```python
gc_count = 12        # int
seq_length = 40      # int
gc_fraction = gc_count / seq_length   # float -> 0.3
species = "E. coli"  # str
```

Python has `int` (unbounded precision), `float` (64-bit IEEE 754), and `bool`.
True division `/` always yields a float; `//` is floor division and `%` is the
remainder — handy for reading frames, since codon position is `i % 3`.

**Strings are immutable sequences of characters.** Index from `0`, slice with
`start:stop`:

```python
dna = "ATGCGTAA"
dna[0]      # 'A'
dna[0:3]    # 'ATG'  (the start codon)
dna[-1]     # 'A'    (last base)
len(dna)    # 8
dna.count("G")        # 2
dna.replace("T", "U") # 'AUGCGUAA' (transcription)
```

GC content — a core sequence statistic correlated with melting temperature — is
just arithmetic on counts:

```python
gc = (dna.count("G") + dna.count("C")) / len(dna)
```

GC fraction is bounded in $[0, 1]$ and the duplex melting temperature rises
roughly linearly with it over typical ranges:

```plot
{"title": "Approx. melting temperature vs GC fraction", "xLabel": "GC fraction", "yLabel": "Tm (°C)", "xRange": [0, 1], "yRange": [40, 100], "grid": true, "functions": [{"expr": "64.9 + 41*(x - 0.1645)", "label": "Tm estimate", "color": "#2563eb"}]}
```

**Next:** grouping many sequences with lists, tuples and dicts.
