# Conditionals: if / elif / else

A **conditional** lets a program choose different paths depending on a
condition. In Python, blocks are defined by **indentation** — the spaces at the
start of a line decide what belongs inside the `if`.

```python
nota = 8.0   # in a real program: float(input("Grade: "))

if nota >= 7:
    print("Pass")
elif nota >= 5:
    print("Retake")
else:
    print("Fail")
```

How it reads:

- **`if`** tests the first condition.
- **`elif`** ("else if") tests another condition *only if* the previous ones
  were false.
- **`else`** runs when none of the conditions above were true.

The branches are checked **top to bottom** and exactly **one** block runs. A
grade of `8.0` matches the first test and prints `Pass`; the `elif`/`else` are
skipped.

```mermaid
flowchart TB
  S["Start"] --> Q1{"nota >= 7?"}
  Q1 -- yes --> P["Pass"]
  Q1 -- no --> Q2{"nota >= 5?"}
  Q2 -- yes --> R["Retake"]
  Q2 -- no --> F["Fail"]
  P --> E["End"]
  R --> E
  F --> E
```

Watch the two classic mistakes: use `==` (not `=`) to compare, and keep your
indentation consistent — Python uses it to know where the block ends, so a
stray space changes the meaning of your program.
