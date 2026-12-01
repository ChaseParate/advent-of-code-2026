use crate::{Day, DayNumber};

pub struct Day01;

impl Day01 {
    const MIN_KEY: usize = 100;
    const COUNTER_SIZE: usize = 1000 - Self::MIN_KEY;

    const PICK_COUNT: usize = 3;

    fn create_counter(input: &<Self as Day>::ParsedInput) -> [usize; Self::COUNTER_SIZE] {
        let mut counter = [0; Self::COUNTER_SIZE];

        for &key in input {
            counter[key - Self::MIN_KEY] += 1;
        }

        counter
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
        let counter = Self::create_counter(input);
        let mut picks = [(0, usize::MIN); Self::PICK_COUNT];

        for (key, &count) in counter.iter().enumerate().filter(|(_, count)| **count > 0) {
            if let Some(pick) = picks
                .iter_mut()
                .min_by_key(|(_, pick_count)| *pick_count)
                .filter(|(_, pick_count)| count > *pick_count)
            {
                *pick = (key, count);
            }
        }

        picks
            .iter()
            .map(|(key, _)| key + Self::MIN_KEY)
            .product::<usize>()
    }

    fn part_2(&self, input: &Self::ParsedInput) -> impl std::fmt::Display {
        let counter = Self::create_counter(input);
        let mut picks = [(0, usize::MAX); Self::PICK_COUNT];

        for (key, &count) in counter.iter().enumerate().filter(|(_, count)| **count > 0) {
            if let Some(pick) = picks
                .iter_mut()
                .max_by_key(|(_, pick_count)| *pick_count)
                .filter(|(_, pick_count)| count < *pick_count)
            {
                *pick = (key, count);
            }
        }

        picks
            .iter()
            .map(|(key, _)| key + Self::MIN_KEY)
            .product::<usize>()
    }
}
