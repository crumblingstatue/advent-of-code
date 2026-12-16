use std::ops::Index;

struct Waypoints;

impl Index<usize> for Waypoints {
    type Output = u8;

    fn index(&self, index: usize) -> &Self::Output {
        let wps = b"roygbv";
        &wps[index % wps.len()]
    }
}

fn solve_distance(instructions: &[u8]) -> usize {
    let mut pos = 0;
    for ins in instructions.iter().copied() {
        let mut cursor = pos;
        let distance = loop {
            cursor += 1;
            if Waypoints[cursor] == ins {
                break cursor - pos;
            }
        };
        pos += distance;
    }
    pos
}

fn part1(input: &str) -> usize {
    solve_distance(input.as_bytes())
}

fn part2(input: &str) -> usize {
    let mut input = input.as_bytes().to_vec();
    // Sort by priority key
    input.sort_by_key(|ins| match *ins {
        b'r' => 0,
        b'v' => 1,
        b'b' => 2,
        b'g' => 3,
        b'y' => 4,
        b'o' => 5,
        _ => panic!(),
    });
    solve_distance(&input)
}

aoc::tests! {
    fn part1:
    "obbvb" => 16;
    "roygbv" => 11;
    "vbgyor" => 30;
    "vvvvvv" => 35;
    fn part2:
    "rybryb" => 32;
    "vrvbvg" => 33;
    "groovyyoyo" => 55;
    "roygbvroygbvroygbv" => 103;
}

aoc::main!(part1, part2);
