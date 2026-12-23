# Control flow: if, for & while

Real programs make **decisions** and **repeat** work. Python uses
**indentation** (4 spaces) to mark a block and a colon `:` to open it.

## if / elif / else

Branches are tested top to bottom; the first true one runs.

```python
score = 82
if score >= 90:
    grade = "A"
elif score >= 80:
    grade = "B"
else:
    grade = "C"
print(grade)   # B
```

```mermaid
flowchart TD
  A{score at least 90} -->|yes| B[grade A]
  A -->|no| C{score at least 80}
  C -->|yes| D[grade B]
  C -->|no| E[grade C]
```

## for — repeat over a sequence

```python
for n in [1, 2, 3]:
    print(n * n)        # 1, 4, 9

for i in range(3):       # 0, 1, 2
    print(i)
```

## while — repeat until the condition is false

```python
total = 0
while total < 10:
    total += 3           # 3, 6, 9, 12 -> stops
```

```mermaid
flowchart TD
  S([start]) --> C{condition true}
  C -->|yes| B[run loop body]
  B --> C
  C -->|no| E([exit loop])
```

## break and continue

Inside any loop:

- **`break`** leaves the loop immediately.
- **`continue`** skips the rest of this pass and jumps to the next one.

```python
for n in range(1, 8):
    if n == 5:
        break            # stop entirely at 5
    if n % 2 == 0:
        continue         # skip even numbers
    print(n)             # prints 1, 3
```

```mermaid
flowchart TD
  N[next item] --> Q{break?}
  Q -->|yes| X([leave loop])
  Q -->|no| S{continue?}
  S -->|yes| N
  S -->|no| B[run body]
  B --> N
```

> Reach for **for** when you know what you're iterating over, **while** when
> you loop until something changes.
