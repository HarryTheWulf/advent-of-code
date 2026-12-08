use std::fmt::Debug;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Point {
    x: usize,
    y: usize,
    dx: isize,
    dy: isize,
}
impl Point {
    fn new(x: usize, y: usize, dx: isize, dy: isize) -> Self {
        Self { x, y, dx, dy }
    }
}

struct Grid {
    rows: Vec<Vec<u8>>,
}
impl Debug for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "")?;
        for row in &self.rows {
            writeln!(f, "{}", String::from_utf8_lossy(row))?;
        }
        Ok(())
    }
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

    fn cell_offset(&self, point: Point) -> Option<&u8> {
        let Point { x, y, dx, dy } = point;
        let x = x.checked_add_signed(dx)?;
        let y = y.checked_add_signed(dy)?;
        self.cell(x, y)
    }

    fn count_squares(&self) -> Result<u32, String> {
        let rows = self.rows.len();
        let cols = self.rows.first().map_or(0, |row| row.len());

        let mut sum = 0;

        for x in 0..rows {
            for y in 0..cols {
                if self.cell(x, y) != Some(&b'#') {
                    continue;
                }

                let max_dx = isize::try_from(rows.saturating_sub(1))
                    .map_err(|_| "grid is too tall to index with isize".to_string())?;
                let max_dy = isize::try_from(cols.saturating_sub(1))
                    .map_err(|_| "grid is too tall to index with isize".to_string())?;

                for dx in 1..=max_dx {
                    for dy in 0..=max_dy {
                        if dx == 0 && dy == 0 {
                            continue;
                        }

                        let points = [
                            Point::new(x, y, 0, 0),
                            Point::new(x, y, dx, dy),
                            Point::new(x, y, dx - dy, dy + dx),
                            Point::new(x, y, -dy, dx),
                        ];

                        let corners_are_square = points
                            .iter()
                            .all(|&point| self.cell_offset(point) == Some(&b'#'));
                        if corners_are_square {
                            sum += 1;
                        }
                    }
                }
            }
        }

        Ok(sum)
    }
}

pub fn process(input: &str) -> u32 {
    let input = input.replace("\r\n", "\n").trim().to_string();
    let grid = Grid::new(&input);

    grid.count_squares().unwrap_or_default()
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

    let input = ".#...
....#
.....
#....
...#.";
    let result = process(&input);
    assert_eq!(result, 1);

    let input = "..#..
.....
#...#
.....
..#..";
    let result = process(&input);
    assert_eq!(result, 1);

    let input = "....#..
.......
#......
.......
......#
.......
..#....";
        let result = process(&input);
        assert_eq!(result, 1);
    }

    #[test]
    fn example_input_six_squares() {
        let input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        let result = process(&input);
        assert_eq!(result, 6);

        let input = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
        let result = process(&input);
        assert_eq!(result, 6);
    }

    #[test]
    fn example_input_five_squares() {
        let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        let result = process(&input);
        assert_eq!(result, 5);
    }

    #[test]
    fn example_input_196_squares() {
        let input = "#######
#######
#######
#######
#######
#######
#######";
        let result = process(&input);
        assert_eq!(result, 196);
    }

    #[test]
    fn real_answer() {
        let input = std::env::current_dir().unwrap().display().to_string() + "/src/input.txt";
        let input = std::fs::read_to_string(input).expect("input to exist");
        let result = process(&input);
        assert_eq!(result, 2544);
    }
}
