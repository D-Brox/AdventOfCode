use std::collections::HashSet;

use itertools::Itertools;

enum Button {
    Digit(u32),
    Mult(u32),
    Div(u32),
    Repl(u32, u32),
    Oct,
    Bksp,
}

fn u32_to_octal(mut n: u32) -> u32 {
    if n == 0 {
        return 0;
    }
    let mut oct = 0;
    let mut i = 0;
    while n != 0 {
        oct += 10u32.pow(i) * (n % 8);
        n /= 8;
        i += 1;
    }
    oct
}

fn u32_replace(mut n: u32, a: u32, b: u32) -> u32 {
    if n == 0 {
        return if a == 0 { b } else { 0 };
    }
    let mut repl = 0;
    let mut i = 0;
    while n != 0 {
        repl += 10u32.pow(i) * if n % 10 != a { n % 10 } else { b };
        n /= 10;
        i += 1;
    }
    repl
}

trait MicroWave {
    fn press(self, button: &Button) -> Self;
    fn safe_press(self, button: &Button) -> Self;
}

impl MicroWave for u32 {
    fn press(self, button: &Button) -> Self {
        match *button {
            Button::Digit(d) => 10 * self + d,
            Button::Mult(d) => d * self,
            Button::Div(d) => self / d,
            Button::Repl(a, b) => u32_replace(self, a, b),
            Button::Oct => u32_to_octal(self),
            Button::Bksp => self / 10,
        }
    }

    fn safe_press(self, button: &Button) -> Self {
        let res = self.press(button);
        if res / 10000 > 0 { self } else { res }
    }
}

fn parse(input: &[String]) -> Vec<Button> {
    let input = input.first().unwrap();
    input[1..input.len() - 1]
        .split("] [")
        .map(|b| match b.as_bytes() {
            [a @ b'0'..=b'9'] => Button::Digit((a - b'0') as u32),
            [b'*', a @ b'0'..=b'9'] => Button::Mult((a - b'0') as u32),
            [b'/', a @ b'0'..=b'9'] => Button::Div((a - b'0') as u32),
            [a @ b'0'..=b'9', .., b @ b'0'..=b'9'] => {
                Button::Repl((a - b'0') as u32, (b - b'0') as u32)
            }
            b"oct" => Button::Oct,
            b"bksp" => Button::Bksp,
            _ => unreachable!(),
        })
        .collect_vec()
}

pub fn part1(input: &[String]) -> u32 {
    let buttons = parse(input);
    buttons
        .iter()
        .filter(|b| matches!(b, Button::Digit(_) | Button::Repl(0, _)))
        .flat_map(|f| {
            [0.press(f)]
                .into_iter()
                .chain(buttons.iter().map(|s| 0.press(f).press(s)))
                .chain(
                    buttons
                        .iter()
                        .cartesian_product(buttons.iter())
                        .map(|(s, t)| 0.press(f).press(s).press(t)),
                )
        })
        .unique()
        .sum()
}

pub fn part2(input: &[String]) -> u32 {
    let buttons = parse(input);
    let mut seen = HashSet::with_capacity(10000);
    let mut queue = Vec::with_capacity(3000);
    queue.push(0);
    while let Some(n) = queue.pop() {
        buttons.iter().for_each(|b| {
            let m = n.safe_press(b);
            seen.insert(m).then(|| queue.push(m));
        });
    }
    seen.iter().sum()
}
