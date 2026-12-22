# Vixen

```
  /\_/\
 ( o.o )
  >   <
```

**Vixen** is a small, friendly scripting language — named after the Latin word
for a female fox. It is designed to be **easy to learn** and **easy to use**,
with first-class support for **shell scripting**, so it can replace Bash for
your automation scripts.

```vix
#!/usr/bin/env vixen
# a complete backup script
let src = args[0]
let out = src.trim("/") + "-" + date("%Y%m%d") + ".tar.gz"

let r = run("tar -czf " + out + " " + src)
if r.code != 0 {
    eprint("backup failed: " + r.err)
    exit(r.code)
}
print("created " + out)
```

## Why Vixen

- **Easy to learn** — a handful of concepts: variables, functions, lists, maps,
  loops. If you know any language, you know Vixen in ten minutes.
- **Built for the shell** — `run("cmd")` captures output and exit codes,
  `exec("cmd")` streams them, and shell pipelines are one `|` away:
  `run("ps") | run("grep fox")`. A `#!/usr/bin/env vixen` shebang makes any
  script executable.
- **Helpful when you slip** — errors come with a fox and a hint:
  `~^._.^~  did you mean 'name'?`
- **Truly independent** — the interpreter is self-contained: the Rust
  microkernel (`rust/`) builds with just the Rust toolchain, and the C
  reference (`vixen.c`) builds with just a C compiler. No Python, no Node,
  no runtime libraries, no package manager.

## Quick start

Build it with the Rust toolchain (`cargo`). The build embeds `vixen.vix`
— the interpreter written in Vixen — into the binary as its boot ROM:

```sh
make
```

The C reference implementation is also kept: `make vixen-c` (any C compiler,
nothing else needed).

Run it:

```sh
./vixen examples/hello.vix          # run a script (on vixen.vix, the Vixen-written interpreter)
./vixen examples/hello.vix Foxy     # script arguments land in `args`
./vixen --native examples/hello.vix # same script on the built-in fast interpreter
./vixen -e 'print(1 + 2)'           # one-liners
./vixen                             # interactive shell 
make test                           # run the test suite (Rust; VIXEN_C=1 for C)
```

Install it on your `PATH` and every `.vix` script with a shebang becomes a
command:

```sh
chmod +x backup.vix
./backup.vix folder
```

Variables and printing — no semicolons needed:

```vix
let name = "fox"
let n = 42
print("the " + name + " counts to " + str(n))
```

Lists and maps, with negative indexing and handy methods:

```vix
let kits = ["ate", "two"]
kits.push("kits")
kits[0]              # "ate"
kits[-1]             # "kits"

let fox = {name: "Vixen", legs: 4, tail: "fluffy"}
fox.legs             # 4
fox.cries = "yips!"
```

Loops over ranges, lists, strings and maps:

```vix
for i in 1..4 { print(i) }          # 1, 2, 3
for k, v in fox { print(k, v) }     # key, value pairs
for c in "fox" { print(c) }         # characters
```

Functions, including closures:

```vix
fn add(a, b) { return a + b }
fn multiplier(n) { return fn (x) { return x * n } }
let triple = multiplier(3)
triple(14)                           # 42
```

Shell superpowers:

```vix
let r = run("ls -la")        # {code: 0, out: "...", err: "...", ok: true}
if not r.ok { eprint(r.err) }

exec("make build")           # streams output, returns the exit code
run("ps") | run("grep fox")  # real pipelines — stdin is wired up for you
cd("/tmp")
env("HOME")                  # read the environment
setenv("EDITOR", "vixen")
```

And when something goes wrong, Vixen doesn't just complain — it helps:

```text
vixen: backup.vix:5: undefined variable 'nmae' (declare it with: let nmae = ...)
~^._.^~  did you mean 'name'?
```

## Documentation

- [docs/REFERENCE.md](docs/REFERENCE.md) — the full language documentation
- [examples/](examples/) — runnable scripter
- [tests/all.vix](tests/all.vix) — the executable test suite

## Vixen is written in Vixen

Since 0.3, the language itself lives in **`vixen.vix`** — a complete Vixen
interpreter (lexer, parser, evaluator) written in pure Vixen. Scripts run on
it **by default**: the compiled binary is the boot ROM that gets it running,
and the fox hints ("did you mean...") live in `vixen.vix` too.

```sh
vixen script.vix                 # default: the self-hosted interpreter
vixen vixen.vix script.vix       # explicit — and it can run itself, one layer deeper
vixen --native script.vix        # the built-in fast interpreter, when you want speed
```

The full test suite passes on the self-hosted interpreter and on two stacked
copies of it. Every piece of the language — syntax, semantics, modules, pipes,
interpolation — is defined in `vixen.vix`; and since 0.4 the standard library
is `stdlib.vix`, also in Vixen. The microkernel that boots them (and the fast
path behind `--native`) is implemented in Rust (`rust/`) with a C reference
(`vixen.c`).

## Independence roadmap

Vixen's goal is a self-contained binary — no other language needed at
runtime, whether built from Rust (`rust/`) or C (`vixen.c`). The path:

