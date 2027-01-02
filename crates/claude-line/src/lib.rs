//! The line between two apps, without anybody in between, or over a relay that can't read it ([`relay`]).
//! The one who invites listens on a port, the other calls.
//! All of it goes through the Noise protocol (`XKpsk0`): already the first message can only be made with the secret of the
//! invitation and is only for the key in it, so whoever has no invitation gets no answer at all.
//! Then both work out a number for the owners to compare. The one who invites has to settle its part before it sees the other's
//! (`commit`), so somebody in between has one guess among a million millions, and can't try until the numbers fit.

pub mod relay;

use relay::Room;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use snow::{Builder, HandshakeState, StatelessTransportState};
use std::{
    io::{self, Read, Write},
    net::{IpAddr, Ipv4Addr, Shutdown, TcpListener, TcpStream, UdpSocket},
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel},
    },
    thread,
    time::{Duration, Instant},
};

const PATTERN: &str = "Noise_XKpsk0_25519_ChaChaPoly_SHA256";

/// What a line is for. Two that are for something else never understand each other.
#[derive(Clone, Copy)]
pub struct Talk {
    prologue: &'static [u8],
    /// The longest message, in bytes.
    longest: usize,
}

/// More than a request with all its conditions needs.
pub const CHAT: Talk = Talk { prologue: b"claude-hud secure chat 1", longest: 256 * 1024 };
/// With the pictures that go along.
pub const PHONE: Talk = Talk { prologue: b"claude-hud phone 1", longest: 24 * 1024 * 1024 };

/// So long a stranger may take to say something that is right.
const GREETING: Duration = Duration::from_secs(10);
/// So many are heard at the same time before they are known.
const STRANGERS: usize = 8;
const PING: Duration = Duration::from_secs(20);
const SILENCE: Duration = Duration::from_secs(60);
const AGAIN: Duration = Duration::from_secs(if cfg!(test) { 1 } else { 10 });
/// Calls that wait at a relay, so that two phones can come at once.
const SPARES: usize = 2;
/// Of one piece on the line, without what the encryption adds.
const PIECE: usize = 60_000;

pub type Key = [u8; 32];

pub fn random<const N: usize>() -> Option<[u8; N]> {
    let mut all = [0; N];
    getrandom::fill(&mut all).ok()?;
    Some(all)
}

fn hash(parts: &[&[u8]]) -> Key {
    let mut h = Sha256::new();
    for part in parts {
        // With the length, so that no two lists of parts look the same.
        h.update((part.len() as u64).to_be_bytes());
        h.update(part);
    }
    h.finalize().into()
}

fn key(from: &[u8]) -> Option<Key> {
    from.try_into().ok()
}

/// A key that was written with 64 digits.
pub fn unhex(text: &str) -> Option<Key> {
    let text = Some(text).filter(|t| t.len() == 64 && t.bytes().all(|b| b.is_ascii_hexdigit()))?;
    let all: Option<Vec<u8>> = (0..32).map(|i| u8::from_str_radix(&text[i * 2..i * 2 + 2], 16).ok()).collect();
    key(&all?)
}

/// What the one who invites gives to the other.
#[derive(Clone, PartialEq, Debug)]
pub struct Invitation {
    /// Where to call, with the port.
    pub address: String,
    /// The key of the one who invites.
    pub key: Key,
    pub secret: [u8; 16],
}

const LETTERS: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

impl Invitation {
    pub fn written(&self) -> String {
        let mut all = vec![1];
        all.extend(self.key);
        all.extend(self.secret);
        all.extend(self.address.as_bytes());
        let check = hash(&[&all]);
        all.extend(&check[..4]);
        let (mut text, mut bits, mut have) = (String::new(), 0_u32, 0);
        for byte in all {
            (bits, have) = (bits << 8 | u32::from(byte), have + 8);
            while have >= 5 {
                have -= 5;
                text.push(LETTERS[(bits >> have & 31) as usize] as char);
            }
            bits &= (1 << have) - 1;
        }
        if have > 0 {
            text.push(LETTERS[(bits << (5 - have) & 31) as usize] as char);
        }
        let groups: Vec<_> = text.as_bytes().chunks(6).map(|c| String::from_utf8_lossy(c).into_owned()).collect();
        groups.join("-")
    }

    /// Small letters, spaces and new lines do not matter. `None`: something is missing or wrong in it.
    pub fn read(text: &str) -> Option<Invitation> {
        let (mut all, mut bits, mut have) = (Vec::new(), 0_u32, 0);
        for c in text.bytes().filter(u8::is_ascii_alphanumeric).take(1000) {
            let at = LETTERS.iter().position(|l| *l == c.to_ascii_uppercase())?;
            (bits, have) = (bits << 5 | at as u32, have + 5);
            if have >= 8 {
                have -= 8;
                all.push((bits >> have & 255) as u8);
            }
            bits &= (1 << have) - 1;
        }
        let (rest, check) = all.split_at_checked(all.len().checked_sub(4)?)?;
        let (1, rest) = rest.split_first().filter(|_| hash(&[rest])[..4] == *check)? else { return None };
        let (own, rest) = rest.split_at_checked(32)?;
        let (secret, address) = rest.split_at_checked(16)?;
        let address = String::from_utf8(address.to_vec()).ok().filter(|a| !a.is_empty())?;
        Some(Invitation { address, key: key(own)?, secret: secret.try_into().ok()? })
    }
}

