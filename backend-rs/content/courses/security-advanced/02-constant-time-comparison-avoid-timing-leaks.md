# A naive equality check leaks information through TIMING: it returns early
# on the first mismatch, so an attacker measuring response time learns how many
# leading bytes were correct — and can recover a secret byte-by-byte.

def naive_equal(a, b):
    if len(a) != len(b):
        return False
    for i in range(len(a)):
        if a[i] != b[i]:
            return False        # early return — timing depends on the data!
    return True

def constant_time_equal(a, b):
    # Always scan the whole input; accumulate differences with XOR.
    if len(a) != len(b):
        return False
    diff = 0
    for i in range(len(a)):
        diff = diff | (ord(a[i]) ^ ord(b[i]))   # 0 only if every byte matched
    return diff == 0

secret = "s3cr3t-token"
print("naive,    correct:", naive_equal(secret, "s3cr3t-token"))
print("naive,    wrong  :", naive_equal(secret, "x3cr3t-token"))
print("const-time correct:", constant_time_equal(secret, "s3cr3t-token"))
print("const-time wrong  :", constant_time_equal(secret, "xxxxxx-xxxxx"))
# Both give the right answer; only the constant-time version takes the SAME time
# regardless of WHERE the mismatch is. Use it for tokens, MACs, and passwords.
