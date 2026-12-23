# Loops: for and while

A **loop** repeats a block of statements many times instead of copying it. The
two you'll use constantly:

**`for`** — when you know *how many* times to repeat (iterate over a range or a
list):

```python
for i in range(1, 6):
    print(i)
# prints 1 2 3 4 5  — range(1, 6) stops BEFORE 6
```

**`while`** — repeat *as long as* a condition stays true:

```python
password = ""
while password != "python":
    password = input("Enter the password: ")   # read-along
print("Access granted")
```

A loop has three moving parts: an **initial value**, a **condition** to keep
going, and an **update** that moves toward the condition becoming false.

```mermaid
flowchart TB
  S["Start"] --> I["i = 1"]
  I --> Q{"i <= 5?"}
  Q -- yes --> B["print i; i = i + 1"]
  B --> Q
  Q -- no --> E["End"]
```

**The infinite-loop trap.** If a `while` condition can *never* become false, the
program never stops:

```python
i = 1
while i <= 5:
    print(i)
    # forgot i = i + 1  → i stays 1 forever → infinite loop!
```

Always make sure something inside the loop moves you toward the exit. A `for`
over a `range` updates the counter for you, which is why it's the safer choice
when the count is known.

A loop that *accumulates* (you'll build one next) makes a value grow with each
pass. Summing `1 + 2 + ... + n` produces the running total `n * (n + 1) / 2` —
notice it curves upward (grows faster than the input) rather than rising in a
straight line:

```plot
{"title": "Cumulative sum 1..n grows as n*(n+1)/2", "xLabel": "n (iterations)", "yLabel": "running total", "xRange": [0, 20], "yRange": [0, 220], "functions": [{"expr": "x*(x+1)/2", "label": "sum 1..n", "color": "#16a34a"}]}
```
