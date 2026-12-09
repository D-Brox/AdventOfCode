#!/usr/bin/env just --justfile
year := `git branch --show-current`

default:
    @just --list

# Run checks
check: spellcheck clippy
    @cargo +nightly fmt --check
    @echo Checks were successful!

# Remove generated artifacts
clean:
    @cargo +nightly clean
    @echo Done!

# Build the project
build:
    @cargo +nightly build --release
    @echo Project successfully built!


day DAY PART +ARGS="":
    @day=$(printf "%02d" {{ DAY }}); \
    cargo +nightly run --release -- day$day --input inputs/{{ year }}/day$day.txt part{{ PART }} {{ ARGS }}

test DAY PART +ARGS="":
    @day=$(printf "%02d" {{ DAY }}); \
    cargo +nightly run --release -- day$day --input inputs/{{ year }}/test$day.txt part{{ PART }} {{ ARGS }}

# Lint the codebase
clippy +ARGS="":
    @cargo +nightly clippy --all-targets --all-features --workspace -- --deny warnings {{ ARGS }}
    @echo Lint successful!

# Format the codebase
fmt +ARGS="":
    @cargo +nightly fmt --all -- {{ ARGS }}
    @echo Codebase formatted successfully!

# Spellcheck the codebase
spellcheck +ARGS="--skip target*":
    @codespell --skip="./.git" --skip="./inputs" --builtin clear,rare,informal,code --ignore-words-list mut,crate,tho {{ ARGS }}
    @echo Spellings look good!
