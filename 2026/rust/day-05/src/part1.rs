use std::collections::HashSet;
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

fn calculate_operations(operations: &[Operation]) -> u32 {
    operations
        .iter()
        .fold(0, |acc, cur| {
            match cur {
                Operation::Number(num) => {
                    let acc = acc
                        .checked_mul(10)
                        .unwrap_or_default();
                    acc
                        .checked_add(u32::from(*num))
                        .unwrap_or_default()
                },
                Operation::Multiply(num) => {
                    acc
                        .checked_mul(u32::from(*num))
                        .unwrap_or_default()
                },
                Operation::Divide(num) => {
                    acc
                        .checked_div(u32::from(*num))
                        .unwrap_or_default()
                }
                Operation::Change(from, to) => acc
                    .to_string()
                    .replace(&from.to_string(), &to.to_string())
                    .parse()
                    .unwrap_or_default(),
                Operation::Octal => {
                    format!("{acc:o}")
                        .parse()
                        .unwrap_or_default()
                },
                Operation::Backspace => acc / 10,
            }
        })
}

pub fn process(input: &str) -> u32 {
    let input = input.replace("\r\n", "\n").trim().to_string();

    let (_, operations) = parse_line
        .parse(&input)
        .unwrap_or_else(|err| panic!("parse failed: {err:#?}"));

    let mut paths = Vec::new();
    for first in &operations {
        paths.push(vec![*first]);

        for second in &operations {
            paths.push(vec![*first, *second]);

            for third in &operations {
                paths.push(vec![*first, *second, *third]);
            }
        }
    }

    paths
        .iter()
        .map(|path| calculate_operations(path))
        .collect::<HashSet<_>>()
        .into_iter()
        .sum()

}

#[cfg(test)]
mod tests {
    use crate::part1::{calculate_operations, parse_line};

    use super::process;

    #[test]
    fn single_inputs() {
        let input = "[9][oct][bksp]";
        let (_, operations) = parse_line(input).unwrap();
        let result = calculate_operations(&operations);
        assert_eq!(result, 1);

        let input = "[9][/2][/2]";
        let (_, operations) = parse_line(input).unwrap();
        let result = calculate_operations(&operations);
        assert_eq!(result, 2);

        let input = "[9][/2]";
        let (_, operations) = parse_line(input).unwrap();
        let result = calculate_operations(&operations);
        assert_eq!(result, 4);

        let input = "[9][oct][/2]";
        let (_, operations) = parse_line(input).unwrap();
        let result = calculate_operations(&operations);
        assert_eq!(result, 5);

        let input = "[9][*9][bksp]";
        let (_, operations) = parse_line(input).unwrap();
        let result = calculate_operations(&operations);
        assert_eq!(result, 8);

        let input = "[9]";
        let (_, operations) = parse_line(input).unwrap();
        let result = calculate_operations(&operations);
        assert_eq!(result, 9);

        let input = "[9][oct]";
        let (_, operations) = parse_line(input).unwrap();
        let result = calculate_operations(&operations);
        assert_eq!(result, 11);

        let input = "[9][oct][oct]";
        let (_, operations) = parse_line(input).unwrap();
        let result = calculate_operations(&operations);
        assert_eq!(result, 13);

        let input = "[9][/2][*9]";
        let (_, operations) = parse_line(input).unwrap();
        let result = calculate_operations(&operations);
        assert_eq!(result, 36);

        let input = "[9][*9][/2]";
        let (_, operations) = parse_line(input).unwrap();
        let result = calculate_operations(&operations);
        assert_eq!(result, 40);

        let input = "[9][9][/2]";
        let (_, operations) = parse_line(input).unwrap();
        let result = calculate_operations(&operations);
        assert_eq!(result, 49);

        let input = "[9][*9]";
        let (_, operations) = parse_line(input).unwrap();
        let result = calculate_operations(&operations);
        assert_eq!(result, 81);

        let input = "[9][*9][1->9]";
        let (_, operations) = parse_line(input).unwrap();
        let result = calculate_operations(&operations);
        assert_eq!(result, 89);

        let input = "[9][9]";
        let (_, operations) = parse_line(input).unwrap();
        let result = calculate_operations(&operations);
        assert_eq!(result, 99);

        let input = "[9][oct][9]";
        let (_, operations) = parse_line(input).unwrap();
        let result = calculate_operations(&operations);
        assert_eq!(result, 119);

        let input = "[9][*9][oct]";
        let (_, operations) = parse_line(input).unwrap();
        let result = calculate_operations(&operations);
        assert_eq!(result, 121);

        let input = "[9][9][oct]";
        let (_, operations) = parse_line(input).unwrap();
        let result = calculate_operations(&operations);
        assert_eq!(result, 143);

        let input = "[9][*9][*9]";
        let (_, operations) = parse_line(input).unwrap();
        let result = calculate_operations(&operations);
        assert_eq!(result, 729);

        let input = "[9][*9][9]";
        let (_, operations) = parse_line(input).unwrap();
        let result = calculate_operations(&operations);
        assert_eq!(result, 819);

        let input = "[9][9][*9]";
        let (_, operations) = parse_line(input).unwrap();
        let result = calculate_operations(&operations);
        assert_eq!(result, 891);

        let input = "[9][9][9]";
        let (_, operations) = parse_line(input).unwrap();
        let result = calculate_operations(&operations);
        assert_eq!(result, 999);
    }

    #[test]
    fn example_input() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let result = process(&input);
        assert_eq!(result, 4268);
    }

    #[test]
    fn real_answer() {
        let input = std::env::current_dir().unwrap().display().to_string() + "/src/input.txt";
        let input = std::fs::read_to_string(input).expect("input to exist");
        let result = process(&input);
        assert_eq!(result, 17925);
    }
}
