# Your first complete program, following Input → Processing → Output.
# In a real program you'd read the inputs from the user. Here we ASSIGN literal
# values so the lab runs without input():
#   distance = float(input("Distance in km: "))   # the real-program version
#   litres   = float(input("Litres used: "))
# Press Run.

# --- 1. Input (literal example values) ---
distance = 300.0   # km
litres = 25.0      # litres

# --- 2. Processing ---
average = distance / litres        # km per litre

# --- 3. Output ---
print("Distance:", distance, "km")
print("Fuel used:", litres, "litres")
print(f"Average consumption: {average:.2f} km/l")

# A desk-check (we'll formalise this later): 300 / 25 = 12, and 180 / 15 = 12.
assert average == 12.0, "300 / 25 should be 12 km/l"

# Try a second car to prove the logic, not just one lucky number:
average2 = 180.0 / 15.0
assert average2 == 12.0
print(f"Second car: {average2:.2f} km/l")

print("Both cars computed correctly ✓")
# Experiment: change distance to 450 and re-run — what consumption do you get?
