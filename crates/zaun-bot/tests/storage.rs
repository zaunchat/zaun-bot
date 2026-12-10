//! `kv::Store` and `Scheduler` over the in-memory backend and fake timers.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use zaun_bot::kv::{Memory, Store};
use zaun_bot::schedule::{Fired, NAMESPACE, Scheduler, Timers};
use zaun_bot::types::HostError;

#[test]
fn namespaces_text_and_counters() {
    let mem = Memory::new();
    let polls = Store::with_backend("polls", mem.clone());
    polls.set_str("last", "p1").unwrap();
    assert_eq!(polls.get_str("last").unwrap().as_deref(), Some("p1"));
    assert_eq!(polls.incr("made", 2).unwrap(), 2);
    assert_eq!(polls.incr("made", -1).unwrap(), 1);
    assert_eq!(polls.count("missing").unwrap(), 0);
    let votes = polls.scope("votes");
    votes.set("p1", b"x").unwrap();
    Store::with_backend("other", mem.clone())
        .set_str("k", "v")
        .unwrap();
    let keys: Vec<String> = mem.dump().into_iter().map(|(k, _)| k).collect();
    assert_eq!(
        keys,
        ["other:k", "polls:last", "polls:made", "polls:votes:p1"]
    );
    assert_eq!(polls.keys().unwrap(), ["last", "made", "votes:p1"]);
    assert_eq!(votes.keys().unwrap(), ["p1"]);
    assert_eq!(polls.clear().unwrap(), 3);
    assert_eq!(mem.dump().len(), 1);
}

#[test]
fn keys_follow_pages_past_a_thousand() {
    let s = Store::with_backend("n", Memory::new());
    for i in 0..2500 {
        s.set_str(&format!("{i:05}"), "").unwrap();
    }
    let keys = s.keys().unwrap();
    assert_eq!(keys.len(), 2500);
    assert_eq!(keys.last().map(String::as_str), Some("02499"));
}

#[cfg(feature = "json")]
#[test]
fn json_values() {
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq)]
    struct Settings {
        channel: Option<String>,
        limit: u32,
    }
    let s = Store::with_backend("", Memory::new());
    assert_eq!(s.load::<Settings>("settings").unwrap(), None);
    s.save(
        "settings",
        &Settings {
            channel: Some("C".into()),
            limit: 3,
        },
    )
    .unwrap();
    assert_eq!(s.load::<Settings>("settings").unwrap().unwrap().limit, 3);
    let n = s
        .update("settings", |v: &mut Settings| {
            v.limit += 1;
            v.limit
        })
        .unwrap();
    assert_eq!(n, 4);
    s.set_str("broken", "{").unwrap();
    assert_eq!(
        s.load::<Settings>("broken").unwrap_err().code,
        "INVALID_DATA"
    );
    assert_eq!(
        s.load_or_default::<Settings>("broken").unwrap(),
        Settings::default()
    );
}

/// Records the host timer calls.
#[derive(Clone, Default)]
struct FakeTimers(Rc<RefCell<Vec<String>>>);

impl Timers for FakeTimers {
    fn after(&self, ms: u64, tag: &str) -> Result<u64, HostError> {
        let mut log = self.0.borrow_mut();
        log.push(format!("after {} {tag}", ms / 1000));
        Ok(log.len() as u64)
    }
    fn every(&self, ms: u64, tag: &str) -> Result<u64, HostError> {
        let mut log = self.0.borrow_mut();
        log.push(format!("every {ms} {tag}"));
        Ok(log.len() as u64)
    }
    fn cancel(&self, id: u64) {
        self.0.borrow_mut().push(format!("cancel {id}"));
    }
}

#[test]
fn scheduled_timers_fire_once_and_survive_a_restart() {
    let mem = Memory::new();
    let fake = FakeTimers::default();
    let mut s = Scheduler::with(Store::with_backend(NAMESPACE, mem.clone()), fake.clone());
    s.schedule("r:1", Duration::from_secs(600), "C1|stretch")
        .unwrap();
    s.schedule("r:1", Duration::from_secs(60), "C1|stand up")
        .unwrap(); // replaces it
    s.repeat("daily", Duration::from_secs(86_400), "").unwrap();
    assert_eq!(
        *fake.0.borrow(),
        [
            "after 600 ~timers:r:1".to_owned(),
            "cancel 1".into(),
            "after 60 ~timers:r:1".into(),
            "every 86400000 ~timers:daily".into(),
        ]
    );
    assert_eq!(
        s.fired(1, "~timers:r:1"),
        None,
        "the replaced timer is stale"
    );
    assert_eq!(s.fired(9, "other"), None);
    let pending = s.pending().unwrap();
    assert_eq!(pending.len(), 2);

    // A new instance re-arms both from storage.
    let fake2 = FakeTimers::default();
    let mut after = Scheduler::with(Store::with_backend(NAMESPACE, mem.clone()), fake2.clone());
    assert_eq!(after.restore().unwrap(), 2);
    assert_eq!(fake2.0.borrow().len(), 2);
    let fired = after.fired(2, "~timers:r:1").unwrap();
    assert_eq!(
        fired,
        Fired {
            name: "r:1".into(),
            payload: "C1|stand up".into(),
            repeating: false
        }
    );
    assert_eq!(after.fired(2, "~timers:r:1"), None, "a one-shot fires once");
    assert!(after.fired(1, "~timers:daily").unwrap().repeating);
    after.cancel("daily").unwrap();
    assert!(mem.dump().is_empty());
}
