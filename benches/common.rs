use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;

pub static CURRENT_YEAR: LazyLock<String> = LazyLock::new(|| {
    let output = Command::new("git")
        .args(["branch", "--show-current"])
        .output()
        .expect("failed to run `git branch --show-current`");
    let year = String::from_utf8(output.stdout)
        .expect("git branch name is not valid UTF-8")
        .trim()
        .to_string();
    assert!(!year.is_empty(), "not on a git branch (detached HEAD?)");
    year
});

pub fn read_input(day: &str) -> Vec<String> {
    let path = Path::new("inputs")
        .join(CURRENT_YEAR.as_str())
        .join(format!("day{day}.txt"));
    fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("failed to read {}", path.display()))
        .lines()
        .map(str::to_owned)
        .collect()
}
