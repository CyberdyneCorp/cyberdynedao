# How Python runs your code

When you run a `.py` file, Python compiles it to **bytecode** and a virtual
machine executes that, line by line, producing your output:

```mermaid
flowchart LR
  S([source.py]) --> C[Compile to bytecode]
  C --> V[Python VM executes]
  V --> O([Output])
```

Statements run top to bottom. Indentation (4 spaces) groups a block:

```python
for n in [1, 2, 3]:
    print(n * n)        # 1, 4, 9

total = 0
for k in range(1, 6):
    total += k          # 1+2+3+4+5
print("total =", total) # total = 15
```

A **comprehension** builds a list in one expressive line:

```python
squares = [k * k for k in range(1, 6)]
print("sum of squares =", sum(squares))   # 55
```

> Tip: open the **code** lesson next and run a script yourself.
