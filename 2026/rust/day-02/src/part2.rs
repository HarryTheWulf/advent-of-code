use crate::part1::process as part1_process;

pub fn process(input: &str) -> u32 {
    let input = input.replace("\r\n", "\n").trim().to_string();

    let rainbow = ['r', 'v', 'b', 'g', 'y', 'o'];
    let mut chars = input
        .chars()
        .collect::<Vec<_>>();

    chars
        .sort_by_key(|c| {
            rainbow
                .iter()
                .position(|r| r == c)
                .unwrap_or_default()
        });

    let input = chars.iter().collect::<String>();
    part1_process(&input)
}

#[cfg(test)]
mod tests {
    use super::process;

    #[test]
    fn example_input_first() {
        let input = "rybryb";
        let result = process(&input);
        assert_eq!(result, 32);
    }

    #[test]
    fn example_input_second() {
        let input = "vrvbvg";
        let result = process(&input);
        assert_eq!(result, 33);
    }

    #[test]
    fn example_input_third() {
        let input = "groovyyoyo";
        let result = process(&input);
        assert_eq!(result, 55);
    }

    #[test]
    fn example_input_fourth() {
        let input = "roygbvroygbvroygbv";
        let result = process(&input);
        assert_eq!(result, 103);
    }

    #[test]
    fn real_answer() {
        let input = std::env::current_dir().unwrap().display().to_string() + "/src/input.txt";
        let input = std::fs::read_to_string(input).expect("input to exist");
        let result = process(&input);
        assert_eq!(result, 6097);
    }
}
