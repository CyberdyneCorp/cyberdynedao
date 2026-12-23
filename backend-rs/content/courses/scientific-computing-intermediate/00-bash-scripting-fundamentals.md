# Bash scripting fundamentals

A **script** is a file of shell commands run as a unit — the bridge from typing
commands to automating them. Start every script with a **shebang** naming the
interpreter, and make it executable:

```bash
#!/usr/bin/env bash
set -euo pipefail        # fail fast: error, undefined var, pipe error
echo "Processing $1"     # $1 is the first argument
```

`set -euo pipefail` is the single most important habit: without it a script
keeps running after a failed command and can silently corrupt results.

Variables, conditionals and loops:

```bash
SAMPLES="A B C"
for s in $SAMPLES; do
    if [[ -f "reads_$s.fq" ]]; then
        echo "Aligning $s"
        bwa mem ref.fa "reads_$s.fq" > "aln_$s.sam"
    fi
done
```

Always **quote** variables (`"$s"`) so spaces in filenames don't split into
multiple arguments — a notorious source of bugs. Each command sets an **exit
status**: `0` means success, non-zero means failure, available as `$?` and used
by `if` and `&&`/`||`.

```mermaid
flowchart TB
    A["#!/usr/bin/env bash"] --> B["set -euo pipefail"]
    B --> C[read inputs / args]
    C --> D{loop over samples}
    D --> E[run tool]
    E --> F[write outputs]
```

**Next:** isolating dependencies with environments.
