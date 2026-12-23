# A toy Proof-of-Work miner. Edit and press Run.
# It searches for a nonce so the block "hash" starts with N zeros —
# exactly what Bitcoin miners do, just with a tiny stand-in hash.

def toy_hash(s):
    # A tiny teaching hash (NOT secure!). Real Bitcoin uses SHA-256.
    h = 2166136261
    for ch in s:
        h = ((h ^ ord(ch)) * 16777619) % (2 ** 32)
    return format(h, "08x")

block = "Alice -> Bob: 1 coin | prev: 0000abc"
zeros = 4                      # the difficulty: more zeros = more work
target = "0" * zeros

nonce = 0
digest = toy_hash(f"{block}{nonce}")
while not digest.startswith(target):
    nonce += 1
    digest = toy_hash(f"{block}{nonce}")

print(f"difficulty: {zeros} leading zeros")
print(f"nonce found: {nonce}")
print(f"block hash:  {digest}")

# Try it yourself:
#   1. Raise zeros to 5 and re-run — notice how much longer it takes.
#   2. Change one character of `block` and watch the nonce change completely.
