use super::{Membership, MoveDirection, MoveRefusal};

/// One meditation changing places with its neighbor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemberMove {
    pub meditation_id: i64,
    pub direction: MoveDirection,
    /// The neighbor the admin saw; `None` when it was not loaded yet.
    pub neighbor_id: Option<i64>,
}

impl MemberMove {
    /// The `(row id, position)` pairs to store, where `order` holds every
    /// member of the program by position and then row id. Refused moves store
    /// nothing.
    pub fn new_positions(&self, order: &[Membership]) -> Result<Vec<(i64, i64)>, MoveRefusal> {
        let at = order
            .iter()
            .position(|member| member.meditation_id == self.meditation_id)
            .ok_or(MoveRefusal::NotMember)?;
        let other = match self.direction {
            MoveDirection::Up => at.checked_sub(1),
            MoveDirection::Down => Some(at + 1),
        };
        let other = other
            .filter(|&index| {
                order.get(index).is_some_and(|member| {
                    self.neighbor_id
                        .is_none_or(|seen| member.meditation_id == seen)
                })
            })
            .ok_or(MoveRefusal::NeighborChanged)?;

        let mut positions: Vec<i64> = order.iter().map(|member| member.position).collect();
        // Two adds at once can share a position, and then an exchange does not
        // give the wanted order. Positions are only raised, so a list being
        // read in batches skips nothing.
        for index in 1..positions.len() {
            positions[index] = positions[index].max(positions[index - 1] + 1);
        }
        positions.swap(at, other);
        Ok(order
            .iter()
            .zip(positions)
            .filter(|(member, position)| member.position != *position)
            .map(|(member, position)| (member.id, position))
            .collect())
    }
}

#[cfg(test)]
#[path = "member_move.tests.rs"]
mod tests;
