use std::collections::HashMap;

pub fn process(input: &str) -> u32 {
    let _input = input.replace("\r\n", "\n");

    let ids = input
        .lines()
        .fold(HashMap::new(), |mut acc, line| {
            let line = line.parse::<u32>().unwrap_or_default();
            let count = acc.entry(line).or_insert(0);
            *count += 1;
            acc
        });
    let mut ids = ids.into_iter().collect::<Vec<_>>();
    ids.sort_by(|a, b| b.1.cmp(&a.1));

    ids
        .into_iter()
        .rev()
        .take(3)
        .fold(1, |acc, x| acc * x.0)
}

#[cfg(test)]
mod tests {
    use super::process;

    #[test]
    fn example_input() {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        let result = process(&input);
        assert_eq!(result, 193050);
    }

    #[test]
    fn real_answer() {
        let input = std::env::current_dir().unwrap().display().to_string() + "/src/input.txt";
        let input = std::fs::read_to_string(input).expect("input to exist");
        let result = process(&input);
        assert_eq!(result, 259561484);
    }
}
