# A DESK-CHECK ("teste de mesa") is simulating a program by hand, tracking how
# each variable changes step by step. Here we make the program PRINT its own
# trace table so you can compare the machine's steps to your pencil-and-paper
# ones for this loop:
#     soma = 0
#     for i in range(1, 4):
#         soma = soma + i
#     print(soma)

print("Tracing:  soma = 0;  for i in range(1, 4): soma = soma + i")
print()
print(f"{'step':>4} | {'i':>2} | {'soma before':>11} | {'calc':>7} | {'soma after':>10}")
print("-" * 48)

soma = 0
step = 0
trace = []                       # remember each row so we can assert on it
for i in range(1, 4):            # i takes 1, 2, 3
    step = step + 1
    before = soma
    soma = soma + i              # the accumulation
    calc = f"{before}+{i}"
    print(f"{step:>4} | {i:>2} | {before:>11} | {calc:>7} | {soma:>10}")
    trace.append((step, i, before, soma))

print("-" * 48)
print(f"Final result: soma = {soma}")

# The desk-check predicted: step1 -> 1, step2 -> 3, step3 -> 6.
assert trace[0] == (1, 1, 0, 1)
assert trace[1] == (2, 2, 1, 3)
assert trace[2] == (3, 3, 3, 6)
assert soma == 6
print("\nMachine trace matches the hand desk-check ✓")