/// All that is needed to find each other again. Made for one person, and for nobody else.
#[derive(Clone, PartialEq)]
pub struct Peer {
    /// This PC listens.
    pub hosts: bool,
    /// Where this PC calls, or where it can be called.
    pub address: String,
    pub own: Key,
    pub theirs: Key,
    pub secret: Key,
}

impl Peer {
    pub fn written(&self) -> Value {
        let hex = |k: &Key| k.iter().map(|b| format!("{b:02x}")).collect::<String>();
        json!({"hosts": self.hosts, "address": self.address, "own": hex(&self.own), "theirs": hex(&self.theirs),
            "secret": hex(&self.secret)})
    }

    pub fn read(v: &Value) -> Option<Peer> {
        let hex = |name: &str| unhex(v[name].as_str()?);
        Some(Peer {
            hosts: v["hosts"].as_bool()?,
            address: v["address"].as_str()?.into(),
            own: hex("own")?,
            theirs: hex("theirs")?,
            secret: hex("secret")?,
        })
    }
}

/// Who may come in, or who is called.
#[derive(Clone)]
enum Access {
    /// Whoever has the secret of the invitation, once. `theirs`: the key in it, for the one who calls.
    Invited {
        own: Key,
        theirs: Option<Key>,
        secret: Key,
    },
    Known(Peer),
}

impl Access {
    fn invited(own: Key, theirs: Option<Key>, secret: &[u8; 16]) -> Access {
        Access::Invited { own, theirs, secret: hash(&[b"invitation", secret]) }
    }

    fn keys(&self) -> (&Key, Option<&Key>, &Key) {
        match self {
            Access::Invited { own, theirs, secret } => (own, theirs.as_ref(), secret),
            Access::Known(p) => (&p.own, Some(&p.theirs), &p.secret),
        }
    }
}

/// The ways to another app, in the order in which they are tried.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Route {
    /// The same network, or an address that was given by hand.
    Near,
    Tailscale,
    Relay,
}

fn of_tailscale(a: Ipv4Addr) -> bool {
    a.octets()[0] == 100 && (64..128).contains(&a.octets()[1])
}

impl Route {
    fn of(address: &str) -> Route {
        let ip = address.rsplit_once(':').and_then(|a| a.0.parse().ok());
        match () {
            () if address.contains('/') => Route::Relay,
            () if ip.is_some_and(of_tailscale) => Route::Tailscale,
            () => Route::Near,
        }
    }

    /// Whether this device is in Tailscale: then it would call from an address of it. Nothing is sent for this.
    fn has_tailscale(address: &str) -> bool {
        let from = UdpSocket::bind("0.0.0.0:0").and_then(|s| s.connect(address).and_then(|()| s.local_addr()));
        from.is_ok_and(|a| matches!(a.ip(), IpAddr::V4(a) if of_tailscale(a)))
    }
}

#[derive(Debug, PartialEq)]
pub enum News {
    /// It listens now.
    Listens,
    /// Somebody with the invitation: the number to compare, and the secret for later. Nothing counts before both owners said yes.
    Number {
        number: String,
        theirs: Key,
        secret: Key,
    },
    /// The person this line is for is there.
    There,
    Heard(Value),
    /// What was there is gone.
    Gone,
    /// It did not work. Lines to a known person go on trying.
    Failed(String),
}

/// What is connected at the moment: the way out, and its number.
#[derive(Default)]
struct Now {
    out: Option<SyncSender<Value>>,
    stream: Option<TcpStream>,
    number: u64,
}

struct Shared {
    news: SyncSender<(u64, News)>,
    now: Mutex<Now>,
    stop: AtomicBool,
    /// The invitation was used.
    used: AtomicBool,
    strangers: AtomicUsize,
    talk: Talk,
    /// How the last call went, by its ways.
    tried: Mutex<Vec<(Route, &'static str)>>,
    wake: Box<dyn Fn() + Send + Sync>,
}

impl Shared {
    fn tell(&self, number: u64, news: News) -> bool {
        let sent = self.news.send((number, news)).is_ok();
        (self.wake)();
        sent
    }

    fn now(&self) -> std::sync::MutexGuard<'_, Now> {
        self.now.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    fn sleep(&self, time: Duration) {
        let end = Instant::now() + time;
        while !self.stopped() && Instant::now() < end {
            thread::sleep(Duration::from_millis(50));
        }
    }
}

pub struct Line {
    shared: Arc<Shared>,
    news: Receiver<(u64, News)>,
}

impl Line {
    fn new(talk: Talk, wake: impl Fn() + Send + Sync + 'static) -> Line {
        let (tx, news) = sync_channel(64);
        let shared = Shared {
            news: tx,
            now: Mutex::default(),
            stop: AtomicBool::new(false),
            used: AtomicBool::new(false),
            strangers: AtomicUsize::new(0),
            talk,
            tried: Mutex::default(),
            wake: Box::new(wake),
        };
        Line { shared: Arc::new(shared), news }
    }

