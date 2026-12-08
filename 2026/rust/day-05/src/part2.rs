#![allow(unused)]
use itertools::Itertools;
use std::{collections::{HashSet, VecDeque}, iter::repeat};
use nom::{
    IResult,
    Parser,
    branch::alt,
    bytes::complete::tag,
    character::{complete::{char, digit1, multispace0}},
    combinator::map_res,
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair},
};

#[derive(Debug, Clone, Copy)]
enum Operation {
    Number(u8),
    Multiply(u8),
    Divide(u8),
    Change(u8, u8),
    Octal,
    Backspace,
}

impl From<(u8, u8)> for Operation {
    fn from((a, b): (u8, u8)) -> Self {
        Self::Change(a, b)
    }
}

fn parse_number(s: &str) -> IResult<&str, Operation> {
    delimited(
        char('['),
        map_res(digit1, str::parse),
        char(']')
    )
    .map(Operation::Number)
    .parse(s)
}

fn parse_multiply(s: &str) -> IResult<&str, Operation> {
    delimited(
        char('['),
        preceded(
            char('*'),
            map_res(digit1, str::parse),
        ),
        char(']')
    )
    .map(Operation::Multiply)
    .parse(s)
}

fn parse_divide(s: &str) -> IResult<&str, Operation> {
    delimited(
        char('['),
        preceded(
            char('/'),
            map_res(digit1, str::parse),
        ),
        char(']')
    )
    .map(Operation::Divide)
    .parse(s)
}

fn parse_change(s: &str) -> IResult<&str, Operation> {
    delimited(
        char('['),
        separated_pair(
            map_res(digit1, str::parse),
            tag("->"),
            map_res(digit1, str::parse),
        ),
        char(']')
    )
    .map(Operation::from)
    .parse(s)
}

fn parse_octal(s: &str) -> IResult<&str, Operation> {
    delimited(
        char('['),
        tag("oct").map(|_| Operation::Octal),
        char(']')
    )
    .parse(s)
}

fn parse_backspace(s: &str) -> IResult<&str, Operation> {
    delimited(
        char('['),
        tag("bksp").map(|_| Operation::Backspace),
        char(']')
    )
    .parse(s)
}

fn parse_line(input: &str) -> IResult<&str, Vec<Operation>> {
    separated_list1(
        multispace0,
        alt((
            parse_number,
            parse_multiply,
            parse_divide,
            parse_change,
            parse_octal,
            parse_backspace,
        ))
    )
    .parse(&input)
}

fn calculate_operation(acc: u32, cur: &Operation) -> u32 {
    match cur {
        Operation::Number(num) => acc
            .checked_mul(10)
            .and_then(|value| value.checked_add(u32::from(*num)))
            .filter(|&result| result < 10_000)
            .unwrap_or(acc),
        Operation::Multiply(num) => acc
            .checked_mul(u32::from(*num))
            .filter(|&result| result < 10_000)
            .unwrap_or(acc),
        Operation::Divide(num) => acc
            .checked_div(u32::from(*num))
            .filter(|&result| result < 10_000)
            .unwrap_or(acc),
        Operation::Change(from, to) => acc
            .to_string()
            .replace(&from.to_string(), &to.to_string())
            .parse::<u32>()
            .unwrap_or(acc),
        Operation::Octal => format!("{acc:o}")
            .parse::<u32>()
            .ok()
            .filter(|&result| result < 10_000)
            .unwrap_or(acc),
        Operation::Backspace => acc / 10,
    }
}

fn all_values(operations: &[Operation]) -> u32 {
    let mut visited = HashSet::new();
    let mut results = HashSet::new();
    let mut queue = VecDeque::from([0]);

    while let Some(value) = queue.pop_front() {
        for operation in operations {
            let next = calculate_operation(value, operation);

            // For every "new" value, add it to the queue to be explored.
            if results.insert(next) && visited.insert(next) {
                queue.push_back(next);
            }
        }
    }

    results.iter().sum() // Add together all distinct values reached.
}


pub fn process(input: &str) -> u32 {
    let input = input.replace("\r\n", "\n").trim().to_string();

    let (_, operations) = parse_line
        .parse(&input)
        .unwrap_or_else(|err| panic!("parse failed: {err:#?}"));

    all_values(&operations)
}

#[cfg(test)]
mod tests {
    use super::process;

    #[test]
    fn example_input() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let result = process(&input);
        assert_eq!(result, 35332647);
    }

    #[test]
    fn real_answer() {
        let input = std::env::current_dir().unwrap().display().to_string() + "/src/input.txt";
        let input = std::fs::read_to_string(input).expect("input to exist");
        let result = process(&input);
        assert_eq!(result, 41404222);
    }
}
