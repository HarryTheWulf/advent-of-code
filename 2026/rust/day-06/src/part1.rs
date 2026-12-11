use std::collections::{HashMap, HashSet, VecDeque};

type Vertex = i64;

pub fn process(input: &str) -> u32 {
    let input = input.replace("\r\n", "\n").trim().to_string();

    let mut vertices: HashMap<Vertex, HashSet<Vertex>> = HashMap::new();
    input
        .lines()
        .for_each(|line| {
            let (value, connections) = line.split_once('-').unwrap_or(("", ""));
            let value = value.parse::<Vertex>().unwrap_or_default();
            let connections = connections
                .split(',')
                .map(str::parse::<Vertex>)
                .collect::<Result<Vec<_>, _>>()
                .unwrap_or_default();

            vertices
                .entry(value)
                .and_modify(|e| e.extend(connections.iter().cloned()))
                .or_insert(HashSet::from(connections.iter().copied().collect::<HashSet<_>>()));

            connections
                .iter()
                .for_each(|c| {
                    vertices
                        .entry(*c)
                        .and_modify(|e| e.extend([value]))
                        .or_insert(HashSet::from([value]));
                });
        });

    let corners = vertices
        .iter()
        .filter_map(|(key, value)| {
            (value.len() == 2).then_some(key)
        })
        .collect::<Vec<_>>();

    let mut queue = VecDeque::new();
    let mut distance = HashMap::new();

    for corner in corners {
        queue.push_back(corner);
        distance.insert(corner, 0_usize);
    }

    while let Some(current) = queue.pop_front() {
        let Some(connections) = vertices.get(current) else {
            continue;
        };
        let Some(cur_distance) = distance.get(current).copied() else {
            continue;
        };

        for connection in connections {
            if distance.contains_key(&connection) {
                continue;
            }
            distance.insert(connection, cur_distance + 1);
            queue.push_back(connection);
        }
    }

    let max = distance
        .into_iter()
        .max_by(|x, y| x.1.cmp(&y.1))
        .unwrap_or((&0, 0));
    u32::try_from(*max.0).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::process;

    #[test]
    fn example_input() {
        /*
        4--9--2
        |  |  |
        1--6--5
        |  |  |
        3--8--7
        */
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        let result = process(&input);
        assert_eq!(result, 6);
    }

    #[test]
    fn real_answer() {
        let input = std::env::current_dir().unwrap().display().to_string() + "/src/input.txt";
        let input = std::fs::read_to_string(input).expect("input to exist");
        let result = process(&input);
        assert_eq!(result, 600);
    }
}