    /// Makes an invitation for whoever calls this address, and waits so long for them on the port.
    pub fn invite(
        address: String,
        port: u16,
        time: Duration,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Option<(Line, Invitation, Key)> {
        let pair = Builder::new(PATTERN.parse().ok()?).generate_keypair().ok()?;
        let (own, key, secret) = (key(&pair.private)?, key(&pair.public)?, random()?);
        let line = Line::new(CHAT, wake);
        line.listen(place(&address), port, Access::invited(own, None, &secret), Some(Instant::now() + time));
        Some((line, Invitation { address, key, secret }, own))
    }

    /// Calls the one who invited, once.
    pub fn accept(invitation: &Invitation, wake: impl Fn() + Send + Sync + 'static) -> Option<(Line, Key)> {
        Line::accept_for(CHAT, invitation, wake)
    }

    pub fn accept_for(
        talk: Talk,
        invitation: &Invitation,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Option<(Line, Key)> {
        let own = key(&Builder::new(PATTERN.parse().ok()?).generate_keypair().ok()?.private)?;
        let line = Line::new(talk, wake);
        line.call(invitation.address.clone(), Access::invited(own, Some(invitation.key), &invitation.secret), false);
        Some((line, own))
    }

    /// To the person who is known already, again and again.
    pub fn again(peer: &Peer, wake: impl Fn() + Send + Sync + 'static) -> Line {
        Line::again_for(CHAT, peer, wake)
    }

    pub fn again_for(talk: Talk, peer: &Peer, wake: impl Fn() + Send + Sync + 'static) -> Line {
        let line = Line::new(talk, wake);
        if peer.hosts {
            line.listen(place(&peer.address), port_of(&peer.address).unwrap_or(0), Access::Known(peer.clone()), None);
        } else {
            line.call(peer.address.clone(), Access::Known(peer.clone()), true);
        }
        line
    }

    fn listen(&self, place: &'static str, port: u16, access: Access, until: Option<Instant>) {
        let shared = self.shared.clone();
        thread::spawn(move || {
            let listener = loop {
                match TcpListener::bind((place, port)).and_then(|l| l.set_nonblocking(true).map(|()| l)) {
                    Ok(l) => break l,
                    Err(e) => {
                        let failed = News::Failed(format!("Port {port} can't be used on this PC: {e}"));
                        if !shared.tell(0, failed) || until.is_some() {
                            return;
                        }
                        shared.sleep(AGAIN);
                        if shared.stopped() {
                            return;
                        }
                    }
                }
            };
            shared.tell(0, News::Listens);
            while !shared.stopped() && !shared.used.load(Ordering::Relaxed) {
                if until.is_some_and(|u| Instant::now() > u) {
                    shared.tell(0, News::Failed("The time is over and nobody used the invitation.".into()));
                    return;
                }
                let Ok((stream, _)) = listener.accept() else {
                    thread::sleep(Duration::from_millis(100));
                    continue;
                };
                if shared.strangers.fetch_add(1, Ordering::Relaxed) >= STRANGERS {
                    shared.strangers.fetch_sub(1, Ordering::Relaxed);
                    continue;
                }
                let (shared, access) = (shared.clone(), access.clone());
                thread::spawn(move || {
                    // On Windows it takes this over from the one that listens.
                    let met = stream
                        .set_nonblocking(false)
                        .ok()
                        .and_then(|()| greet(&stream, &[(&access, shared.talk)], true));
                    shared.strangers.fetch_sub(1, Ordering::Relaxed);
                    // Whoever is wrong hears nothing: the line is just closed.
                    if let Some((_, met)) = met {
                        serve(&shared, stream, &access, met, true);
                    }
                });
            }
        });
    }

    fn call(&self, address: String, access: Access, again: bool) {
        let shared = self.shared.clone();
        thread::spawn(move || {
            while !shared.stopped() {
                // More than one, with commas between them: at home, on the way, over a relay.
                let mut all: Vec<(Route, &str)> = address.split(',').map(|a| (Route::of(a), a)).collect();
                all.sort_by_key(|a| a.0);
                let several = all.len() > 1;
                let tried = |route, how| {
                    let mut all = shared.tried.lock().unwrap_or_else(PoisonError::into_inner);
                    all.retain(|t| t.0 != route);
                    all.push((route, how));
                };
                shared.tried.lock().unwrap_or_else(PoisonError::into_inner).clear();
                let mut why = "Nobody can be reached at the address. The other app has to be open, and its port open in the router.";
                for (route, one) in all {
                    if shared.stopped() {
                        return;
                    }
                    let (at, room) = relay::read(one).map_or((one, None), |(at, room)| (at, Some(room)));
                    if route == Route::Tailscale && several && !Route::has_tailscale(at) {
                        tried(route, "not on this device");
                        continue;
                    }
                    let time = match route {
                        _ if !several => 8,
                        // Whoever is in the same network answers at once.
                        Route::Near => 2,
                        Route::Tailscale => 4,
                        Route::Relay => 8,
                    };
                    let Some(stream) = relay::connect(at, Duration::from_secs(time)) else {
                        tried(route, "no answer");
                        continue;
                    };
                    if let Some(room) = room
                        && let Err(no) = relay::knock(&stream, &room)
                    {
                        why = no;
                        tried(route, no);
                        continue;
                    }
                    // At another place somebody else can have the address of home: then the next one is tried.
                    if let Some((_, met)) = greet(&stream, &[(&access, shared.talk)], false) {
                        tried(route, "");
                        serve(&shared, stream, &access, met, false);
                        why = "";
                        break;
                    }
                    tried(route, "it does not know this device");
                    why = if again {
                        "The other app does not answer. If the other person has ended this chat, disconnect here too."
                    } else {
                        "No answer. The invitation is wrong, too old, or was used already."
                    };
                }
                if !why.is_empty() && !shared.tell(0, News::Failed(why.into())) || !again {
                    return;
                }
                // One that was there and broke off is called again at once.
                shared.sleep(if why.is_empty() { Duration::from_millis(500) } else { AGAIN });
            }
        });
    }

    /// How the last call went on each way it has tried. An empty text: this one worked.
    pub fn tried(&self) -> Vec<(Route, &'static str)> {
        self.shared.tried.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// What has happened since the last time.
    pub fn news(&self) -> Option<News> {
        loop {
            let (number, news) = self.news.try_recv().ok()?;
            // From a connection that another one has replaced.
            if number == 0 || number == self.shared.now().number {
                return Some(news);
            }
        }
    }

    /// Whether it is on its way.
    pub fn say(&self, what: Value) -> bool {
        let mut now = self.shared.now();
        let sent = now.out.as_ref().is_some_and(|out| out.try_send(what).is_ok());
        if !sent {
            now.out = None;
        }
        sent
    }

    /// Ends what is connected now; what was said before still goes out.
    pub fn hang_up(&self) {
        self.shared.now().out = None;
    }
}

impl Drop for Line {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
        self.hang_up();
    }
}

/// Somebody who may come in through a [`Port`], and until when.
struct Guest {
    access: Access,
    shared: Arc<Shared>,
    until: Option<Instant>,
}

#[derive(Default)]
struct Open {
    stop: AtomicBool,
    guests: Mutex<Vec<Guest>>,
    strangers: AtomicUsize,
    /// Why it does not listen, by its place.
    problems: Mutex<Vec<(IpAddr, String)>>,
    /// How it is with the relay. `None`: it waits there.
    relay: Mutex<Option<String>>,
}

impl Open {
    fn guests(&self) -> std::sync::MutexGuard<'_, Vec<Guest>> {
        self.guests.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Those that are still wanted.
    fn welcome(&self) -> Vec<(Access, Arc<Shared>)> {
        let mut all = self.guests();
        all.retain(|g| {
            let late = g.until.is_some_and(|u| Instant::now() > u);
            let used = g.shared.used.load(Ordering::Relaxed);
            if late && !used {
                // Not `tell`: nobody may read it any more, and this must not wait.
                let _ = g.shared.news.try_send((0, News::Failed("The time is over and nobody used the code.".into())));
                (g.shared.wake)();
            }
            !late && !used && !g.shared.stopped()
        });
        all.iter().map(|g| (g.access.clone(), g.shared.clone())).collect()
    }

    fn listen(self: &Arc<Self>, place: IpAddr, port: u16) {
        let say = |problem: Option<String>| {
            let mut all = self.problems.lock().unwrap_or_else(PoisonError::into_inner);
            all.retain(|p| p.0 != place);
            all.extend(problem.map(|p| (place, p)));
        };
        while !self.stop.load(Ordering::Relaxed) {
            let listener = match TcpListener::bind((place, port)).and_then(|l| l.set_nonblocking(true).map(|()| l)) {
                Ok(l) => l,
                Err(e) => {
                    say(Some(e.to_string()));
                    let end = Instant::now() + AGAIN;
                    while !self.stop.load(Ordering::Relaxed) && Instant::now() < end {
                        thread::sleep(Duration::from_millis(50));
                    }
                    continue;
                }
            };
            say(None);
            while !self.stop.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => self.meet(stream),
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                        self.welcome();
                        thread::sleep(Duration::from_millis(100));
                    }
                    // One who was gone before we took them, or this address is not there any more.
                    Err(_) => {
                        thread::sleep(Duration::from_millis(500));
                        break;
                    }
                }
            }
        }
    }

