# Discrete-math workhorses in pure Python — no libraries.

# 1) GCD by Euclid's algorithm
a = 1071
b = 462
while b != 0:
    rem = a % b
    a = b
    b = rem
print("gcd(1071, 462) =", a, "  (expect 21)")

# 2) FAST modular exponentiation: 7^128 mod 13  (the heart of RSA)
base = 7
exponent = 128
modulus = 13
result = 1
base = base % modulus
while exponent > 0:
    if exponent % 2 == 1:
        result = (result * base) % modulus
    exponent = exponent // 2
    base = (base * base) % modulus
print("7^128 mod 13 =", result)

# 3) PRIMES up to 50 by trial division
primes = []
for num in range(2, 51):
    isprime = True
    d = 2
    while d * d <= num:
        if num % d == 0:
            isprime = False
        d = d + 1
    if isprime:
        primes.append(num)
print("primes up to 50:", primes)

# 4) FIBONACCI iteratively (the 10th number)
prev = 0
cur = 1
for k in range(9):
    nxt = prev + cur
    prev = cur
    cur = nxt
print("10th Fibonacci number =", cur)

# Try it:
#   - Change a, b in the gcd; Euclid stays fast even for enormous numbers.
#   - Modular exponentiation never builds the giant 7^128 — it stays mod 13 throughout.
