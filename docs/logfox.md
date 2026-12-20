Through skulk it's the `log` command — point it at any log file:

```sh
skulk log app.log                    # whole file, colorized by level
skulk log app.log --grep ERROR       # only lines containing ERROR
skulk log app.log --follow           # poll for new lines (tail -f in pure Vixen)
skulk log app.log --stamp --follow   # prefix each line with the read time
```

Details worth knowing:

- **Colors are level-based**: `ERROR`/`FATAL`/`FAIL` red, `WARN` yellow, `INFO` green, `DEBUG` cyan — applied only when output is a terminal (override with `--color` / `--no-color`)
- **`--follow`** polls the file a few times a second, truncation-aware (handles logrotate), no inotify needed

**The natural combo with your supervisor** — Excubitor appends each service's stdout/stderr to `<state_dir>/logs/<name>.log`, so:

```sh
skulk log ~/.excubitor/logs/web.log --follow          # watch your web service live
skulk log ~/.excubitor/logs/worker.log --grep ERROR   # just the failures
```

A handy pair of terminals while developing: one running `skulk supervise`, another `skulk log ~/.excubitor/logs/web.log --stamp --follow`.