    /// Waits at a relay. A phone that comes takes the connection, then the next one is made.
    fn attend(self: &Arc<Self>, room: &Room, told: bool) {
        let say = |how: Option<&str>| {
            if !told {
                return;
            }
            *self.relay.lock().unwrap_or_else(PoisonError::into_inner) = how.map(str::to_owned);
        };
        let stopped = || self.stop.load(Ordering::Relaxed);
        let mut pause = AGAIN;
        while !stopped() {
            let settled = std::cell::Cell::new(false);
            let how = relay::connect(&room.relay, GREETING).ok_or("The relay can't be reached.").and_then(|stream| {
                let settle = || {
                    settled.set(true);
                    say(None);
                };
                relay::wait(&stream, room, settle, stopped).map(|()| stream)
            });
            if settled.get() {
                pause = AGAIN;
            }
            match how {
                Ok(stream) => self.meet(stream),
                Err(why) => {
                    say(Some(why));
                    let end = Instant::now() + pause;
                    while !stopped() && Instant::now() < end {
                        thread::sleep(Duration::from_millis(50));
                    }
                    // A relay that is down is not called more and more.
                    pause = (pause * 2).min(AGAIN * 6);
                }
            }
        }
    }

    fn meet(self: &Arc<Self>, stream: TcpStream) {
        if self.strangers.fetch_add(1, Ordering::Relaxed) >= STRANGERS {
            self.strangers.fetch_sub(1, Ordering::Relaxed);
            return;
        }
        let open = self.clone();
        thread::spawn(move || {
            let all = open.welcome();
            let who: Vec<_> = all.iter().map(|(access, shared)| (access, shared.talk)).collect();
            let met = stream.set_nonblocking(false).ok().and_then(|()| greet(&stream, &who, true));
            open.strangers.fetch_sub(1, Ordering::Relaxed);
            // Whoever is wrong hears nothing. One that was removed meanwhile does not come in either.
            if let Some((at, met)) = met
                && !all[at].1.stopped()
            {
                serve(&all[at].1, stream, &all[at].0, met, true);
            }
        });
    }
}

