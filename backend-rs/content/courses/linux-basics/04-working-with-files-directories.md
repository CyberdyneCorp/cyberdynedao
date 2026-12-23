# Working with files & directories

A handful of commands cover almost all file work.

## Look at files

```bash
cat notes.txt          # dump the whole file
less big.log           # scroll a big file (q quits, / searches)
head -n 20 app.log     # first 20 lines
tail -n 20 app.log     # last 20 lines
tail -f app.log        # follow — stream new lines live
```

## Create, copy, move, delete

```bash
mkdir -p project/src       # -p makes parent dirs as needed
touch project/src/main.c   # create an empty file (or bump its timestamp)
cp main.c main.bak         # copy
cp -r project backup       # -r copies a directory tree
mv main.bak src/           # move (also how you rename)
mv old.txt new.txt         # rename
rm temp.txt                # delete a file
rm -r build/               # delete a directory tree
```

> **`rm` is permanent** — there is no recycle bin. Double-check before
> `rm -r`, and never run `rm -rf /`.

## Find things

```bash
find . -name "*.log"            # files matching a pattern, recursively
find /var -size +100M           # files larger than 100 MB
find . -mtime -1                # modified in the last day
du -sh *                        # how big is each thing here?
df -h                           # free space per mounted filesystem
```

## Links

A **symbolic link** is a pointer to another path — like a shortcut:

```bash
ln -s /opt/app/current/bin/app /usr/local/bin/app
```

Now running `app` follows the link to the real binary.

**Next:** who can do what — users, ownership and permissions.
