#!/usr/bin/env just --justfile
set minimum-version := '1.55.0'

year := `git branch --show-current`
template := "pub fn part1(input: &[String]) -> ! {
    todo!(\\\"{input:?}\\\");
}

pub fn part2(input: &[String]) -> ! {
    todo!(\\\"{input:?}\\\");
}
"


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

bump DAY:
    #!/usr/bin/env bash
    prev=$(cat day)
    for i in $(seq -f "%02g" "$(( prev + 1 ))" "{{ DAY }}"); do
        echo "{{ template }}" > "src/days/day$i.rs";
    done
    if [ "$prev" -lt "{{ DAY }}" ]; then
        find . -type d -name "target" -prune -o -type f -name "*.rs" -exec \
        sed -i "s/01..=$(printf "%02d\n" "$prev")/01..=$(printf "%02d\n" "{{ DAY }}")/g" {} +
        echo {{ DAY }} > day
    fi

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

[arg('backend', pattern='criterion|divan')]
bench backend +ARGS="":
    @cargo +nightly bench --bench {{ backend }} {{ ARGS }}
