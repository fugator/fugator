//! One show on several computers. One of them leads: it opens the devices, and what comes in from outside it writes
//! down as a recording does, a short time ahead, and sends that to the others. They follow: each computes the same ticks
//! with the same input, so to the same bit (ZS-10), and shows its own outputs. Nothing of that is seen in the program.
//!
//! What the leader writes down is one row of bytes ([`log`]), which begins with the program. A follower that comes late
//! or whose connection broke asks for it from some byte on, and computes what it lacks as fast as it can. Nobody
//! waits for a follower, but another version of the program, for two seconds at most.
//!
//! Whoever reaches the leader over the network gets the program from it and can turn its Controls: this is for a network
//! of one's own, and only a leader opens a port.

mod join;
mod log;
mod wire;

use std::time::Duration;

pub(crate) use self::join::Next;
pub use self::join::{Follower, Joined, Refusal};
pub use self::log::Leader;
pub(crate) use self::log::Log;
pub(crate) use self::wire::{Item, Programme};

/// The port at which a leader listens where nobody names another one.
pub const PORT: u16 = 7341;

/// How many ticks of `show` what comes in goes ahead of the tick that takes it, so that it is with the followers in time:
/// 33 milliseconds.
pub(crate) const AHEAD: u64 = 4;

/// What a connection begins with.
const GREETING: &[u8; 16] = b"fugator together";

/// What a follower wants of a connection.
const TO_FOLLOW: u8 = 1;
const TO_KNOW_THE_TIME: u8 = 2;

/// What a follower says.
const IS_READY: u8 = 1;
const SAYS_A_LINE: u8 = 2;
const IS_THERE: u8 = 3;

/// The longest line that a leader takes from a follower.
const LONGEST: usize = 1 << 12;

/// For how long a connection may stand still.
const PATIENCE: Duration = Duration::from_secs(4);

/// What a project has to do with other computers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Together {
    Leads(Leader),
    Follows(Joined),
}
