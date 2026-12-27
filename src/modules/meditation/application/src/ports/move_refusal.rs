/// Why a move changes nothing (spec 0017, FR-028).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveRefusal {
    /// The meditation is no longer in the program.
    NotMember,
    /// The neighbor the admin saw is no longer the neighbor, or none is left.
    NeighborChanged,
}