/// One port for several who may come in, each with a [`Line`] of their own. It listens only on the addresses it is given.
pub struct Port {
    open: Arc<Open>,
    /// One for each place it listens at.
    listeners: Vec<thread::JoinHandle<()>>,
}

impl Port {
    pub fn open(places: &[IpAddr], port: u16) -> Port {
        let open = Arc::new(Open::default());
        let listen = |place| {
            let open = open.clone();
            thread::spawn(move || open.listen(place, port))
        };
        let listeners = places.iter().copied().map(listen).collect();
        Port { open, listeners }
    }

    /// Also over a relay, for those who can't come to the port.
    pub fn relay(&self, room: &Room) {
        *self.open.relay.lock().unwrap_or_else(PoisonError::into_inner) = Some("Calling the relay…".into());
        for _ in 0..SPARES {
            let (open, room) = (self.open.clone(), room.clone());
            thread::spawn(move || open.attend(&room, true));
        }
    }

    /// A second relay to wait at, while phones move from one to another. Nothing is said about it: the one of
    /// [`Port::relay`] is what counts.
    pub fn relay_too(&self, room: &Room) {
        for _ in 0..SPARES {
            let (open, room) = (self.open.clone(), room.clone());
            thread::spawn(move || open.attend(&room, false));
        }
    }

