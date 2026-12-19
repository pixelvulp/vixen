# The Vixen Language Reference

*(this sounds like its for a kid because i has a awful memory)*

This is **Vixen**.

Vixen is a computer language.

You type words.

The computer does what you say.

The computer is a fox. The fox looks like this:

```
  /\_/\
 ( o.o )
  >   <
```

The fox is your friend.

The fox never gets tired.

The fox does EXACTLY what you say.

If you say it wrong, the fox does not get mad.

The fox says "here, let me help" — and shows you a hint.

Ready? Let's go. Slowly. One step at a time.

---

## Step 1. Make the fox

First, you build the fox. You do this ONE time.

Open a terminal. Type this:

```sh
make
```

Press Enter. Wait. Beep beep boop. Done!

Now the fox lives in your computer. Its name is `vixen`.

You only do this once. After this, you play.

---

## Step 2. Say hello

Type this:

```vix
print("hello")
```

The fox says:

```
hello
```

You did it! You are programming!

Look closely at the line:

- `print` — this word means "show it to me".
- `("hello")` — the round hugs `()` hold what you want to show.
- `"hello"` — the quotes `" "` mean "this is a message".
- No period at the end. No semicolon. Just the line. The fox likes it simple.

Try it yourself. Make the fox say your name:

```vix
print("I am Mia!")
```

The fox says:

```
I am Mia!
```

---

## Step 3. Run your words

Where do you type the words? Two ways.

**Way 1 — the talking box (REPL).** Type `./vixen` and press Enter.
Now you type one line, the fox answers, you type the next line:

```text
$ ./vixen
>>> print("hi")
hi
```

Type `exit` to stop hugging the fox.

**Way 2 — a file.** Put your words in a file called `me.vix`.
Then type:

```sh
./vixen me.vix
```

The fox reads the whole file. Top to bottom. One line at a time.

The fox always reads **top to bottom**, like you read a book.

---

## Step 4. Boxes (you may hear: "variables")

A box holds a thing.

You put a thing in the box.

You write the name of the box on it.

Like this:

```vix
let name = "fox"
```

Read it slow:

- `let` — "make a NEW box."
- `name` — the name on the box.
- `=` — means "put inside".
- `"fox"` — the thing inside.

Now `name` IS `"fox"`. Try it:

```vix
let name = "fox"
print(name)
```

The fox says:

```
fox
```

No quotes in the `print`! `name` is a box. The fox looks INSIDE the box.
With quotes, `"name"` is just the word *name*. Without quotes, it's the box.

Boxes can hold numbers too:

```vix
let age = 1
print(age)
```

```
1
```

Boxes can change! Take the old thing out. Put a new thing in:

```vix
let snack = "apple"
print(snack)
snack = "banana"
print(snack)
```

```
apple
banana
```

One rule, little one: the FIRST time you make a box, say `let`.
After that, you don't say `let` again.

---

## Step 5. Counting

The fox can count. The fox can do math.

```vix
print(1 + 2)
```

```
3
```

All the math:

- `+` means put together. `1 + 2` is `3`.
- `-` means take away. `5 - 1` is `4`.
- `*` means times. `3 * 4` is `12`.
- `/` means share. `10 / 4` is `2.5`.
- `%` means "what is left over". `10 % 3` is `1` (three threes fit in ten, one left over).

You can put math in a box:

```vix
let apples = 2
let pears = 3
let fruit = apples + pears
print(fruit)
```

```
5
```

---

## Step 6. Gluing words

`+` also glues words together:

```vix
print("good " + "dog")
```

```
good dog
```

Gluing a word and a number? Ask the fox to turn the number into a word first,
with `str`:

```vix
print("I am " + str(1) + " year old")
```

```
I am 1 year old
```

---

## Step 7. Yes and No

Some things are YES. Some things are NO.

In Vixen:

- YES is `true`.
- NO is `false`.

```vix
print(1 == 1)
```

```
true
```

`==` with TWO equals signs means "are these the same?".
One `=` puts in a box. Two `==` asks a question. Don't mix them up!

More questions:

