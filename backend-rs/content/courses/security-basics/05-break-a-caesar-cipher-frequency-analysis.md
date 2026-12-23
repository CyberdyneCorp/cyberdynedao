# Crack a Caesar cipher WITHOUT the key — by counting letters.
# English text is ~12.7% 'e' and has lots of spaces; the right shift reveals them.

def caesar(text, k):
    out = ""
    for ch in text:
        if "a" <= ch <= "z":
            out += chr((ord(ch) - ord("a") + k) % 26 + ord("a"))
        elif "A" <= ch <= "Z":
            out += chr((ord(ch) - ord("A") + k) % 26 + ord("A"))
        else:
            out += ch
    return out

intercepted = caesar("the quick brown fox jumps over the lazy dog", 7)
print("intercepted:", intercepted)

# Try all 26 shifts; score each by how many letters land on common English
# letters (e, t, a, o, ...). The real shift scores highest.
best_k, best_score, best_text = 0, -1, ""
for k in range(26):
    candidate = caesar(intercepted, -k)
    score = 0
    for ch in candidate:
        if ch in "etaoinshr":
            score = score + 1
    if score > best_score:
        best_k, best_score, best_text = k, score, candidate

print("recovered shift:", best_k)
print("recovered text :", best_text)
# Lesson: short keys + known language statistics = no security at all.
