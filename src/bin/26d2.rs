use std::ops::Index;

struct Waypoints;

impl Index<usize> for Waypoints {
    type Output = u8;

    fn index(&self, index: usize) -> &Self::Output {
        let wps = b"roygbv";
        &wps[index % wps.len()]
    }
}

fn part1(input: &str) -> usize {
    let mut pos = 0;
    for ins in input.bytes() {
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

aoc::tests! {
    fn part1:
    "obbvb" => 16;
    "roygbv" => 11;
    "vbgyor" => 30;
    "vvvvvv" => 35;
}

aoc::main!(part1);
