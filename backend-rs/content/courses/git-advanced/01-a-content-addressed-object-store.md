# Model Git's core idea: store objects BY A HASH OF THEIR CONTENT.
# (Git uses SHA-1/256; that lib isn't in the sandbox, so we use a simple toy
#  hash — the PRINCIPLE is identical: same content => same id => stored once.)

store = {}                      # the object database: id -> content

def put(store, content):
    # A small polynomial rolling hash -> hex id (illustrative; git uses SHA).
    h = 0
    for ch in content:
        h = (h * 31 + ord(ch)) % (2 ** 32)
    oid = format(h, "08x")
    store[oid] = content        # writing the same content twice is a no-op
    return oid

# Two files with identical content...
id1 = put(store, "print('hello')\n")
id2 = put(store, "print('hello')\n")
id3 = put(store, "print('world')\n")

print("file1 id:", id1)
print("file2 id:", id2, "(same content -> SAME id)")
print("file3 id:", id3, "(different content -> different id)")
print("dedup works:", id1 == id2)
print("objects actually stored:", len(store))   # 2, not 3
# A commit just stores the id of a 'tree' that maps names -> these blob ids.
print("retrieve id1:", store[id1].strip())
