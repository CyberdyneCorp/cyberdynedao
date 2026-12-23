
# Associativity and external references

**Associativity** is the live link between related documents: a drawing updates
when its part changes; an assembly updates when a component changes; an
**in-context** feature updates when the geometry it references moves. This keeps
a project consistent without manual re-syncing.

The flip side is the **external reference** — a dependency from one document on
another. References form a directed graph; a change ripples through it. Useful,
but uncontrolled in-context references create fragile webs and **circular
dependencies** (A drives B drives A), which break regeneration.

```mermaid
flowchart LR
  PART["Part"] -->|"associative"| DRW["Drawing"]
  PART -->|"in assembly"| ASM["Assembly"]
  ASM -->|"in-context ref"| PART2["Mating part"]
  SKEL["Skeleton"] -->|"controls"| PART
  PART2 -.->|"avoid: circular ref"| SKEL
```

Reference depth governs rebuild cost: the more layers a change must propagate
through, the longer a full rebuild takes, roughly linearly with chain length:

```plot
{"title": "Rebuild time vs reference-chain depth", "xLabel": "reference chain depth", "yLabel": "rebuild time (relative)", "xRange": [1, 10], "yRange": [0, 12], "grid": true, "functions": [{"expr": "1 + 1.1*x", "label": "rebuild ~ linear in depth", "color": "#2563eb"}]}
```

```python
# Detect a circular external reference before it breaks the rebuild
graph = {"drawing": ["part"], "part": ["skeleton"], "skeleton": ["part"]}

def has_cycle(g):
    seen, stack = set(), set()
    def dfs(node):
        seen.add(node); stack.add(node)
        for nxt in g.get(node, []):
            if nxt in stack or (nxt not in seen and dfs(nxt)):
                return True
        stack.discard(node); return False
    return any(dfs(n) for n in g if n not in seen)

print(has_cycle(graph))   # True -> circular reference, fix it
```

Best practice: drive shared geometry from a skeleton, keep references shallow and
one-directional, and break in-context links once the design stabilizes.

**Next:** driving geometry with equations and mathematically defined curves.