    /// Why nobody can come over the relay. `None`: all is well, or there is none.
    pub fn relay_problem(&self) -> Option<String> {
        self.open.relay.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Why it does not listen somewhere.
    pub fn problems(&self) -> Vec<(IpAddr, String)> {
        self.open.problems.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// `address`: what the invitation says. Dropping the line takes the invitation back.
    pub fn invite(
        &self,
        talk: Talk,
        address: String,
        time: Duration,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Option<(Line, Invitation, Key)> {
        let pair = Builder::new(PATTERN.parse().ok()?).generate_keypair().ok()?;
        let (own, key, secret) = (key(&pair.private)?, key(&pair.public)?, random()?);
        let line = Line::new(talk, wake);
        self.let_in(&line, Access::invited(own, None, &secret), Some(Instant::now() + time));
        Some((line, Invitation { address, key, secret }, own))
    }

    /// Somebody who is known. Dropping the line ends it at once, and they do not come in again.
    pub fn expect(&self, talk: Talk, peer: &Peer, wake: impl Fn() + Send + Sync + 'static) -> Line {
        let line = Line::new(talk, wake);
        self.let_in(&line, Access::Known(peer.clone()), None);
        line
    }

    fn let_in(&self, line: &Line, access: Access, until: Option<Instant>) {
        self.open.guests().push(Guest { access, shared: line.shared.clone(), until });
    }
}

impl Drop for Port {
    fn drop(&mut self) {
        self.open.stop.store(true, Ordering::Relaxed);
        // The ports are free when this returns: an app that hangs while it ends would else keep them for good.
        for listener in self.listeners.drain(..) {
            let _ = listener.join();
        }
    }
}

/// Two apps on the same PC need nobody from outside.
fn place(address: &str) -> &'static str {
    if address.starts_with("127.0.0.1:") { "127.0.0.1" } else { "0.0.0.0" }
}

pub fn port_of(address: &str) -> Option<u16> {
    address.rsplit_once(':')?.1.parse().ok().filter(|p| *p > 0)
}

/// Reads until the buffer is full or it is too late.
fn fill(mut stream: &TcpStream, buffer: &mut [u8], end: Instant) -> io::Result<()> {
    let mut at = 0;
    while at < buffer.len() {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        stream.set_read_timeout(Some(left))?;
        match stream.read(&mut buffer[at..])? {
            0 => return Err(io::ErrorKind::UnexpectedEof.into()),
            n => at += n,
        }
    }
    Ok(())
}

/// Two who have proved to each other who they are.
struct Met {
    line: StatelessTransportState,
    theirs: Key,
    hash: Vec<u8>,
}

/// Which of them it is, for the one who listens: whose secret fits the first message.
fn greet(stream: &TcpStream, all: &[(&Access, Talk)], hosts: bool) -> Option<(usize, Met)> {
    stream.set_write_timeout(Some(GREETING)).ok()?;
    let _ = stream.set_nodelay(true);
    let end = Instant::now() + GREETING;
    let build = |(access, talk): &(&Access, Talk)| {
        let (own, theirs, secret) = access.keys();
        let build = Builder::new(PATTERN.parse().ok()?).prologue(talk.prologue).ok()?;
        let build = build.local_private_key(own).ok()?.psk(0, secret).ok()?;
        if hosts { build.build_responder().ok() } else { build.remote_public_key(theirs?).ok()?.build_initiator().ok() }
    };
    // The sizes are fixed, so a stranger can't make this PC wait for more.
    let read = |size: usize| {
        let mut message = vec![0; size];
        fill(stream, &mut message, end).ok().map(|()| message)
    };
    let take =
        |shake: &mut HandshakeState, message: &[u8]| shake.read_message(message, &mut [0; 64]).ok().filter(|n| *n == 0);
    let write = |shake: &mut HandshakeState| {
        let mut message = [0; 128];
        let n = shake.write_message(&[], &mut message).ok()?;
        (&*stream).write_all(&message[..n]).ok()
    };
    let (at, shake) = if hosts {
        let first = read(48)?;
        let fits = |(at, one)| {
            let mut shake = build(one)?;
            take(&mut shake, &first).map(|_| (at, shake))
        };
        let (at, mut shake) = all.iter().enumerate().find_map(fits)?;
        write(&mut shake)?;
        take(&mut shake, &read(64)?)?;
        (at, shake)
    } else {
        let mut shake = build(all.first()?)?;
        write(&mut shake)?;
        take(&mut shake, &read(48)?)?;
        write(&mut shake)?;
        (0, shake)
    };
    let found = key(shake.get_remote_static()?)?;
    if all[at].0.keys().1.is_some_and(|t| *t != found) {
        return None;
    }
    let hash = shake.get_handshake_hash().to_vec();
    Some((at, Met { line: shake.into_stateless_transport_mode().ok()?, theirs: found, hash }))
}

/// One way of the line. Each piece has its own number, so none can be left out, repeated or put elsewhere.
struct Way<'a> {
    stream: &'a TcpStream,
    line: &'a StatelessTransportState,
    pieces: u64,
    longest: usize,
}

impl Way<'_> {
    fn write(&mut self, what: &[u8]) -> Option<()> {
        let mut pieces = what.chunks(PIECE).peekable();
        while let Some(piece) = pieces.next() {
            let mut plain = vec![u8::from(pieces.peek().is_some())];
            plain.extend(piece);
            let mut message = vec![0; plain.len() + 18];
            let n = self.line.write_message(self.pieces, &plain, &mut message[2..]).ok()?;
            self.pieces += 1;
            message[..2].copy_from_slice(&u16::try_from(n).ok()?.to_be_bytes());
            self.stream.write_all(&message[..n + 2]).ok()?;
        }
        Some(())
    }

    fn read(&mut self, time: Duration) -> Option<Vec<u8>> {
        let (end, mut all) = (Instant::now() + time, Vec::new());
        loop {
            let mut size = [0; 2];
            fill(self.stream, &mut size, end).ok()?;
            let mut message = vec![0; usize::from(u16::from_be_bytes(size))];
            fill(self.stream, &mut message, end).ok()?;
            let mut plain = vec![0; message.len()];
            let n = self.line.read_message(self.pieces, &message, &mut plain).ok()?;
            self.pieces += 1;
            let (more, piece) = plain[..n].split_first()?;
            all.extend(piece);
            if all.len() > self.longest {
                return None;
            }
            if *more == 0 {
                return Some(all);
            }
        }
    }
}

/// The number for the owners and the secret for later.
fn compare(met: &Met, out: &mut Way, back: &mut Way, hosts: bool) -> Option<(String, Key)> {
    let own: Key = random()?;
    let commit = |part: &Key| hash(&[b"commit", &met.hash, part]);
    let (host, guest) = if hosts {
        out.write(&commit(&own))?;
        let guest = key(&back.read(GREETING)?)?;
        out.write(&own)?;
        (own, guest)
    } else {
        let settled = key(&back.read(GREETING)?)?;
        out.write(&own)?;
        let host = key(&back.read(GREETING)?)?;
        if commit(&host) != settled {
            return None;
        }
        (host, own)
    };
    let mix = |what: &[u8]| hash(&[what, &met.hash, &host, &guest]);
    let n = mix(b"number").iter().take(8).fold(0_u64, |n, b| n << 8 | u64::from(*b)) % 1_000_000_000_000;
    let part = |by: u32| n / 1000_u64.pow(by) % 1000;
    Some((format!("{:03} {:03} {:03} {:03}", part(3), part(2), part(1), part(0)), mix(b"pair")))
}

