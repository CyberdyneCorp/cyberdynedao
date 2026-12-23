# Two classical ciphers, from scratch. Press Run, then change the message/key.
# (Educational only — these are trivially breakable; never use them for real.)

# --- Caesar cipher: shift each letter by k positions ---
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

msg = "Attack at dawn"
enc = caesar(msg, 3)
print("Caesar  plain :", msg)
print("Caesar  cipher:", enc)
print("Caesar  back  :", caesar(enc, -3))   # decrypt = shift the other way

# --- XOR cipher: combine each byte with a repeating key (⊕ = exclusive or) ---
def xor_cipher(text, key):
    out = []
    for i in range(len(text)):
        out.append(ord(text[i]) ^ ord(key[i % len(key)]))
    return out

secret = xor_cipher("hello", "k")          # list of XORed codepoints
back = "".join(chr(c ^ ord("k")) for c in secret)
print("XOR     cipher:", secret)
print("XOR     back  :", back)
# Key insight: XOR is its own inverse — applying the same key twice restores the text.
