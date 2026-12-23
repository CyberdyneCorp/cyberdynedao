# Sockets & I/O multiplexing

## A TCP server, end to end

A **socket** is a file descriptor for a network connection. A server walks four
calls — `socket`, `bind`, `listen`, `accept`:

```c
#include <sys/socket.h>
#include <netinet/in.h>

int srv = socket(AF_INET, SOCK_STREAM, 0);        // TCP socket
int opt = 1;
setsockopt(srv, SOL_SOCKET, SO_REUSEADDR, &opt, sizeof(opt));

struct sockaddr_in addr = {
    .sin_family = AF_INET,
    .sin_addr.s_addr = INADDR_ANY,
    .sin_port = htons(8080),                       // host->network byte order
};
bind(srv, (struct sockaddr *)&addr, sizeof(addr));
listen(srv, 10);                                   // backlog of 10

int cli = accept(srv, NULL, NULL);                 // blocks for a client
char buf[1024];
recv(cli, buf, sizeof(buf), 0);
send(cli, "ok\n", 3, 0);
close(cli);
```

## Serving many clients: select → poll → epoll

A thread blocked in `recv()` can serve only one client. To watch **many**
descriptors at once, Linux offers three readiness APIs:

| API | Scales to | Notes |
|-----|-----------|-------|
| `select` | a few hundred fds | simple, but rescans a fixed-size set each call |
| `poll` | thousands | array of `pollfd`, no `FD_SETSIZE` limit |
| `epoll` | tens of thousands | O(1) readiness, the basis of high-perf servers |

```c
#include <sys/epoll.h>

int ep = epoll_create1(0);
struct epoll_event ev = { .events = EPOLLIN, .data.fd = srv };
epoll_ctl(ep, EPOLL_CTL_ADD, srv, &ev);

struct epoll_event events[64];
int n = epoll_wait(ep, events, 64, -1);            // -1 = block forever
for (int i = 0; i < n; i++) {
    int fd = events[i].data.fd;                    // this fd is ready
    /* accept() if fd == srv, else recv() */
}
```

`epoll` is why a single Nginx process can hold tens of thousands of connections.

**Next:** crossing into the kernel — your first loadable module.
