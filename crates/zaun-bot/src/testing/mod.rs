//! A fake host for native tests (not in a component): the SDK's objects, managers, interactions
//! and [`EventHandler`](crate::EventHandler) dispatch call it instead of the WIT imports. It
//! records every call, in order, and answers what the test queued with [`answer`]; without one,
//! a call that returns nothing succeeds, a list is empty, and a record is `NOT_FOUND`.
//!
//! ```
//! use zaun_bot::testing;
//! use zaun_bot::types::{Mentions, Message};
//! # let message = Message { message_id: "M1".into(), channel_id: "C1".into(), sequence: 1,
//! #   author_id: "A".into(), created_at: 0, edited_at: None, content: "!ping".into(),
//! #   embeds: vec![], components: vec![], flags: 0, reply_to: None,
//! #   mentions: Mentions { everyone: false, members: vec![], roles: vec![] },
//! #   attachments: vec![], interaction: None };
//! testing::reset();
//! testing::answer("messages.send", Ok::<_, zaun_bot::types::HostError>("M2".to_owned()));
//! assert_eq!(message.reply("pong").unwrap(), "M2");
//! let calls = testing::calls();
//! assert_eq!(calls[0].name, "messages.send");
//! assert!(calls[0].args[1].contains("pong"));
//! ```
//!
//! Each test thread has its own fake host. [`crate::raw`] stays the real imports: a native
//! call through it still panics.

#[doc(hidden)]
pub mod fake;
mod fake_admin;

use std::any::Any;
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};

use crate::types::HostError;

/// One host call: `interface.function` (Rust names: `voice_moderation.move_`) and its
/// arguments, each as `{:?}` prints it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    /// `messages.send`, `community.kick`, …
    pub name: &'static str,
    /// The arguments, in order, `Debug`-formatted.
    pub args: Vec<String>,
}

#[derive(Default)]
struct Fake {
    calls: Vec<Call>,
    answers: HashMap<String, VecDeque<Box<dyn Any>>>,
}

std::thread_local! {
    static FAKE: RefCell<Fake> = RefCell::new(Fake::default());
}

/// Forgets every call and queued answer.
pub fn reset() {
    FAKE.with_borrow_mut(|f| *f = Fake::default());
}

/// Queues `value` as the next answer to `name` (`"messages.get"`). Its type must be the
/// function's return type exactly (`Result<Message, HostError>`), or it is ignored.
pub fn answer<T: 'static>(name: &str, value: T) {
    FAKE.with_borrow_mut(|f| {
        f.answers
            .entry(name.to_owned())
            .or_default()
            .push_back(Box::new(value));
    });
}

/// Takes the calls made since the last `calls()` or [`reset`].
#[must_use]
pub fn calls() -> Vec<Call> {
    FAKE.with_borrow_mut(|f| std::mem::take(&mut f.calls))
}

/// Takes the calls and keeps only their names.
#[must_use]
pub fn call_names() -> Vec<&'static str> {
    calls().into_iter().map(|c| c.name).collect()
}

pub(crate) fn record<T: 'static>(name: &'static str, args: Vec<String>) -> Option<T> {
    FAKE.with_borrow_mut(|f| {
        f.calls.push(Call { name, args });
        let queued = f.answers.get_mut(name)?.pop_front()?;
        queued.downcast::<T>().ok().map(|b| *b)
    })
}

pub(crate) fn missing(name: &str) -> HostError {
    HostError {
        code: "NOT_FOUND".to_owned(),
        detail: Some(format!("fake host: no answer queued for {name}")),
        retry_after_ms: None,
    }
}

/// Declares fake host functions: each records its call and returns the queued answer, or the
/// given default.
macro_rules! fake_fns {
    ($iface:literal: $( fn $name:ident($($arg:ident: $ty:ty),*) -> $ret:ty = $default:expr; )*) => {
        $(
            #[allow(missing_docs, clippy::missing_errors_doc)]
            pub fn $name($($arg: $ty),*) -> $ret {
                const NAME: &str = concat!($iface, ".", stringify!($name));
                $crate::testing::record::<$ret>(NAME, vec![$(format!("{:?}", $arg)),*])
                    .unwrap_or_else(|| $default(NAME))
            }
        )*
    };
}
pub(crate) use fake_fns;

/// Defaults: success with nothing, an empty list, or no record.
pub(crate) mod default {
    use crate::types::HostError;

    pub fn unit(_: &str) -> Result<(), HostError> {
        Ok(())
    }
    pub fn empty<T>(_: &str) -> Result<Vec<T>, HostError> {
        Ok(Vec::new())
    }
    pub fn none<T>(_: &str) -> Result<Option<T>, HostError> {
        Ok(None)
    }
    pub fn missing<T>(name: &str) -> Result<T, HostError> {
        Err(super::missing(name))
    }
    pub fn id(_: &str) -> Result<String, HostError> {
        Ok("FAKE".to_owned())
    }
}
