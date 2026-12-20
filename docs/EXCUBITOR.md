Full lifecycle through skulk (`skulk supervise ...` → Excubitor):

**1. Write the config** — `excubitor.conf.vix` in your project directory (`skulk supervise init` writes an example). It's plain Vixen, evaluated on load:

```vix
let services = {
    web: {
        cmd: "python3 -m http.server 8080",   # must stay in the foreground
        cwd: "/srv/www",            # optional
        env: {PORT: "8081"},        # optional
        autostart: true,            # default true: picked up by bare `start`/`daemon`
        restarts: 5,                # crashes in a row before it gives up
        backoff: 1,                 # first restart delay (s), doubles up to backoff_max (30)
        grace: 5,                   # SIGTERM → SIGKILL wait on stop
    },
    worker: {
        cmd: "vixen worker.vix",
        autostart: false,           # start manually: skulk supervise start worker
    },
}

let poll = 0.5                  # liveness check interval (default 1s)
let state_dir = ".excubitor"    # pids, state, logs live here
```

**2. Run it** — two halves: the CLI and the watch loop.

```sh
skulk supervise start             # start every autostart service (or name them)
skulk supervise daemon            # background the watch loop — auto-restarts crashes
# or: skulk supervise             # watch in the foreground (Ctrl-C stops watching,
#                                 #  NOT the services)
```

**3. Steer it:**

```sh
skulk supervise status            # what's up, uptime, restart counts
skulk supervise log web 50        # tail a service log (also: skulk log ~/.excubitor/logs/web.log --follow)
skulk supervise restart web       # stop then start
skulk supervise stop worker       # SIGTERM to the process group, then SIGKILL after grace
skulk supervise stop              # stop everything
skulk supervise halt              # stop every service AND the daemon
```

**Three gotchas:**
1. `cmd` must stay **foreground** — anything that daemonizes itself exits immediately and looks like a crash-loop
2. A `status` showing `daemon: not running` means services are up but **nothing restarts them** if they die
3. Ctrl-C on a foreground `supervise` stops the watching, not the services — use `stop`/`halt` to actually bring things down

Requires the restored Vixen (pixelvulp/vixen#1) merged and rebuilt, since Excubitor dispatches through the same interpreter.