/// Until the line ends.
fn serve(shared: &Arc<Shared>, stream: TcpStream, access: &Access, met: Met, hosts: bool) {
    static LAST: AtomicUsize = AtomicUsize::new(0);
    let invited = matches!(access, Access::Invited { .. });
    // Only the first one, also if two come at the same moment.
    if invited && shared.used.swap(true, Ordering::Relaxed) {
        return;
    }
    let mut out = Way { stream: &stream, line: &met.line, pieces: 0, longest: shared.talk.longest };
    let mut back = Way { stream: &stream, line: &met.line, pieces: 0, longest: shared.talk.longest };
    let first = if invited {
        let Some((number, secret)) = compare(&met, &mut out, &mut back, hosts) else {
            shared.tell(0, News::Failed("The connection broke off. Make a new invitation.".into()));
            return;
        };
        News::Number { number, theirs: met.theirs, secret }
    } else {
        News::There
    };
    let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
    let number = LAST.fetch_add(1, Ordering::Relaxed) as u64 + 1;
    let (tx, rx) = sync_channel::<Value>(1024);
    {
        let mut now = shared.now();
        if shared.stopped() {
            return;
        }
        let old = std::mem::replace(&mut *now, Now { out: Some(tx), stream: stream.try_clone().ok(), number });
        if let Some(old) = old.stream {
            let _ = old.shutdown(Shutdown::Both);
        }
    }
    shared.tell(number, first);
    let stream = &stream;
    thread::scope(|s| {
        s.spawn(move || {
            let mut out = out;
            loop {
                let what = match rx.recv_timeout(PING) {
                    Ok(what) => what,
                    Err(RecvTimeoutError::Timeout) => json!({"t": "ping"}),
                    Err(RecvTimeoutError::Disconnected) => break,
                };
                if out.write(what.to_string().as_bytes()).is_none() {
                    break;
                }
            }
            let _ = stream.shutdown(Shutdown::Both);
        });
        while let Some(text) = back.read(SILENCE) {
            let Ok(what) = serde_json::from_slice::<Value>(&text) else { break };
            if what["t"] == "ping" {
                // On a phone that sleeps our own clock stands still, and only what comes in wakes it.
                if !hosts && let Some(out) = &shared.now().out {
                    let _ = out.try_send(json!({"t": "ping"}));
                }
            } else if !shared.tell(number, News::Heard(what)) {
                break;
            }
        }
        let _ = stream.shutdown(Shutdown::Both);
        let mut now = shared.now();
        if now.number == number {
            (now.out, now.stream) = (None, None);
        } else {
            return;
        }
        drop(now);
        shared.tell(number, News::Gone);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wait(line: &Line) -> News {
        let end = Instant::now() + Duration::from_secs(15);
        loop {
            if let Some(news) = line.news() {
                return news;
            }
            assert!(Instant::now() < end, "no news");
            thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn a_closed_port_is_free_at_once() {
        let at = free();
        let port = Port::open(&[Ipv4Addr::LOCALHOST.into()], at);
        let end = Instant::now() + Duration::from_secs(5);
        while TcpStream::connect(("127.0.0.1", at)).is_err() {
            assert!(Instant::now() < end, "it never listened");
            thread::sleep(Duration::from_millis(20));
        }
        drop(port);
        TcpListener::bind(("127.0.0.1", at)).expect("still taken");
    }

    fn free() -> u16 {
        TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
    }

    fn invite() -> (Line, Invitation, Key) {
        let port = free();
        let made = Line::invite(format!("127.0.0.1:{port}"), port, Duration::from_secs(60), || {}).unwrap();
        assert_eq!(wait(&made.0), News::Listens);
        made
    }

    #[test]
    fn an_invitation_survives_being_typed_and_nothing_else() {
        let i = Invitation { address: "some.example.com:47823".into(), key: [7; 32], secret: [9; 16] };
        let text = i.written();
        assert_eq!(Invitation::read(&text).as_ref(), Some(&i));
        assert_eq!(Invitation::read(&format!(" {}\n", text.to_lowercase().replace('-', " "))), Some(i));
        for bad in ["", "ABC", &text[..text.len() - 8], &format!("B{}", &text[1..]), &"A".repeat(5000)] {
            assert!(Invitation::read(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn invited_compared_and_found_again() {
        let (host, invitation, own) = invite();
        let (guest, mine) = Line::accept(&Invitation::read(&invitation.written()).unwrap(), || {}).unwrap();
        let (News::Number { number: a, theirs: guest_key, secret: s }, News::Number { number: b, theirs, secret: t }) =
            (wait(&host), wait(&guest))
        else {
            panic!("no number")
        };
        assert_eq!((&a, s, theirs), (&b, t, invitation.key));
        assert_eq!(a.len(), 15);
        // Longer than one piece.
        let long = json!({"t": "x", "text": "ü\"".repeat(50_000)});
        assert!(guest.say(long.clone()) && guest.say(json!({"t": "y"})) && host.say(json!({"t": "z"})));
        assert_eq!(wait(&host), News::Heard(long));
        assert_eq!(wait(&host), News::Heard(json!({"t": "y"})));
        assert_eq!(wait(&guest), News::Heard(json!({"t": "z"})));
        // It is used up.
        let (third, _) = Line::accept(&invitation, || {}).unwrap();
        assert!(matches!(wait(&third), News::Failed(_)));
        drop(guest);
        assert_eq!(wait(&host), News::Gone);
        drop(host);
        let address = invitation.address.clone();
        let host = Peer { hosts: true, address: address.clone(), own, theirs: guest_key, secret: s };
        let guest = Peer { hosts: false, address, own: mine, theirs, secret: s };
        assert!(Peer::read(&host.written()) == Some(host.clone()));
        let one = Line::again(&host, || {});
        assert_eq!(wait(&one), News::Listens);
        // Somebody with the secret but another key, and one with the key but not the secret.
        let own = key(&Builder::new(PATTERN.parse().unwrap()).generate_keypair().unwrap().private).unwrap();
        for bad in [Peer { own, ..guest.clone() }, Peer { secret: [1; 32], ..guest.clone() }] {
            let bad = Line::again(&bad, || {});
            assert!(!matches!(wait(&bad), News::Heard(_)));
        }
        let two = Line::again(&guest, || {});
        assert_eq!((wait(&one), wait(&two)), (News::There, News::There));
        one.say(json!({"t": "back"}));
        assert_eq!(wait(&two), News::Heard(json!({"t": "back"})));
    }

    #[test]
    fn a_stranger_gets_no_answer() {
        let (host, invitation, _) = invite();
        let wrong = Invitation { secret: [0; 16], ..invitation.clone() };
        let other = Invitation { key: [5; 32], ..invitation.clone() };
        for bad in [wrong, other] {
            assert!(matches!(wait(&Line::accept(&bad, || {}).unwrap().0), News::Failed(_)));
        }
        for said in [&b"GET / HTTP/1.1\r\nHost: somebody\r\n\r\n                    "[..], &[0; 48]] {
            let mut stream = TcpStream::connect(&invitation.address).unwrap();
            stream.write_all(said).unwrap();
            let mut answer = Vec::new();
            let _ = stream.read_to_end(&mut answer);
            assert!(answer.is_empty());
        }
        assert!(host.news().is_none(), "the owner is not bothered, and the invitation still counts");
        let (guest, _) = Line::accept(&invitation, || {}).unwrap();
        assert!(matches!((wait(&host), wait(&guest)), (News::Number { .. }, News::Number { .. })));
    }

    #[test]
    fn several_phones_come_in_at_one_port_until_they_are_removed() {
        let at = free();
        let port = Port::open(&["127.0.0.1".parse().unwrap()], at);
        let pair = || {
            let address = format!("127.0.0.1:1,127.0.0.1:{at}");
            let (host, invitation, own) = port.invite(PHONE, address, Duration::from_secs(60), || {}).unwrap();
            let (guest, mine) = Line::accept_for(PHONE, &invitation, || {}).unwrap();
            let (News::Number { number: a, theirs, secret }, News::Number { number: b, .. }) =
                (wait(&host), wait(&guest))
            else {
                panic!("no number")
            };
            assert_eq!(a, b);
            // It counts once.
            let (third, _) = Line::accept_for(PHONE, &invitation, || {}).unwrap();
            assert!(matches!(wait(&third), News::Failed(_)));
            let host = Peer { hosts: true, address: String::new(), own, theirs, secret };
            (host, Peer { hosts: false, address: invitation.address, own: mine, theirs: invitation.key, secret })
        };
        let (one, two) = (pair(), pair());
        let (a, b) = (port.expect(PHONE, &one.0, || {}), port.expect(PHONE, &two.0, || {}));
        // The right keys on a line for something else.
        assert!(matches!(wait(&Line::again_for(CHAT, &one.1, || {})), News::Failed(_)));
        assert!(a.news().is_none());
        let (x, y) = (Line::again_for(PHONE, &one.1, || {}), Line::again_for(PHONE, &two.1, || {}));
        assert_eq!((wait(&a), wait(&b), wait(&x), wait(&y)), (News::There, News::There, News::There, News::There));
        assert!(y.say(json!({"t": "from two"})) && x.say(json!({"t": "from one"})));
        assert_eq!(
            (wait(&a), wait(&b)),
            (News::Heard(json!({"t": "from one"})), News::Heard(json!({"t": "from two"})))
        );
        drop(a);
        assert_eq!(wait(&x), News::Gone);
        assert!(matches!(wait(&x), News::Failed(_)), "a removed phone does not come in again");
        assert!(b.say(json!({"t": "still here"})));
        assert_eq!(wait(&y), News::Heard(json!({"t": "still here"})));
    }

    /// Somebody who has got hold of the invitation, and gives the guest one of their own.
    #[test]
    fn one_in_between_makes_two_different_numbers() {
        let (host, stolen, _) = invite();
        let (middle, own, _) = invite();
        let (to_host, _) = Line::accept(&stolen, || {}).unwrap();
        let (guest, _) = Line::accept(&own, || {}).unwrap();
        let (News::Number { number: a, .. }, News::Number { number: b, .. }) = (wait(&host), wait(&guest)) else {
            panic!("no number")
        };
        assert_ne!(a, b);
        drop((middle, to_host));
    }
}
