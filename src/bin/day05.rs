use std::{collections::HashSet, path::Path};
use regex::{Regex};

use advent_of_code::Solution;

pub struct Day05;

#[derive(Debug,Clone)]
pub enum Instruction {
    Push(String),
    Sub(String, String),
    Div(i64),
    Mul(i64),
    Oct,
    Bksp,
}


impl Solution for Day05 {
    type Input = Vec<Instruction>;
    type Answer1 = i64;
    type Answer2 = i64;

    fn parse(raw: &str) -> Self::Input {
        let re = Regex::new(
            r"\[(?:\*(?<mul>\d+)|/(?<div>\d+)|(?<from>\d+)->(?<to>\d+)|(?<oct>oct)|(?<bksp>bksp)|(?<push>\d+))\]"
        ).unwrap();

        let mut parsed = Vec::<Instruction>::new();

        for capt in re.captures_iter(raw) {
            parsed.push(
                if let Some(p) = capt.name("push") {
                    Instruction::Push(p.as_str().to_string())
                } else if let (Some(f), Some(t)) = (capt.name("from"), capt.name("to")) {
                    Instruction::Sub(f.as_str().to_string(), t.as_str().to_string())
                } else if let Some(x) = capt.name("div") {
                    Instruction::Div(x.as_str().parse::<i64>().unwrap())
                } else if let Some(x) = capt.name("mul") {
                    Instruction::Mul(x.as_str().parse::<i64>().unwrap())
                } else if capt.name("oct").is_some() {
                    Instruction::Oct
                } else if capt.name("bksp").is_some() {
                    Instruction::Bksp
                } else {
                    panic!()
                }
            );
        }
        parsed
    }

    fn part1(input: &Self::Input) -> Self::Answer1 {
        let mut reachable = HashSet::<i64>::from([0]);

        for _ in 1..=3 {
            let mut frontier = HashSet::<i64>::new();
            for &state in reachable.iter() {
                for instruction in input {
                    frontier.insert(instruction.apply(state));
                }
            }
            reachable.extend(&frontier);
        }   
        
        reachable.iter().sum()
    }

    fn part2(input: &Self::Input) -> Self::Answer2 {
        let mut reachable = HashSet::<i64>::from([0]);
        let mut frontier = HashSet::<i64>::from([0]);

        while ! frontier.is_empty() {
            frontier = frontier
                .iter()
                .flat_map(|&state| {
                    input
                    .iter()
                    .map(move |i| i.apply(state))
                    .filter(|s| ! reachable.contains(s) && *s < 10000)
                })
                .collect();
            
            reachable.extend(&frontier);
        }   
        
        reachable.iter().sum()
    }
}

impl Instruction {
    pub fn apply(&self, v: i64) -> i64{
        match self {
            Instruction::Push(a)   => format!("{v}{a}").parse().unwrap(),
            Instruction::Mul(a)    => v * a,
            Instruction::Div(a)    => v / a,
            Instruction::Sub(a, b) => v.to_string().replace(a.as_str(), b).parse().unwrap(),
            Instruction::Oct       => format!("{v:o}").parse().unwrap(),
            Instruction::Bksp      => v / 10,
        }
    }
}

#[cfg(test)]
mod tests {
    use advent_of_code::Solution;

    use crate::Day05;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn example_part1() {
        let input = Day05::parse(EXAMPLE);
        assert_eq!(Day05::part1(&input), 4268);
    }

    #[test]
    fn example_part2() {
        let input = Day05::parse(EXAMPLE);
        assert_eq!(Day05::part2(&input), 35332647)
    }
}

pub fn main() {
    let input = Day05::load(Path::new("inputs/day05.txt"));
    println!("Part1: {}", Day05::part1(&input.clone()));
    println!("Part2: {}", Day05::part2(&input.clone()));
}

