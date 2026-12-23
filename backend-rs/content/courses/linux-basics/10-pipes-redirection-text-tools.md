# Pipes, redirection & text tools

This is where the Unix philosophy pays off: small tools, joined together.

## Streams: stdin, stdout, stderr

Every program has three streams — input (0), normal output (1), and errors (2).
You can **redirect** them to files:

```bash
echo "hello" > out.txt      # stdout INTO out.txt (overwrite)
echo "again" >> out.txt     # APPEND to out.txt
sort < names.txt            # feed a file in as stdin
make 2> errors.log          # send only errors to a file
make > build.log 2>&1       # send output AND errors to one file
```

## The pipe `|`

A **pipe** sends one command's stdout into the next command's stdin:

```mermaid
flowchart LR
  A[cat access.log] -->|stdout| B[grep 404] -->|stdout| C[wc -l]
```

```bash
cat access.log | grep " 404 " | wc -l    # how many 404s?
```

## The essential text tools

```bash
grep "ERROR" app.log              # lines matching a pattern
grep -ri "todo" src/              # recursive, case-insensitive
wc -l app.log                     # count lines
sort names.txt | uniq -c          # sort, then count duplicates
cut -d: -f1 /etc/passwd           # field 1, ':'-delimited
sed 's/foo/bar/g' in.txt          # stream edit: replace foo with bar
awk '{print $1, $4}' access.log   # print columns 1 and 4
```

A real one-liner — the top 5 IPs hitting your server:

```bash
awk '{print $1}' access.log | sort | uniq -c | sort -rn | head -5
```

> Each tool does one thing; the **pipe** is the glue that turns them into a
> data-processing pipeline.

**Next:** installing software, networking and connecting to remote machines.
