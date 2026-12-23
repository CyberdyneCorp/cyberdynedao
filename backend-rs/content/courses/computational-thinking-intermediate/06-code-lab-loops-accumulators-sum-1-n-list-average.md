# An ACCUMULATOR is a variable you build up inside a loop: start at a neutral
# value, then update it each pass. The two most common are a running SUM and a
# COUNT (which together give an average).

# --- 1. Sum 1 + 2 + ... + n with a for loop ---
n = 5
total = 0                      # accumulator starts at 0
for i in range(1, n + 1):      # 1, 2, 3, 4, 5
    total = total + i          # add each value
print(f"Sum 1..{n} = {total}")
assert total == 15             # 1+2+3+4+5

# Cross-check with the closed-form formula n*(n+1)//2:
assert total == n * (n + 1) // 2

# --- 2. Average of a list of grades ---
grades = [8.0, 7.5, 9.0, 6.5]
running = 0.0                  # sum accumulator
count = 0                      # count accumulator
for g in grades:
    running = running + g
    count = count + 1
average = running / count
print(f"Grades: {grades}")
print(f"Average = {average:.2f}")
assert count == len(grades)
assert average == sum(grades) / len(grades)   # builtins agree

# --- 3. A while loop with a guard against division by zero ---
values = [10.0, 20.0, 30.0]
acc = 0.0
idx = 0
while idx < len(values):       # condition moves toward false as idx grows
    acc = acc + values[idx]
    idx = idx + 1              # the UPDATE that avoids an infinite loop
print(f"While-sum = {acc}")
assert acc == 60.0
print("\nAll accumulator checks passed ✓")
