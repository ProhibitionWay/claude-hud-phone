//! What PC and phone say to a relay (`claude-relay`) before their own line begins. `docs/RELAY.md`.

use crate::{GREETING, Key, fill, key};
use snow::Builder;
use std::{
    io::{self, Read, Write},
    net::{TcpStream, ToSocketAddrs},
    time::{Duration, Instant},
};

const PATTERN: &str = "Noise_NK_25519_ChaChaPoly_SHA256";
const PROLOGUE: &[u8] = b"claude-hud relay 1";
const HELLO: &[u8; 4] = b"CHR1";
const PROOF: usize = 48;
/// The relay asks a PC that waits so often whether it is there.
pub const ASK: Duration = Duration::from_secs(30);
/// So long a phone waits at the relay for its PC.
pub const PATIENCE: Duration = Duration::from_secs(5);

pub const THERE: u8 = 0;
pub const GO: u8 = 1;
pub const FULL: u8 = 2;
pub const NOBODY: u8 = 3;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Caller {
    /// A PC that waits for its phones.
    Host,
    Guest,
    /// One in the hall of Global Chat (`docs/GLOBAL-CHAT.md`).
    Chat,
}

/// The one hall of Global Chat, in the place of a room.
pub const HALL: Key = *b"claude-hud global chat, hall one";
/// The longest frame in the hall, without its start.
pub const FRAME: usize = 8 * 1024;
/// Who a frame in the hall is for, or from: all others, or the relay itself.
pub const EVERYBODY: u32 = 0;
/// One of the others, whom the relay picks.
pub const SOMEBODY: u32 = u32::MAX;

/// A frame as it goes over the line.
pub fn frame(number: u32, payload: &[u8]) -> Vec<u8> {
    let mut all = Vec::with_capacity(8 + payload.len());
    all.extend(u32::try_from(payload.len()).unwrap_or(u32::MAX).to_be_bytes());
    all.extend(number.to_be_bytes());
    all.extend(payload);
    all
}

/// The next frame: its number and what is in it. One that is too long ends the line.
pub fn read_frame(from: &mut impl Read) -> io::Result<(u32, Vec<u8>)> {
    let mut start = [0; 8];
    from.read_exact(&mut start)?;
    let [a, b, c, d, e, f, g, h] = start;
    let length = u32::from_be_bytes([a, b, c, d]) as usize;
    if length > FRAME {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut payload = vec![0; length];
    from.read_exact(&mut payload)?;
    Ok((u32::from_be_bytes([e, f, g, h]), payload))
}

/// Calls the relay for the hall of Global Chat. Frames go over what comes back.
pub fn enter_hall(address: &str) -> Result<TcpStream, &'static str> {
    let stream = connect(address, GREETING).ok_or("The relay does not answer.")?;
    let answer = hello(&stream, Caller::Chat, &HALL).and_then(|()| one(&stream, GREETING));
    match answer {
        Ok(GO) => Ok(stream),
        Ok(FULL) => Err("Global Chat is full at the moment."),
        _ => Err("The relay did not take the call. It may not know Global Chat yet."),
    }
}

/// Where a PC waits: the relay, and the room with the key to it.
#[derive(Clone, PartialEq)]
pub struct Room {
    /// With the port.
    pub relay: String,
    pub own: Key,
    pub name: Key,
}

impl Room {
    /// The private and the public half.
    pub fn keys() -> Option<(Key, Key)> {
        let pair = Builder::new(PATTERN.parse().ok()?).generate_keypair().ok()?;
        Some((key(&pair.private)?, key(&pair.public)?))
    }

    /// For the list of addresses that a phone gets.
    pub fn address(&self) -> String {
        format!("{}/{}", self.relay, self.name.iter().map(|b| format!("{b:02x}")).collect::<String>())
    }
}

/// The relay and the room in an address, if it is one of a relay.
pub(crate) fn read(address: &str) -> Option<(&str, Key)> {
    let (relay, name) = address.split_once('/')?;
    Some((relay, crate::unhex(name)?))
}

pub(crate) fn connect(address: &str, time: Duration) -> Option<TcpStream> {
    address.to_socket_addrs().ok()?.find_map(|a| TcpStream::connect_timeout(&a, time).ok())
}

fn one(stream: &TcpStream, time: Duration) -> io::Result<u8> {
    let mut byte = [0];
    fill(stream, &mut byte, Instant::now() + time)?;
    Ok(byte[0])
}