- `1 == 1` — same? YES.
- `1 != 2` — different? YES.
- `3 < 5` — smaller? YES.
- `5 > 3` — bigger? YES.
- `3 > 5` — bigger? NO. `false`.

Big words for questions:

- `and` — BOTH must be yes. `true and true` is `true`.
- `or` — ONE must be yes. `true or false` is `true`.
- `not` — flip it. `not true` is `false`.

---

## Step 8. Choose (you may hear: "if")

Sometimes you do a thing only if something is yes.

```vix
let sun = true
if sun {
    print("go outside!")
}
```

The fox thinks: "is `sun` yes? YES. So I do the thing."

`if` means: **only if**.

The curly braces `{ }` hold the things to do. Only-if-yes things.

And `else` means "or else do this":

```vix
let sunny = false
if sunny {
    print("go outside!")
} else {
    print("stay and read!")
}
```

```
stay and read!
```

The fox picks ONE. Like choosing one toy.

You can ask more questions with `else if`:

```vix
let n = 5
if n > 10 {
    print("big")
} else if n > 3 {
    print("medium")
} else {
    print("small")
}
```

```
medium
```

The fox reads top to bottom. First yes wins. Then it stops asking.

---

## Step 9. Again! Again! (you may hear: "loops")

Babies love doing things again and again. So does the fox.

**`for` — do it for every thing.**

```vix
for i in 1..4 {
    print(i)
}
```

```
1
2
3
```

Read it: "for `i` in 1 up to 4, print `i`".

- `1..4` means 1, 2, 3. It stops BEFORE 4. Foxes stop before the fence.
- `i` is a little box. Each time, the next number hops in.

Do it for every word in a list:

```vix
for toy in ["ball", "duck"] {
    print(toy)
}
```

```
ball
duck
```

**`while` — do it while yes.**

```vix
let n = 3
while n > 0 {
    print(n)
    n = n - 1
}
```

```
3
2
1
```

The fox asks "is n still bigger than 0? yes? do it again". When no, it stops.

Two magic words inside loops:

- `break` — "STOP NOW!" Jump out of the loop.
- `continue` — "skip this one!" Hop to the next turn.

```vix
for i in 1..5 {
    if i == 3 {
        continue
    }
    if i == 5 {
        break
    }
    print(i)
}
```

```
1
2
4
```

---

## Step 10. A line of things (you may hear: "lists")

A list is things in a row. Like ducks in a line.

```vix
let ducks = ["one", "two", "three"]
```

The square hugs `[ ]` make the list.

Each duck has a number. The numbers start at **0**. Computers start counting
at 0. It is a computer thing. You get used to it.

```vix
print(ducks[0])
```

```
one
```

- `ducks[0]` — the FIRST duck.
- `ducks[1]` — the second duck.
- `ducks[-1]` — the LAST duck. Minus means count from the end!

How many ducks? Ask with `len`:

```vix
print(len(ducks))
```

```
3
```

Add a duck at the end — `push`:

```vix
ducks.push("four")
print(ducks)
```

```
["one", "two", "three", "four"]
```

Take the last duck away — `pop`:

```vix
print(ducks.pop())
```

```
four
```

Sort the ducks — `sort`. Flip them — `reverse`:

```vix
let nums = [3, 1, 2]
print(nums.sort())
print(nums.reverse())
```

```
[1, 2, 3]
[3, 2, 1]
```

Is this duck in the line? Ask with `in`:

```vix
print("two" in ducks)
```

```
true
```

---

## Step 11. A book of facts (you may hear: "maps")

A map is a little book. Word on the left. Meaning on the right.

```vix
let fox = {name: "Vixen", legs: 4}
```

The curly braces `{ }` make the book.

Look up a word:

```vix
print(fox.name)
```

```
Vixen
```

Write a NEW word in the book:

```vix
fox.tail = "fluffy"
print(fox)
```

```
{"name": "Vixen", "legs": 4, "tail": "fluffy"}
```

Is this word in the book? Ask with `has`:

```vix
print(has(fox, "legs"))
```

```
true
```

Erase a word with `del`:

```vix
del(fox, "legs")
```

See ALL the words with `keys`. See ALL the meanings with `values`:

```vix
print(keys(fox))
print(values(fox))
```

