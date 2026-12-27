use chrono::Utc;

use super::MemberMove;
use crate::ports::{Membership, MoveDirection, MoveRefusal};

/// Members with row id = meditation id, at the given positions.
fn order(positions: &[i64]) -> Vec<Membership> {
    positions
        .iter()
        .zip(1..)
        .map(|(&position, id)| Membership {
            id,
            program_id: 1,
            meditation_id: id,
            added_at: Utc::now(),
            position,
        })
        .collect()
}

fn moved(meditation_id: i64, direction: MoveDirection, neighbor_id: Option<i64>) -> MemberMove {
    MemberMove {
        meditation_id,
        direction,
        neighbor_id,
    }
}

#[test]
fn only_the_two_positions_are_exchanged_and_gaps_stay() {
    let down = moved(2, MoveDirection::Down, Some(3)).new_positions(&order(&[0, 4, 9, 12]));
    let up = moved(2, MoveDirection::Up, Some(1)).new_positions(&order(&[0, 4, 9, 12]));

    assert_eq!(down, Ok(vec![(2, 9), (3, 4)]));
    assert_eq!(up, Ok(vec![(1, 4), (2, 0)]));
}

#[test]
fn an_unseen_neighbor_is_whatever_comes_next() {
    let positions = moved(1, MoveDirection::Down, None).new_positions(&order(&[0, 1]));

    assert_eq!(positions, Ok(vec![(1, 1), (2, 0)]));
}

#[test]
fn equal_positions_are_told_apart_by_raising_the_later_ones() {
    let positions = moved(2, MoveDirection::Down, Some(3)).new_positions(&order(&[0, 5, 5, 5]));

    // Row order 1, 3, 2, 4; no position went down.
    assert_eq!(positions, Ok(vec![(2, 6), (4, 7)]));
}

#[test]
fn a_missing_meditation_or_another_neighbor_is_refused() {
    let members = order(&[0, 1, 2]);

    for (attempt, refusal) in [
        (moved(9, MoveDirection::Up, None), MoveRefusal::NotMember),
        (
            moved(1, MoveDirection::Down, Some(3)),
            MoveRefusal::NeighborChanged,
        ),
        (
            moved(1, MoveDirection::Up, None),
            MoveRefusal::NeighborChanged,
        ),
        (
            moved(3, MoveDirection::Down, None),
            MoveRefusal::NeighborChanged,
        ),
    ] {
        assert_eq!(attempt.new_positions(&members), Err(refusal), "{attempt:?}");
    }
}

#[test]
fn a_tie_with_a_third_member_does_not_disturb_the_exchange() {
    let mut members = order(&[3, 5, 5]);
    // The first member's row is newer than the third's.
    members[0].id = 9;

    let positions = moved(1, MoveDirection::Down, Some(2)).new_positions(&members);

    assert_eq!(positions, Ok(vec![(9, 5), (2, 3), (3, 6)]));
}
