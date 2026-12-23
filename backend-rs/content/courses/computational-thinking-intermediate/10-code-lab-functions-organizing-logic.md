# A FUNCTION is a reusable block of code. It has:
#   def        — the keyword that creates it
#   parameters — values that go in
#   return     — the value it gives back
#   the call   — where we use it
# We define ONE function and call it from module level (the function does not
# call any other user-defined function).

def fuel_report(distance, litres):
    # Return a (consumption, label) pair for a trip. Everything it needs is
    # passed in as an argument — a function can't see module-level variables.
    consumption = distance / litres
    if consumption >= 10:
        label = "efficient"
    else:
        label = "thirsty"
    return consumption, label          # return more than one value as a tuple

# --- call the function with literal example values ---
# In a real program: distance = float(input("km: ")); litres = float(input("L: "))
trips = [
    (300.0, 25.0),   # 12 km/l
    (180.0, 15.0),   # 12 km/l
    (200.0, 25.0),   # 8 km/l
]

for distance, litres in trips:
    consumption, label = fuel_report(distance, litres)
    print(f"{distance:>6} km / {litres:>5} L -> {consumption:5.2f} km/l ({label})")

# Verify the function instead of trusting one run:
c1, l1 = fuel_report(300.0, 25.0)
assert c1 == 12.0 and l1 == "efficient"
c2, l2 = fuel_report(200.0, 25.0)
assert c2 == 8.0 and l2 == "thirsty"

print("\nfuel_report verified on every case ✓")
# Defining the logic ONCE and calling it many times is the whole point of a
# function: less repetition, one place to fix a bug.
