use std::{collections::{HashMap, HashSet}, path::Path};

use advent_of_code::Solution;

pub struct Day06;

#[derive(PartialEq, Eq,Hash, Clone, Copy)]
pub struct Node {
    pub id: u64
}

#[derive(Clone)]
pub struct Graph {
    pub nodes: HashMap<Node, Vec<Node>>
}

impl Graph {
    pub fn new() -> Self {
        Graph { nodes: HashMap::new() }
    }
    
    pub fn add_edge(&mut self, n1: Node, n2: Node) {
        self.nodes.entry(n1).or_default().push(n2);
        self.nodes.entry(n2).or_default().push(n1);
    }

    pub fn remove(&mut self, n: Node) {
        self.nodes.remove(&n);
    }

    pub fn corners(&self) -> HashSet<Node> {
        self.nodes
            .iter()
            .filter_map(|(&node, adj)| (adj.len() == 2).then_some(node))
            .collect()
    }
}

impl Solution for Day06 {
    type Input =  Graph;
    type Answer1 = u64;
    type Answer2 = u64;

    fn parse(raw: &str) -> Self::Input {
        let mut graph= Graph::new();

        for line in raw.lines() {
            let (left, right) = line.split_once('-').unwrap();
            let left = Node { id: left.parse().unwrap() };
            let split: Vec<Node> = right
                .split(',')
                .map(|n| Node{ id: n.parse::<u64>().unwrap() } )
                .collect();

            for n in split { graph.add_edge(left, n); }
        }
        graph
    }

    fn part1(input: &Self::Input) -> Self::Answer1 {
        let mut graph = input.clone();
        let mut corners = graph.corners();

        while corners.len() > 1 {
            
            let next = corners
            .iter()
            .filter_map(|node| graph.nodes.get(node))
            .flatten()
            .copied()
            .filter(|node| graph.nodes.contains_key(node) && !corners.contains(node))
            .collect();
            
            for c in &corners {
                graph.remove(*c);
            }
            corners = next;
        }
        graph.nodes.iter().next().unwrap().0.id
    }

    fn part2(input: &Self::Input) -> Self::Answer2 {
        todo!();
    }
}

impl Day06 {
    // helpers
}

#[cfg(test)]
mod tests {
    use advent_of_code::Solution;

    use crate::Day06;

    const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn example_part1() {
        let input = Day06::parse(EXAMPLE);
        assert_eq!(Day06::part1(&input), 6);
    }

    #[test]
    fn example_part2() {
        let input = Day06::parse(EXAMPLE);
        assert_eq!(Day06::part2(&input), 0)
    }
}

pub fn main() {
    let input = Day06::load(Path::new("inputs/day06.txt"));
    println!("Part1: {}", Day06::part1(&input.clone()));
    println!("Part2: {}", Day06::part2(&input.clone()));
}