```
["name", "tail"]
["Vixen", "fluffy"]
```

Read the whole book, word by word:

```vix
for k, v in fox {
    print(k, v)
}
```

```
name Vixen
tail fluffy
```

---

## Step 12. Make your own word (you may hear: "functions")

You know `print`. The fox knows it. You can TEACH the fox new words!

```vix
fn say_hi() {
    print("hi!")
}
```

Read it slow:

- `fn` — "learn a new word!"
- `say_hi` — the new word.
- `()` — hmm, hold that thought, next paragraph.
- `{ }` — what to do when someone says the word.

Now say it:

```vix
say_hi()
```

```
hi!
```

You taught the fox a trick! Say it a hundred times — the fox does it a hundred
times. The fox never gets bored.

**The round hugs hold gifts.** You can hand things to your word:

```vix
fn greet(who) {
    print("hello, " + who + "!")
}

greet("fox")
greet("little one")
```

```
hello, fox!
hello, little one!
```

**Your word can give something back.** `return` means "here, take this":

```vix
fn add(a, b) {
    return a + b
}

let three = add(1, 2)
print(three)
```

```
3
```

Why is this good? You write it ONE time. You use it MANY times.
Less typing. More playing.

---

## Step 13. Fill in the blanks (you may hear: "interpolation")

There is a faster way to put a thing inside words.

Put `{ }` inside the quotes:

```vix
let name = "fox"
print("hello {name}!")
print("{2 + 3} treats")
```

```
hello fox!
5 treats
```

The fox peeks inside the braces, does the math, and slips the answer right in.
Magic!

---

## Step 14. One thing, then another (you may hear: "pipes")

The `|` stick means **"then"**.

```vix
"42" | int()
```

Read it: "take `"42"`... THEN turn it into a number."

Same as `int("42")`. But it reads left to right, like a story:

```vix
[3, 1, 2] | sort() | reverse()
```

"Take the list. THEN sort it. THEN flip it."

```
[3, 2, 1]
```

---

## Step 15. Talk to the whole computer (you may hear: "the shell")

Your computer can do a LOT of things: list your files, copy things, play
sounds. The fox can ask the computer to do them.

`run` runs a command. It waits. It brings back a report:

```vix
let r = run("ls")
print(r.out)
print(r.ok)
```

- `r.out` — what the command said.
- `r.ok` — did it go well? yes or no.
- `r.code` — the number it left with. `0` means "all good!"

`exec` runs a command and lets you WATCH it while it works (like a build):

```vix
exec("make test")
```

You can feed one command's answer to the next one — a pipe of commands:

```vix
run("ls") | run("sort")
```

---

## Step 16. Files

Your things live in files. The fox can read and write them.

```vix
write_file("diary.txt", "today I learned Vixen")
print(read("diary.txt"))
```

```
today I learned Vixen
```

More file words:

- `exists("diary.txt")` — is it there?
- `append_file("diary.txt", "more text")` — glue more text to the end.
- `ls(".")` — what files are here?
- `mkdir("toybox")` — make a new folder.
- `rm("old.txt")` — throw a file away. Careful! Gone means gone.

---

## Step 17. All the words (the whole dictionary)

Here is every word the fox knows. You do not have to learn them all today.
They are here when you need them.

**Saying things:**

| Word       | What it does                            |
|------------|-----------------------------------------|
| `print`    | show it on the screen                   |
| `eprint`   | show it on the screen (the grumpy channel) |
| `write`    | show it, no new line at the end         |
| `ewrite`   | grumpy channel, no new line             |

**Math:**

| Word     | What it does                       |
|----------|------------------------------------|
| `min`    | the smallest one                   |
| `max`    | the biggest one                    |
| `abs`    | how far from zero                  |
| `floor`  | chop off the dot part: `3.9` → `3` |
| `ceil`   | jump up: `3.1` → `4`               |
| `round`  | nearest: `3.5` → `4`               |
| `sqrt`   | the number that times itself makes it |
| `pow`    | `pow(2, 10)` is 2 times itself 10 times |
| `range`  | a row of numbers for loops         |

**Changing kinds:**

