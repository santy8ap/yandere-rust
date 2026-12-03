//! Port of `CardinalDirection.cs`.

use crate::enums::Direction;

pub fn reversed(direction: Direction) -> Direction {
    match direction {
        Direction::North => Direction::South,
        Direction::East => Direction::West,
        Direction::South => Direction::North,
        Direction::West => Direction::East,
    }
}

pub fn left_perp(direction: Direction) -> Direction {
    match direction {
        Direction::North => Direction::West,
        Direction::East => Direction::North,
        Direction::South => Direction::East,
        Direction::West => Direction::South,
    }
}

pub fn right_perp(direction: Direction) -> Direction {
    match direction {
        Direction::North => Direction::East,
        Direction::East => Direction::South,
        Direction::South => Direction::West,
        Direction::West => Direction::North,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perpendiculars_are_consistent() {
        for d in [Direction::North, Direction::East, Direction::South, Direction::West] {
            assert_eq!(reversed(reversed(d)), d);
            assert_eq!(left_perp(right_perp(d)), d);
            assert_eq!(left_perp(left_perp(d)), reversed(d));
        }
    }
}
