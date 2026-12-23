# Processes: fork, exec & signals

## fork() — clone the current process

`fork()` creates a near-identical **child** process. It returns **twice**: `0`
in the child, the child's PID in the parent.

```c
#include <unistd.h>
#include <sys/wait.h>

pid_t pid = fork();
if (pid == 0) {
    // child
    printf("child here, my pid is %d\n", getpid());
} else {
    // parent
    int status;
    waitpid(pid, &status, 0);   // reap the child, avoid a zombie
    printf("child finished\n");
}
```

## exec() — become a different program

`exec*` replaces the current process image with a new program — same PID, brand
new code. The classic pattern is **fork then exec**: the shell forks, and the
child execs the command you typed.

```c
char *args[] = {"ls", "-l", NULL};
execvp("ls", args);          // on success, never returns
perror("execvp");            // only reached if exec failed
```

```mermaid
flowchart LR
  P[shell] -->|fork| C[child copy]
  C -->|execvp ls| L[ls runs]
  P -->|waitpid| W[waits for exit]
  L --> W
```

## Signals — asynchronous notifications

Signals interrupt a process to tell it something happened (`SIGINT` from
`Ctrl-C`, `SIGTERM` from `kill`, `SIGCHLD` when a child exits).

```c
#include <signal.h>

void on_sigint(int sig) { /* clean up, then exit */ }

struct sigaction sa = {0};
sa.sa_handler = on_sigint;
sigemptyset(&sa.sa_mask);
sa.sa_flags = SA_RESTART;
sigaction(SIGINT, &sa, NULL);   // install the handler
```

`SIGKILL` (9) and `SIGSTOP` cannot be caught or ignored — that's why `kill -9`
always works.

**Next:** handling many connections at once with I/O multiplexing.
