# Advent of Code

My Advent of Code solutions in Rust. The year is the current git branch name, and inputs should live in `inputs/<year>/`.

## Running

```
just day <day> <part> [args]
just test <day> <part> [args]
```

which read `inputs/<year>/dayXX.txt` and `inputs/<year>/testXX.txt`, respectively.

## Other commands

- `just check` runs spellcheck, clippy and format checks
- `just bump <day>` scaffolds solution files up to `<day>`
- `just bench criterion|divan [args]` benchmarks, with optional day and part. criterion uses `/` as group separator and divan uses `::`
