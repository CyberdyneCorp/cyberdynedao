# How two people agree on a shared secret over a public channel —
# without ever sending the secret. Uses modular exponentiation: pow(base, exp, mod).
# (Tiny numbers for clarity; real DH uses 2048+ bit primes.)

p = 23      # public prime modulus
g = 5       # public generator

# Private keys (never shared):
a_private = 6      # Alice
b_private = 15     # Bob

# Public keys (shared openly) = g^private mod p
a_public = pow(g, a_private, p)
b_public = pow(g, b_private, p)
print("Alice sends:", a_public)
print("Bob sends  :", b_public)

# Each raises the OTHER's public key to their own private key:
alice_shared = pow(b_public, a_private, p)
bob_shared = pow(a_public, b_private, p)
print("Alice computes secret:", alice_shared)
print("Bob   computes secret:", bob_shared)
print("secrets match:", alice_shared == bob_shared)

# An eavesdropper sees p, g, a_public, b_public — but recovering the secret
# requires the discrete log (find 'a' from g^a mod p), which is hard for big p.
print("eavesdropper would need to solve g^a mod p =", a_public, "for a")