| Word    | What it does                          |
|---------|---------------------------------------|
| `len`   | how many                              |
| `type`  | what kind of thing is it?             |
| `str`   | turn it into words                    |
| `repr`  | turn it into words, fox-style         |
| `int`   | turn it into a whole number           |
| `float` | turn it into a dot number             |
| `bool`  | turn it into yes/no                   |
| `chr`   | number → letter                       |
| `ord`   | letter → number                       |
| `byte`  | number → one raw computer crumb       |

**Lists:**

| Word      | What it does                     |
|-----------|----------------------------------|
| `push`    | add at the end                   |
| `pop`     | take from the end                |
| `insert`  | squeeze in the middle            |
| `slice`   | cut out a piece                  |
| `sort`    | small to big                     |
| `reverse` | flip it backwards                |
| `find`    | where is it? (`-1` = not there)  |
| `contains`| is it in there?                  |

**Maps:**

| Word     | What it does                |
|----------|-----------------------------|
| `keys`   | all the words in the book   |
| `values` | all the meanings            |
| `has`    | is this word in the book?   |
| `del`    | erase a word                |

**Words (text):**

| Word      | What it does                       |
|-----------|------------------------------------|
| `split`   | cut into pieces                    |
| `join`    | glue pieces with something between |
| `upper`   | ALL BIG                            |
| `lower`   | all small                          |
| `trim`    | shave spaces off the ends          |
| `replace` | swap one bit for another           |
| `starts`  | does it start with this?           |
| `ends`    | does it end with this?             |

**Computer stuff:**

| Word         | What it does                            |
|--------------|-----------------------------------------|
| `run`        | run a command, bring back a report      |
| `exec`       | run a command, watch it live            |
| `cd`         | change folder                           |
| `pwd`        | where am I?                             |
| `env`        | read a computer setting                 |
| `setenv`     | change a computer setting               |
| `input`      | ask the human, wait for an answer       |
| `sleep`      | nap for a bit                           |
| `exit`       | stop the program                        |
| `assert`     | check: is this yes? if no, stop!        |
| `time`       | what time is it?                        |
| `date`       | today, pretty-printed                   |
| `rand`       | surprise number!                        |
| `apply`      | call a function with a list of gifts    |
| `globals`    | all the names the fox knows             |

**Files:**

| Word          | What it does                    |
|---------------|---------------------------------|
| `read`        | read a whole file               |
| `write_file`  | write a file                    |
| `append_file` | glue onto the end of a file     |
| `exists`      | is it there?                    |
| `is_file`     | is it a file?                   |
| `is_dir`      | is it a folder?                 |
| `ls`          | list a folder                   |
| `mkdir`       | make a folder                   |
| `chmod`       | set file permissions            |
| `rm`          | throw away                      |
| `move`        | move / rename                   |
| `copy`        | copy                            |

---

## Step 18. When you make a mistake

You WILL make mistakes. Everyone does. Even foxes.

When you do, the fox does not get mad. The fox helps:

```text
vixen: me.vix:2: undefined variable 'nmae' (declare it with: let nmae = ...)
~^._.^~  did you mean 'name'?
```

Read it slow:

- `me.vix:2` — "look at file `me.vix`, line 2."
- `undefined variable 'nmae'` — "I don't know a box called `nmae`."
- `~^._.^~ did you mean 'name'?` — "psst... did you mean `name`?"

The fox is RIGHT. You typed `nmae` but the box is `name`.

Fix the tiny typo. Run again. All better.

The fox also helps with: misspelled function names, wrong box names in a map,
counting too far in a list, dividing by zero, and more.
If you see the little fox `~^._.^~` — read its line. It knows.

---

## Step 19. The fox reads itself (a secret)

Here is a secret, little one.

Vixen is written IN Vixen.

The fox is a mirror. The fox can read itself. The file `vixen.vix` is a whole
fox, written in fox words. When you run a script, THIS is the fox that reads
it. The C file only lights the candle.

And there is more: `compile.vix` is a translator, also written in Vixen. It
turns your script into a real program that runs all by itself — no fox
needed:

```sh
vixen compile.vix program.vix program
./program
```

