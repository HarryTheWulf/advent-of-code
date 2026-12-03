use std::collections::HashMap;

pub fn process(input: &str) -> u32 {
    let mut input = input.replace("\r\n", "\n").trim().to_string();

    let rainbow = HashMap::from([
        (&'r', 1),
        (&'o', 2),
        (&'y', 3),
        (&'g', 4),
        (&'b', 5),
        (&'v', 6),
    ]);

    input.insert_str(0, "r");
    input
        .chars()
        .collect::<Vec<_>>()
        .windows(2)
        .fold(0, |acc, pair| {
            let a = rainbow.get(&pair[0]).unwrap_or(&0);
            let b = rainbow.get(&pair[1]).unwrap_or(&0);

            if a == b {
                acc + 6
            } else {
                acc + (((b + 6) - a) % 6)
            }
        })
}

#[cfg(test)]
mod tests {
    use super::process;

    #[test]
    fn example_input_first() {
        let input = "obbvb";
        let result = process(&input);
        assert_eq!(result, 16);
    }

    #[test]
    fn example_input_second() {
        let input = "roygbv";
        let result = process(&input);
        assert_eq!(result, 11);
    }

    #[test]
    fn example_input_third() {
        let input = "vbgyor";
        let result = process(&input);
        assert_eq!(result, 30);
    }

    #[test]
    fn example_input_fourth() {
        let input = "vvvvvv";
        let result = process(&input);
        assert_eq!(result, 35);
    }

    #[test]
    fn real_answer() {
        let input = std::env::current_dir().unwrap().display().to_string() + "/src/input.txt";
        let input = std::fs::read_to_string(input).expect("input to exist");
        let result = process(&input);
        assert_eq!(result, 3714);
    }
}
