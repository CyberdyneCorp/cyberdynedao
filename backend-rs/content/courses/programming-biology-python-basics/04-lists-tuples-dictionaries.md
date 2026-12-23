
# Lists, tuples & dictionaries

Real datasets are collections. Python gives you three workhorses.

A **list** is an ordered, mutable sequence — use it for a set of reads or
samples:

```python
samples = ["WT", "mut1", "mut2"]
samples.append("mut3")
samples[1]            # 'mut1'
samples[1:3]          # ['mut1', 'mut2']
```

A **tuple** is an ordered, *immutable* sequence — good for fixed records like a
genomic coordinate `(chrom, start, end)`:

```python
feature = ("chr1", 10450, 11200)
```

A **dictionary** maps keys to values — ideal for codon tables, counts, or a
gene-to-expression lookup:

```python
counts = {"A": 0, "C": 0, "G": 0, "T": 0}
for base in "ATGCGT":
    counts[base] += 1
# {'A': 1, 'C': 1, 'G': 2, 'T': 2}
```

```mermaid
flowchart TB
  A[Need a collection?] --> B{Order matters?}
  B -->|Yes, will change| C[list]
  B -->|Yes, fixed| D[tuple]
  B -->|No, key-value| E[dict]
```

Dictionaries give average $O(1)$ lookup — counting bases over a whole chromosome
stays fast as the sequence grows, unlike a linear scan per query.

**Next:** making decisions and repeating work with control flow.