fn hello(mut stream: &TcpStream, who: Caller, room: &Key) -> io::Result<()> {
    stream.set_write_timeout(Some(GREETING))?;
    stream.set_nodelay(true)?;
    let mut all = HELLO.to_vec();
    all.push(match who {
        Caller::Host => b'H',
        Caller::Guest => b'G',
        Caller::Chat => b'C',
    });
    all.extend(room);
    stream.write_all(&all)
}

fn why(answer: u8) -> &'static str {
    match answer {
        FULL => "The relay has too much to do at the moment.",
        NOBODY => "Claude HUD is not open on the PC, or its relay is switched off.",
        _ => "The relay does not answer as it should.",
    }
}

/// A phone asks for its PC. Afterwards the PC itself is at the other end.
pub(crate) fn knock(stream: &TcpStream, room: &Key) -> Result<(), &'static str> {
    let answer = hello(stream, Caller::Guest, room).and_then(|()| one(stream, GREETING + PATIENCE));
    match answer {
        Ok(GO) => Ok(()),
        Ok(other) => Err(why(other)),
        Err(_) => Err("The relay does not answer."),
    }
}

/// A PC waits in its room until a phone is at the other end. `settled` is called once it waits.
pub(crate) fn wait(
    mut stream: &TcpStream,
    room: &Room,
    settled: impl Fn(),
    stop: impl Fn() -> bool,
) -> Result<(), &'static str> {
    const LOST: &str = "The connection to the relay broke off.";
    hello(stream, Caller::Host, &room.name).map_err(|_| LOST)?;
    let mut asked = [0; PROOF];
    // Whoever is full says so instead, with one byte.
    let first = one(stream, GREETING).map_err(|_| LOST)?;
    if first != THERE {
        return Err(why(first));
    }
    fill(stream, &mut asked, Instant::now() + GREETING).map_err(|_| LOST)?;
    let proof = prove(&room.own, &asked).ok_or(why(u8::MAX))?;
    stream.write_all(&proof).map_err(|_| LOST)?;
    let mut silent = Instant::now();
    loop {
        // In short steps, so that switching it off works at once.
        match one(stream, Duration::from_secs(1)) {
            Ok(THERE) => {
                settled();
                silent = Instant::now();
                stream.write_all(&[THERE]).map_err(|_| LOST)?;
            }
            Ok(GO) => return Ok(()),
            Ok(other) => return Err(why(other)),
            Err(e) if matches!(e.kind(), io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock) => {
                if stop() || silent.elapsed() > ASK * 3 {
                    return Err(LOST);
                }
            }
            Err(_) => return Err(LOST),
        }
    }
}

fn prove(own: &Key, asked: &[u8]) -> Option<Vec<u8>> {
    let build = Builder::new(PATTERN.parse().ok()?).prologue(PROLOGUE).ok()?;
    let mut shake = build.local_private_key(own).ok()?.build_responder().ok()?;
    shake.read_message(asked, &mut [0; 64]).ok()?;
    let mut proof = vec![0; 128];
    let n = shake.write_message(&[], &mut proof).ok()?;
    proof.truncate(n);
    Some(proof)
}

/// For the relay: who calls, and for which room. A PC has proved that the room is its own.
pub fn receive(mut stream: &TcpStream) -> Option<(Caller, Key)> {
    stream.set_write_timeout(Some(GREETING)).ok()?;
    stream.set_nodelay(true).ok()?;
    let mut all = [0; 37];
    fill(stream, &mut all, Instant::now() + GREETING).ok()?;
    let (start, room) = all.split_at(5);
    let room = key(room)?;
    match start.strip_prefix(HELLO)? {
        b"G" => Some((Caller::Guest, room)),
        b"C" => (room == HALL).then_some((Caller::Chat, room)),
        b"H" => {
            let build = Builder::new(PATTERN.parse().ok()?).prologue(PROLOGUE).ok()?;
            let mut shake = build.remote_public_key(&room).ok()?.build_initiator().ok()?;
            let mut asks = [0; 128];
            asks[0] = THERE;
            let n = shake.write_message(&[], &mut asks[1..]).ok()?;
            stream.write_all(&asks[..=n]).ok()?;
            let mut proof = [0; PROOF];
            fill(stream, &mut proof, Instant::now() + GREETING).ok()?;
            shake.read_message(&proof, &mut [0; 64]).ok()?;
            Some((Caller::Host, room))
        }
        _ => None,
    }
}

/// For the relay: whether the PC that waits is still there.
pub fn there(mut stream: &TcpStream) -> bool {
    stream.write_all(&[THERE]).is_ok() && matches!(one(stream, PATIENCE), Ok(THERE))
}
