#[derive(Debug)]
struct Barcode {
    original: String,
    letters: String,
    start: usize,
}
impl Barcode {
    fn new(s: &str) -> Self {
        let start = s.bytes().position(|b| b != b'?').unwrap_or_default();
        let end = s.bytes().rposition(|b| b != b'?').map_or(0, |i| i + 1);
        let letters = s[start..end].to_string();

        Barcode { original: s.to_string(), letters, start }
    }

    fn matches(&self, seed: &str) -> bool {
        let seed = seed.as_bytes();
        if seed.is_empty() {
            return false;
        }

        let rainbow = b"roygbv";
        let mut replacements = vec![None; seed.len()];

        for (i, target) in self.original.bytes().enumerate() {
            if target == b'?' {
                continue;
            }

            let seed_index = (((i + seed.len()) - self.start) % seed.len()) % seed.len();

            if seed[seed_index] == b'?' {
                if !rainbow.contains(&target) {
                    return false;
                }

                if let Some(previous) = replacements[seed_index] {
                    if previous != target {
                        return false;
                    }
                } else {
                    replacements[seed_index] = Some(target);
                }
            } else if seed[seed_index] != target {
                return false;
            }
        }

        true
    }
}

fn min_barcode(input: &str) -> u32 {
    if input.chars().all(|c| c == '?') {
        return 1;
    }

    let barcode = Barcode::new(&input);

    for i in 0..barcode.letters.len() {
        let slice = barcode.letters[0..=i].to_string();

        if barcode.matches(&slice) {
            return slice.len() as u32;
        }
    }

    panic!("No repeating pattern found in input: {}", barcode.original);
}

pub fn process(input: &str) -> u32 {
    input
        .replace("\r\n", "\n")
        .trim()
        .lines()
        .map(min_barcode)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::process;

    #[test]
    fn example_input_1() {
        let input = "rgbrgbrgbr";
        let result = process(&input);
        assert_eq!(result, 3);
    }

    #[test]
    fn example_input_2() {
        let input = "?rv";
        let result = process(&input);
        assert_eq!(result, 2);
    }

    #[test]
    fn example_input_3() {
        let input = "o??v???y";
        let result = process(&input);
        assert_eq!(result, 5);
    }

    #[test]
    fn example_input_4() {
        let input = "??bg?v??";
        let result = process(&input);
        assert_eq!(result, 4);
    }

    #[test]
    fn example_input_5() {
        let input = "??b?????";
        let result = process(&input);
        assert_eq!(result, 1);
    }

    #[test]
    fn example_input_6() {
        let input = "???";
        let result = process(&input);
        assert_eq!(result, 1);
    }

    #[test]
    fn real_answer() {
        let input = std::env::current_dir().unwrap().display().to_string() + "/src/input.txt";
        let input = std::fs::read_to_string(input).expect("input to exist");
        let result = process(&input);
        assert_eq!(result, 7934);
    }
}