1. **Interpreter in Vixen** [x] — `vixen.vix` defines the whole language; the
   microkernel (Rust, with a C reference) is only the boot ROM that runs it.
2. **Executables from pure Vixen** [x] — `forge.vix` writes ELF64 headers and
   x86-64 machine code byte by byte and produces a standalone Linux binary.
   No assembler, no linker, no compiler toolchain:

   ```sh
   vixen forge.vix hello "forged by vixen"
   ./hello
   ```

3. **Microkernel runtime** [x] — the microkernel is now implemented in Rust
   (`rust/`, the primary build) with a C reference (`vixen.c`): the VM plus
   `$`-primitives at the syscall boundary (files, processes, time, bytes).
   The whole standard library is **`stdlib.vix`** — the string functions, the
   sorting, the searching, all written in Vixen — and it runs as a prelude on
   the kernel, so scripts, the REPL and the interpreter all inherit it. The
   `$`-primitives are unreachable from scripts: the interpreter filters them
   out of every script's globals, and its lexer refuses `$` outright.
4. **Self-compilation** [] — the compiler exists: **`compile.vix`**, written in
   pure Vixen, turns Vixen source into a standalone Linux x86-64 executable —
   ELF headers and machine code bytes emitted directly, through the same
   emitter `forge.vix` uses. No assembler, no linker, no other language:

   ```sh
   vixen compile.vix program.vix program
   ./program
   ```

   Version 2 compiles the tagged-value core of the language: integers,
   strings, bools and nil, list literals with `push`/index/`in`, full
   arithmetic and comparisons, `and`/`or`/`not`, `if`/`else`, `while` and
   `for x, i in list` with `break`/`continue`, functions with recursion,
   `print`/`eprint`, `exit`, file I/O (`read`, `write_file`, `chmod`) and
   the program's own `args` — its own test suite runs the compiled results.
   The road ahead is maps and dot access, then the milestone that ends the
   story: `compile.vix` compiling `vixen.vix`, and Vixen building Vixen.

## Project layout

```
rust/              the microkernel: VM + $-primitives at the syscall boundary, in Rust (primary build)
vixen.c            the C reference implementation of the same microkernel
vixen.vix          the Vixen interpreter, written in Vixen
stdlib.vix         the standard library, written in Vixen (runs on the kernel)
compile.vix        the Vixen compiler: source -> native x86-64, in pure Vixen
elf.vix            the shared emitter: byte builders + ELF64 layout
forge.vix          forges standalone ELF64 executables from pure Vixen
examples/          runnable example scripts
tests/             test suite (tests/compiled/ exercises the compiler)
docs/REFERENCE.md  language reference
```

## Packages

Since 0.5, Vixen ships with its own package manager: **`vulpix.vix`**, written in
Vixen like everything else. It is deliberately small — a package is a git repo
of `.vix` files, and a project's dependencies are exactly the imports it
already has. No manifest to keep in sync, no registry to sign up for.

    vixen vulpix.vix build main.vix -o main   # compile a project (with caching)
    vixen vulpix.vix cache                    # clear the build cache

Dependencies are written as GitHub shorthand with an optional ref:

    pixelvulp/fox-args@v1.2      # https://github.com/pixelvulp/fox-args at v1.2

and imported like any other Vixen file:

    import "fox_modules/foolib/lib.vix" as lib

### What it does

  * **Reads the import graph** — `scan_imports` walks your `.vix` sources and
    builds the dependency graph from the `import` lines themselves. Comments
    and strings are ignored. Circular imports are caught, and the error names
    the full cycle.
  * **Hashes content, not timestamps** — the build cache is keyed by a hash of
    every file in the graph. Change a file and the cache key changes; change it
    back and the old build is a cache hit again. Nothing to clean up by hand.
  * **Builds and caches** — `vulpix build` compiles the project through
    `compile.vix`, and a second build of unchanged sources is a cache hit.
  * **Parses JSON, self-hosted** — package metadata and lock-style data are
    handled by `json_parse` / `json_dump`, all written in Vixen.

### What it is not

  * **Vixen only.** The package manager tracks `.vix` files and their imports.
    It does not vendor data files, templates, or binaries, and it will not
    install system packages or native libraries — that is not its job.
  * **No central registry.** A package is a git repository. "Publishing" is
    pushing a repo; "finding" is a link in a README.
  * **No separate manifest.** The imports *are* the manifest. A package's
    dependencies are what its source imports — nothing more, nothing less.

The independence promise stands: the interpreter needs no package manager to
run. `vulpix.vix` is an optional tool, written in Vixen, for projects that want
one.

## Status

Vixen is a v0.5 language: small, solid, and complete for scripting work.
It has string interpolation (`"hi {name}"`), pipes
(`run("ps") | run("grep fox")`), modules (`import "tools.vix" as tools`),
and it is self-hosted: the interpreter and the standard library are written
in Vixen itself — and there is a compiler, `compile.vix`, also in Vixen,
that turns the tagged-value core of the language (numbers, strings, lists,
loops, functions, file I/O) into native machine code. Roadmap ideas: maps
and dot access in the compiler, richer module metadata, pipeline sugar for
lists.

## License

MIT — see [LICENSE](LICENSE).
