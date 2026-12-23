# Algorithms: input → processing → output

An **algorithm** is a *finite* sequence of steps that solves a problem. You can
write it in plain language, in pseudocode, as a flowchart, or directly in
Python — the steps are the same; only the notation changes.

Almost every program follows the **IPO** shape: **Input → Processing →
Output**.

```mermaid
flowchart TB
  A["1. Input: data the algorithm receives"] --> B["2. Processing: calculations, decisions, repetitions"]
  B --> C["3. Output: result shown to the user"]
```

**A worked example in plain language — average fuel use**

- **Problem:** find a car's average consumption in km/l.
- **Input:** total distance travelled and litres of fuel used.
- **Processing:** `average = distance / litres`.
- **Output:** show `average` in km/l.

The same steps written in Python (read-along — `input()` is shown here for
realism; you'll run a no-input version in the next lab):

```python
distance = float(input("Distance in km: "))
litres = float(input("Fuel in litres: "))

average = distance / litres

print(f"Average consumption: {average:.2f} km/l")
```

Notice the three blocks line up exactly with IPO. When you face a new problem,
**name the inputs, find the processing formula, and state the output first** —
then writing the code is almost mechanical. That habit is the backbone of every
program in this track.

Many processing formulas are simple and **linear** — the output grows in direct
proportion to the input. For an electricity bill at, say, R$ 2 per kWh, the cost
is just `2 * quantity`, a straight line through the origin:

```plot
{"title": "A linear formula: cost = price per kWh * quantity", "xLabel": "quantity (kWh)", "yLabel": "cost (R$)", "xRange": [0, 200], "yRange": [0, 400], "functions": [{"expr": "2*x", "label": "cost = 2 * kWh", "color": "#2563eb"}]}
```

You'll compute exactly this bill in the Advanced course. Recognising the *shape*
of the processing — linear, stepwise (a decision), repeated (a loop) — is part
of thinking algorithmically before you write a line of code.
