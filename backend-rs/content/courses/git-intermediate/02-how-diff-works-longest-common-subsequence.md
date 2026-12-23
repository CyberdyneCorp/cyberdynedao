# Git's diff finds what changed by computing the LONGEST COMMON SUBSEQUENCE
# (LCS) of the two versions' lines — the unchanged backbone. Everything not on
# it is an add or a delete. Here it is in pure Python (no libraries).

old = ["import os", "def greet():", "    print('hi')", "greet()"]
new = ["import os", "import sys", "def greet():", "    print('hello')", "greet()"]

def lcs_table(a, b):
    n, m = len(a), len(b)
    dp = [[0] * (m + 1) for _ in range(n + 1)]
    for i in range(n - 1, -1, -1):
        for j in range(m - 1, -1, -1):
            if a[i] == b[j]:
                dp[i][j] = 1 + dp[i + 1][j + 1]
            else:
                dp[i][j] = max(dp[i + 1][j], dp[i][j + 1])
    return dp

dp = lcs_table(old, new)
i, j = 0, 0
print("diff (old -> new):")
while i < len(old) and j < len(new):
    if old[i] == new[j]:
        print("  ", old[i])          # unchanged (on the LCS)
        i += 1; j += 1
    elif dp[i + 1][j] >= dp[i][j + 1]:
        print("- ", old[i]); i += 1   # removed
    else:
        print("+ ", new[j]); j += 1   # added
while i < len(old):
    print("- ", old[i]); i += 1
while j < len(new):
    print("+ ", new[j]); j += 1
