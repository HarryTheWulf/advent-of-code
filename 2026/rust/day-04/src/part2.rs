use crate::part1::process as part1_process;

pub fn process(input: &str) -> u32 {
    let input = &input.replace("\r\n", "\n").replace("\n", "");
    part1_process(input)
}

#[cfg(test)]
mod tests {
    use super::process;

    #[test]
    fn example_input() {
        let input = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
        let result = process(&input);
        assert_eq!(result, 16);
    }

    #[test]
    fn real_answer() {
        let input = std::env::current_dir().unwrap().display().to_string() + "/src/input.txt";
        let input = std::fs::read_to_string(input).expect("input to exist");
        let result = process(&input);
        assert_eq!(result, 1684);
    }
}