You will understand this when you are bigger. For now: the fox goes all the
way down.

---

## Step 20. Little games to play today

**Game 1. Count to ten.**

```vix
for i in 1..11 {
    print(i)
}
```

**Game 2. The fizz-buzz game.** Count to 15. Say "fizz" for 3s, "buzz" for 5s.

```vix
for i in 1..16 {
    if i % 15 == 0 {
        print("fizzbuzz")
    } else if i % 3 == 0 {
        print("fizz")
    } else if i % 5 == 0 {
        print("buzz")
    } else {
        print(i)
    }
}
```

**Game 3. Guess the animal.** The fox asks. You answer.

```vix
let answer = input("what says moo? ")
if answer == "cow" {
    print("yes! ~^._.^~")
} else {
    print("it was a cow!")
}
```

**Game 4. A diary that writes itself.**

```vix
let note = input("dear diary: ")
append_file("diary.txt", note + "\n")
print(read("diary.txt"))
```

---

## The tiny rules, all in one place

When you feel bigger, these are the small print rules:

- The fox reads **top to bottom**.
- Every `(` needs a `)`. Every `{` needs a `}`. Hugs come in pairs.
- Words in quotes `" "` are messages. Names without quotes are boxes.
- First time a box appears? Say `let`.
- Lists count from **0**. `..` stops **before** the end.
- `=` puts in. `==` asks.
- Only `nil` and `false` mean no. Even `0` and `""` mean yes.
- One line, one idea. You can also use `;` to put two ideas on one line.
- Lines starting with `#` are notes for humans. The fox skips them.
- A line ending in `+` or `,` continues on the next line.
- Newlines separate statements; functions without `return` give back `nil`;
  `/` always gives a dot number (use `floor` for whole numbers).

## The kind of things there are

| Kind   | Examples          | It is a...             |
|--------|-------------------|------------------------|
| `nil`  | `nil`             | nothing yet            |
| `bool` | `true`, `false`   | yes or no              |
| `int`  | `42`, `-7`        | a whole number         |
| `float`| `3.14`            | a dot number           |
| `str`  | `"hello"`         | letters in a row       |
| `list` | `[1, 2, 3]`       | things in a row        |
| `map`  | `{name: "fox"}`   | a book of facts        |
| `fn`   | `fn (x) { ... }`  | a trick you taught     |

Ask any thing what it is: `type(42)` says `"int"`.

## How to bring in another file

You can keep tricks in a different file and bring them in:

```vix
import "tools.vix"          # now tools is a book of that file's tricks
import "lib/math.vix" as m  # or give it a short nickname
print(m.distance(1, 2))
```

## The whole grammar, for when you are big

```
program   := stmt*
stmt      := let | fn | if | while | for | return | break | continue | import
           | block | exprOrAssign
let       := 'let' IDENT ('=' expr)?
fn        := 'fn' IDENT '(' params ')' block
if        := 'if' expr block ('else' (block | if))?
for       := 'for' IDENT (',' IDENT)? 'in' expr block
import    := 'import' expr ('as' IDENT)?
block     := '{' stmt* '}'
exprOrAssign := expr ('=' | '+=' | '-=' | '*=' | '/=' | '%=') expr
expr      := or
or        := and (('or' | '||') and)*
and       := not (('and' | '&&') not)*
not       := 'not' not | cmp
cmp       := pipe (('==' | '!=' | '<' | '<=' | '>' | '>=' | 'in') pipe)*
pipe      := range ('|' range)*
range     := add ('..' add)*
add       := mul (('+' | '-') mul)*
mul       := unary (('*' | '/' | '%') unary)*
unary     := '-' unary | postfix
postfix   := primary (call | index | '.' IDENT)*
primary   := INT | FLOAT | STRING | ISTRING | IDENT | '(' expr ')' | '[' ... ']'
           | '{' key ':' expr, ... '}' | 'fn' '(' params ')' block
           | true | false | nil
```

---

That is the whole language. Truly. Everything the fox knows is in this file.

You know boxes. You know counting. You know choosing. You know again-again.
You know lists, books, tricks, files, and the computer itself.

Now go play. Make mistakes. The fox will help.

`~^._.^~`
