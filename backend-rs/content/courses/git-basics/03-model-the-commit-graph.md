# A tiny model of Git's commit DAG — commits point to parents; branches and
# HEAD are just pointers. Press Run, then add a commit and re-run.

# Each commit: id -> (parent_id_or_None, message)
commits = {
    "a1": (None, "Initial commit"),
    "b2": ("a1", "Add greeting"),
    "c3": ("b2", "Add tests"),
}
branches = {"main": "c3"}     # a branch is a pointer to a commit
head = "main"                  # HEAD points to a branch

# (dicts are passed in, so these helpers stay self-contained)
def commit(commits, branches, head, message):
    parent = branches[head]
    new_id = "x" + str(len(commits))      # toy id
    commits[new_id] = (parent, message)
    branches[head] = new_id               # move the branch pointer forward
    return new_id

def history(commits, branches, branch):
    chain = []
    node = branches[branch]
    while node is not None:
        parent, msg = commits[node]
        chain.append((node, msg))
        node = parent
    return chain

print("commit:", commit(commits, branches, head, "Add logging"))
print("\\nhistory of main (newest first):")
for node, msg in history(commits, branches, "main"):
    print(" ", node, "-", msg)
print("\\nmain now points to:", branches["main"], "| HEAD ->", head)
