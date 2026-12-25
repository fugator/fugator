//! Messages of Open Sound Control 1.0, as they come in one packet: a message, or a bundle of messages and
//! further bundles; and one message as it goes out in a packet of its own.
//!
//! An argument is a number, a text or a truth value (DEVICE-08); any other stands as [`Argument::Other`],
//! so that a message with one still has its address and still is one (DEVICE-14). A sender writes an address
//! and no pattern: nothing in it is expanded. The messages of a bundle come together, in their order
//! (DEVICE-05), as soon as the packet is there: the time that a bundle names is not waited for.

use std::fmt;

use crate::shown::tame;

/// A message.
#[derive(Clone, Debug, PartialEq)]
pub struct Message {
    pub address: String,
    pub arguments: Vec<Argument>,
}

/// What a message carries.
#[derive(Clone, Debug, PartialEq)]
pub enum Argument {
    /// `i` and `h`.
    Whole(i64),
    /// `f`: a number of 32 bits.
    Single(f32),
    /// `d`: a number of 64 bits.
    Double(f64),
    /// `s` and `S`.
    Text(String),
    /// `T` and `F`.
    Truth(bool),
    /// Anything else, such as bytes or a list.
    Other,
}

/// For people: the address, and behind it each argument, `?` for one that the engine does not read.
impl fmt::Display for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&tame(&self.address))?;
        self.arguments.iter().try_for_each(|of| match of {
            Argument::Whole(n) => write!(f, " {n}"),
            Argument::Single(x) => write!(f, " {x:?}"),
            Argument::Double(x) => write!(f, " {x:?}"),
            Argument::Text(text) => write!(f, " {}", tame(&format!("{text:?}"))),
            Argument::Truth(is_true) => write!(f, " {is_true}"),
            Argument::Other => f.write_str(" ?"),
        })
    }
}

impl Message {
    /// The packet that carries it, or why none does.
    pub fn packet(&self) -> Result<Vec<u8>, &'static str> {
        if !self.address.starts_with('/') {
            return Err("its address does not begin with /");
        }
        let (mut tags, mut arguments) = (String::from(","), Vec::new());
        for of in &self.arguments {
            let (tag, bytes) = match of {
                &Argument::Whole(n) => match i32::try_from(n) {
                    Ok(n) => ('i', n.to_be_bytes().to_vec()),
                    Err(_) => ('h', n.to_be_bytes().to_vec()),
                },
                Argument::Single(x) if x.is_finite() => ('f', x.to_be_bytes().to_vec()),
                Argument::Double(x) if x.is_finite() => ('d', x.to_be_bytes().to_vec()),
                // DEVICE-99. A program stops where it computes one.
                Argument::Single(_) | Argument::Double(_) => {
                    return Err("a number in it is not finite");
                }
                Argument::Text(text) => ('s', written(text)?),
                Argument::Truth(true) => ('T', Vec::new()),
                Argument::Truth(false) => ('F', Vec::new()),
                Argument::Other => return Err("an argument is none that the engine writes"),
            };
            tags.push(tag);
            arguments.extend(bytes);
        }
        let packet = [written(&self.address)?, written(&tags)?, arguments].concat();
        match packet.len() <= LONGEST {
            true => Ok(packet),
            false => Err(TOO_LONG),
        }
    }
}

/// Why a message does not go out that no packet carries.
pub(crate) const TOO_LONG: &str = "it is longer than a packet";

/// How many bytes one packet of UDP carries over IPv4.
const LONGEST: usize = 65_507;

/// A text as [`Bytes::text`] reads it. None has a zero in it, as that ends it.
fn written(text: &str) -> Result<Vec<u8>, &'static str> {
    if text.contains('\0') {
        return Err("a text in it has a zero");
    }
    let mut bytes = text.as_bytes().to_vec();
    bytes.resize((bytes.len() / 4 + 1) * 4, 0);
    Ok(bytes)
}

/// What a bundle begins with.
const BUNDLE: &str = "#bundle";

/// The messages of a packet, in their order; none where it is not written as the protocol says.
pub fn messages(packet: &[u8]) -> Option<Vec<Message>> {
    let mut messages = Vec::new();
    // What is still to be read, the next one last: a bundle may hold others, however deep.
    let mut parts = vec![packet];
    while let Some(part) = parts.pop() {
        let mut bytes = Bytes(part);
        let address = bytes.text()??;
        if address != BUNDLE {
            messages.push(bytes.message(address)?);
            continue;
        }
        bytes.take::<8>()?; // Its time.
        let first = parts.len();
        while !bytes.0.is_empty() {
            let size = usize::try_from(i32::from_be_bytes(bytes.take()?)).ok()?;
            parts.push(bytes.first(size)?);
        }
        parts[first..].reverse();
    }
    Some(messages)
}

/// What is left of a part of a packet.
struct Bytes<'p>(&'p [u8]);

impl<'p> Bytes<'p> {
    fn first(&mut self, size: usize) -> Option<&'p [u8]> {
        let (first, rest) = self.0.split_at_checked(size)?;
        self.0 = rest;
        Some(first)
    }

    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (first, rest) = self.0.split_first_chunk()?;
        self.0 = rest;
        Some(*first)
    }

    /// A text that ends with a zero, and more zeros until its length is a multiple of 4; the inner none where
    /// its bytes are no text.
    fn text(&mut self) -> Option<Option<&'p str>> {
        let length = self.0.iter().position(|&byte| byte == 0)?;
        let text = self.first((length / 4 + 1) * 4)?;
        Some(str::from_utf8(&text[..length]).ok())
    }

    /// The rest of a message behind its address.
    fn message(&mut self, address: &str) -> Option<Message> {
        if !address.starts_with('/') {
            return None;
        }
        let mut arguments = Vec::new();
        // Old senders do not say of which types the arguments are, and then nobody knows.
        if self.0.first().is_some_and(|&byte| byte != b',') {
            arguments.push(Argument::Other);
        } else if !self.0.is_empty() {
            for tag in self.text()??.bytes().skip(1) {
                arguments.push(match tag {
                    b'i' => Argument::Whole(i32::from_be_bytes(self.take()?).into()),
                    b'h' => Argument::Whole(i64::from_be_bytes(self.take()?)),
                    b'f' => Argument::Single(f32::from_be_bytes(self.take()?)),
                    b'd' => Argument::Double(f64::from_be_bytes(self.take()?)),
                    b's' | b'S' => match self.text()? {
                        Some(text) => Argument::Text(text.to_string()),
                        None => Argument::Other,
                    },
                    b'T' => Argument::Truth(true),
                    b'F' => Argument::Truth(false),
                    b'b' => {
                        let size = usize::try_from(i32::from_be_bytes(self.take()?)).ok()?;
                        self.first(size.checked_next_multiple_of(4)?)?;
                        Argument::Other
                    }
                    b't' => {
                        self.take::<8>()?;
                        Argument::Other
                    }
                    b'c' | b'r' | b'm' => {
                        self.take::<4>()?;
                        Argument::Other
                    }
                    b'N' | b'I' | b'[' | b']' => Argument::Other,
                    _ => {
                        // How long it is nobody knows, so what comes behind it cannot be read.
                        arguments.push(Argument::Other);
                        break;
                    }
                });
            }
        }
        Some(Message {
            address: address.to_string(),
            arguments,
        })
    }
}
