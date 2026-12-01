use std::collections::HashMap;

use crate::{Day, DayNumber};

pub struct Day01;

impl Day01 {
    fn get_sorted_keys(input: &<Self as Day>::ParsedInput) -> Vec<usize> {
        let counter = input
            .iter()
            .fold(HashMap::<usize, usize>::new(), |mut map, &item| {
                *map.entry(item).or_default() += 1;
                map
            });

        let mut keys = counter.keys().copied().collect::<Vec<_>>();
        keys.sort_by_key(|key| counter.get(key).unwrap());

        keys
    }
}

impl Day for Day01 {
    fn number(&self) -> DayNumber {
        1
    }

    fn title(&self) -> &'static str {
        "Dusty Shed"
    }

    type ParsedInput = Vec<usize>;

    fn parse_input(&self, input: &str) -> Option<Self::ParsedInput> {
        input.lines().map(str::parse).collect::<Result<_, _>>().ok()
    }

    fn part_1(&self, input: &Self::ParsedInput) -> impl std::fmt::Display {
        Self::get_sorted_keys(input)
            .iter()
            .rev()
            .take(3)
            .product::<usize>()
    }

    fn part_2(&self, input: &Self::ParsedInput) -> impl std::fmt::Display {
        Self::get_sorted_keys(input)
            .iter()
            .take(3)
            .product::<usize>()
    }
}
