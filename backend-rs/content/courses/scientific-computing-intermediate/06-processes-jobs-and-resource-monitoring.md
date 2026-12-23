# Processes, jobs and resource monitoring

Every running program is a **process** with a numeric PID. Long analyses must be
launched, watched, and sometimes stopped — without monitoring you cannot tell if
a job is working or thrashing.

```bash
ps aux | grep bwa     # find a process and its PID
top      # or htop     live view of CPU/memory per process
kill 1234             # ask process 1234 to stop (SIGTERM)
kill -9 1234          # force it (SIGKILL) as a last resort
```

Control jobs from the shell itself:

```bash
long_job.sh &         # run in the background
jobs                  # list background jobs
fg %1                 # bring job 1 to the foreground
nohup long_job.sh &   # keep running after you log out
```

Watch resources so you size jobs correctly: `free -h` (memory), `df -h` (disk),
`du -sh dir/` (a directory's size). Memory matters most in bioinformatics — a
genome assembler can need hundreds of GB; exceeding RAM triggers the kernel's
**OOM killer**. Runtime usually grows with input size, often super-linearly for
alignment and assembly:

```plot
{"title": "Job runtime vs input size", "xLabel": "input size (GB)", "yLabel": "runtime (hours)", "xRange": [0, 10], "yRange": [0, 8], "grid": true, "functions": [{"expr": "0.05*x^2", "label": "O(n^2) alignment", "color": "#2563eb"}, {"expr": "0.3*x", "label": "O(n) streaming", "color": "#16a34a"}]}
```

**Next:** scheduling and automating work.
