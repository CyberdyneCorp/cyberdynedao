# A problem-solving methodology

Good code is born from clear reasoning, not from typing fast. Use this
repeatable five-step recipe on any exam-style or real problem:

1. **Read the statement and underline the inputs.** What data are you given?
   (e.g. *minimum salary*, *kilowatts*, *distance*, *litres*.)
2. **Find the formula or rule.** What turns the inputs into the answer?
   (e.g. `consumption = distance / litres`.)
3. **Define the variables.** Pick clear names for inputs, intermediate values
   and the output (`distance`, `litres`, `consumption`).
4. **Desk-check with simple numbers.** Trace it by hand with easy values
   (300 / 25 = 12) to catch logic errors before any code exists.
5. **Only then, write the code.** With the reasoning settled, coding is almost
   mechanical.

```mermaid
flowchart TB
  A["1. Read & underline inputs"] --> B["2. Find the formula"]
  B --> C["3. Define the variables"]
  C --> D["4. Desk-check with simple numbers"]
  D --> E["5. Write the code"]
```

A handy **universal template** that mirrors the IPO model:

```python
# 1. Input
a = float(input("First value: "))
b = float(input("Second value: "))

# 2. Processing
result = a + b

# 3. Output
print(f"Result: {result:.2f}")
```

Skipping steps 1–4 is the most common reason beginners get stuck: they write
code for a problem they haven't fully understood. Reason first; the keyboard can
wait.
