use std::collections::HashMap;

fn solution(input: &str, rev: bool) -> u32 {
    let mut id_freqs: HashMap<u32, u32> = HashMap::new();
    for line in input.lines() {
        let id: u32 = line.parse().unwrap();
        *id_freqs.entry(id).or_default() += 1;
    }
    let mut id_freqs: Vec<(u32, u32)> = id_freqs.into_iter().collect();
    id_freqs.sort_by_key(|(_, freq)| *freq);
    if rev {
        id_freqs.reverse();
    }
    id_freqs
        .first_chunk::<3>()
        .unwrap()
        .iter()
        .map(|(id, _)| id)
        .product()
}

fn part1(input: &str) -> u32 {
    solution(input, true)
}

fn part2(input: &str) -> u32 {
    solution(input, false)
}

#[cfg(test)]
const TEST_INPUT: &str = "57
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

aoc::tests! {
    fn part1:
    TEST_INPUT => 186276;
    fn part2:
    TEST_INPUT => 193050;
}

aoc::main!(part1, part2);
