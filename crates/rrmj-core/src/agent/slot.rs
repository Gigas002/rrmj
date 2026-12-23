/// How a seat is controlled during a match.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PlayerSlot {
    /// A person at this terminal.
    Human,
    /// The engine's AI.
    Cpu,
    /// Played from elsewhere: not supported yet, treated as a human seat.
    Remote,
}
