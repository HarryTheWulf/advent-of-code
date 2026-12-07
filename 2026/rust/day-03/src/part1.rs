#[derive(Debug)]
struct Grid {
    rows: Vec<Vec<u8>>,
}
impl Grid {
    fn new(input: &str) -> Self {
        Grid {
            rows: input.lines().map(|s| s.as_bytes().to_vec()).collect(),
        }
    }

    fn cell(&self, x: usize, y: usize) -> Option<&u8> {
        self.rows.get(x)?.get(y)
    }

    fn count_squares(&self) -> u32 {
        let rows = self.rows.len();
        let cols = self.rows.first().unwrap_or(&Vec::new()).len();

        let mut sum = 0;
        for x in 0..rows {
            for y in 0..cols {
                let cell = self.cell(x, y);
                if cell != Some(&b'#') {
                    continue;
                }

                for offset in 1..rows {
                    let corners = [
                        self.cell(x, y),
                        self.cell(x + offset, y),
                        self.cell(x, y + offset),
                        self.cell(x + offset, y + offset),
                    ];

                    if corners.iter().all(|c| c == &Some(&b'#')) {
                        sum += 1;
                    }
                }
            }
        }

        sum
    }
}

pub fn process(input: &str) -> u32 {
    let input = input.replace("\r\n", "\n").trim().to_string();
    let grid = Grid::new(&input);

    grid.count_squares()
}

#[cfg(test)]
mod tests {
    use super::process;

    #[test]
    fn example_input_one_square() {
        let input = "#...#
.....
.....
.....
#...#";
    let result = process(&input);
    assert_eq!(result, 1);

    let input = ".#..#
.....
.....
.#..#
.....";
    let result = process(&input);
    assert_eq!(result, 1);

    let input = ".....
.....
.##..
.##..
.....";
    let result = process(&input);
    assert_eq!(result, 1);

    let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        let result = process(&input);
        assert_eq!(result, 1);
    }

    #[test]
    fn example_input_two_squares() {
        let input = "#..#
.##.
.##.
#..#";
        let result = process(&input);
        assert_eq!(result, 2);

        let input = "#...#
.....
..#.#
.....
#.#.#";
        let result = process(&input);
        assert_eq!(result, 2);

        let input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        let result = process(&input);
        assert_eq!(result, 2);

        let input = ".##..
.##.#
.....
#.##.
..##.";
        let result = process(&input);
        assert_eq!(result, 2);
    }

    #[test]
    fn example_input_five_squares() {
        let input = "#.#.#
.....
#.#.#
.....
#.#.#";
        let result = process(&input);
        assert_eq!(result, 5);
    }

    #[test]
    fn example_input_thirty_squares() {
        let input = "#####
#####
#####
#####
#####";
        let result = process(&input);
        assert_eq!(result, 30);
    }

    #[test]
    fn real_answer() {
        let input = std::env::current_dir().unwrap().display().to_string() + "/src/input.txt";
        let input = std::fs::read_to_string(input).expect("input to exist");
        let result = process(&input);
        assert_eq!(result, 418);
    }
}
