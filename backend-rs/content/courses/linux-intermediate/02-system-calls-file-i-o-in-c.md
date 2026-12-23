# System calls & file I/O in C

Under every high-level "open a file" is a handful of system calls operating on
**file descriptors** — small integers the kernel hands back to refer to an open
file, socket or pipe. By convention 0 = stdin, 1 = stdout, 2 = stderr.

## open / read / write / close

```c
#include <fcntl.h>
#include <unistd.h>

int fd = open("file.txt", O_RDWR | O_CREAT | O_TRUNC, 0644);
if (fd < 0) { perror("open"); return 1; }

char buf[256];
ssize_t n = read(fd, buf, sizeof(buf));   // returns bytes read, 0 at EOF
write(fd, "hello\n", 6);                  // returns bytes written

close(fd);
```

`open` returns the lowest free descriptor (or -1 on error, with the reason in
`errno`). The mode `0644` is the permission bits you met in Basics.

### Common open flags

```text
O_RDONLY  O_WRONLY  O_RDWR        access mode (pick one)
O_CREAT   create if missing       O_EXCL  fail if it already exists
O_TRUNC   truncate to empty       O_APPEND  always write at the end
O_NONBLOCK  don't block on I/O     O_CLOEXEC  close on exec()
```

## Moving within a file

```c
off_t pos = lseek(fd, 0, SEEK_END);   // size of the file
lseek(fd, 0, SEEK_SET);               // back to the start
```

## Inspecting a file

```c
#include <sys/stat.h>
struct stat st;
fstat(fd, &st);
printf("size = %ld bytes\n", (long) st.st_size);
```

> Because **everything is a file**, these same four calls — `open`, `read`,
> `write`, `close` — also drive pipes, sockets and device files. Learn them once.

**Next:** creating processes with fork and exec.
