# A toy Bitcoin Script evaluator. Edit and press Run.
# Bitcoin Script is a STACK machine: numbers are pushed; opcodes pop
# operands and push results. A script "succeeds" if it ends with a single
# truthy value on the stack.

script = ["2", "3", "OP_ADD", "5", "OP_EQUALVERIFY", "1"]

stack = []
for token in script:
    if token == "OP_ADD":
        b = stack.pop(); a = stack.pop(); stack.append(a + b)
    elif token == "OP_DUP":
        stack.append(stack[-1])
    elif token == "OP_EQUALVERIFY":
        b = stack.pop(); a = stack.pop()
        if a != b:
            raise ValueError("EQUALVERIFY failed - script invalid")
    else:
        stack.append(int(token))     # a number literal: push it
    print(f"after {token:14} -> {stack}")

ok = len(stack) == 1 and stack[-1] != 0
print("script valid:", ok)

# Try it yourself:
#   1. Change the final "1" to "0" — the script ends "false" (invalid).
#   2. Make EQUALVERIFY fail (e.g. "2 3 OP_ADD 6 OP_EQUALVERIFY 1") and watch
#      the error — that's how an invalid spend is rejected.
