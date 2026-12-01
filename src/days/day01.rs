use crate::{Day, DayNumber};

pub struct Day01;

impl Day for Day01 {
    fn number(&self) -> DayNumber {
        1
    }

    fn title(&self) -> &'static str {
        "Dusty Shed"
    }

    type ParsedInput = String;

    fn parse_input(&self, input: &str) -> Option<Self::ParsedInput> {
        Some(input.to_owned())
    }

    fn part_1(&self, input: &Self::ParsedInput) -> impl std::fmt::Display {
        todo!()
    }

    fn part_2(&self, input: &Self::ParsedInput) -> impl std::fmt::Display {
        todo!()
    }
}
