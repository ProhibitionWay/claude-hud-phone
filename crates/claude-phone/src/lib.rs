//! The line to Claude HUD on the PC, for the phone app (`android/lib/line.dart`). Text goes both ways as JSON.
//! And its looks, so that both draw the same.

mod picture;

use claude_line::{Invitation, Line, News, PHONE, Peer, Route};
use serde_json::{Value, json};
use std::{
    ffi::{CStr, CString, c_char},
    ptr,
};

pub struct Call {
    line: Line,
    /// While it is being paired: what is known of the peer so far.
    pairs: Option<(Invitation, [u8; 32])>,
}

fn name(way: Route) -> &'static str {
    match way {
        Route::Near => "Same network",
        Route::Tailscale => "Tailscale",
        Route::Relay => "Server",
    }
}

impl Call {
    /// `{"code": ..}` from the screen of the PC, or `{"peer": ..}` as `news` gave it.
    pub fn start(what: &Value, wake: impl Fn() + Send + Sync + 'static) -> Option<Call> {
        if let Some(code) = what["code"].as_str() {
            let invitation = Invitation::read(code)?;
            let (line, own) = Line::accept_for(PHONE, &invitation, wake)?;
            return Some(Call { line, pairs: Some((invitation, own)) });
        }
        let peer = Peer::read(&what["peer"]).filter(|p| !p.hosts)?;
        Some(Call { line: Line::again_for(PHONE, &peer, wake), pairs: None })
    }

    pub fn news(&self) -> Option<Value> {
        Some(match self.line.news()? {
            News::Listens => return self.news(),
            News::There => {
                let way = self.line.tried().into_iter().find(|t| t.1.is_empty());
                json!({"t": "there", "way": way.map(|w| name(w.0))})
            }
            News::Gone => json!({"t": "gone"}),
            News::Failed(why) => {
                let tried: Vec<_> =
                    self.line.tried().iter().map(|(way, how)| format!("{}: {how}", name(*way))).collect();
                json!({"t": "failed", "why": why, "tried": tried})
            }
            News::Heard(v) => json!({"t": "heard", "what": v}),
            News::Number { number, theirs, secret } => {
                let (invitation, own) = self.pairs.as_ref()?;
                let peer = Peer { hosts: false, address: invitation.address.clone(), own: *own, theirs, secret };
                json!({"t": "number", "number": number, "peer": peer.written()})
            }
        })
    }

    pub fn say(&self, what: Value) -> bool {
        self.line.say(what)
    }
}

/// # Safety
/// `text` is null or a text that ends with a zero.
unsafe fn read(text: *const c_char) -> Option<Value> {
    if text.is_null() {
        return None;
    }
    serde_json::from_slice(unsafe { CStr::from_ptr(text) }.to_bytes()).ok()
}

/// Null: what was given is no code and no peer. `wake` is called from other threads when there is news, also after the end.
///
/// # Safety
/// `what` is a text that ends with a zero; `wake` stays callable as long as the program runs.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phone_start(what: *const c_char, wake: extern "C" fn()) -> *mut Call {
    let call = unsafe { read(what) }.and_then(|w| Call::start(&w, move || wake()));
    call.map_or(ptr::null_mut(), |c| Box::into_raw(Box::new(c)))
}

/// The next news, to be given back to `phone_free`. Null: there is none.
///
/// # Safety
/// `call` is from `phone_start` and was not ended.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phone_news(call: *const Call) -> *mut c_char {
    let news = unsafe { call.as_ref() }.and_then(Call::news);
    news.and_then(|n| CString::new(n.to_string()).ok()).map_or(ptr::null_mut(), CString::into_raw)
}

/// Whether it is on its way.
///
/// # Safety
/// As `phone_news` and `phone_start`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phone_say(call: *const Call, what: *const c_char) -> bool {
    unsafe { call.as_ref().zip(read(what)) }.is_some_and(|(c, w)| c.say(w))
}

/// # Safety
/// `text` is from `phone_news`, once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phone_free(text: *mut c_char) {
    if !text.is_null() {
        drop(unsafe { CString::from_raw(text) });
    }
}

/// # Safety
/// `call` is from `phone_start`, once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phone_end(call: *mut Call) {
    if !call.is_null() {
        drop(unsafe { Box::from_raw(call) });
    }
}
