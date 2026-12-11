//! [`Cache`]: what the bot last saw of members, channels, roles and voice, kept from events.
//!
//! For questions about members (a bot or a person, a name, a role) you need none: the SDK keeps
//! its own [`MemberCache`](crate::MemberCache) (`ctx.members()`, `msg.author()`) for every bot.
//! This one is for channels, roles, voice states and timeouts.
//!
//! Opt in by holding one and feeding it every event:
//!
//! ```ignore
//! #[derive(Default)]
//! struct Greeter { cache: Cache }
//!
//! impl EventHandler for Greeter {
//!     fn before_event(&mut self, _: &Context, event: &Event) -> Result {
//!         self.cache.apply(event);
//!         Ok(())
//!     }
//!     fn ready(&mut self, _: &Context, _: Ready) -> Result {
//!         self.cache.prefetch()?;
//!         Ok(())
//!     }
//! }
//! ```
//!
//! A cache is only as fresh as the events the manifest asks for (`members`, `channels`,
//! `roles`, `voice`); the host is the truth, so ask it ([`crate::Community`]) when it matters.
//! It holds no message content.

use std::collections::{HashMap, VecDeque};

use crate::Permissions;
use crate::types::{
    Channel, Event, HostError, Id, Member, Ready, Role, Timestamp, VoiceStateChange,
};

/// Members, channels, roles, voice states and timeouts, as events reported them.
#[derive(Debug, Clone)]
pub struct Cache {
    me: Option<Ready>,
    members: HashMap<Id, Member>,
    order: VecDeque<Id>,
    max_members: usize,
    channels: HashMap<Id, Channel>,
    roles: HashMap<Id, Role>,
    voice: HashMap<Id, VoiceStateChange>,
    timeouts: HashMap<Id, Timestamp>,
}

impl Default for Cache {
    fn default() -> Self {
        Self::new(1000)
    }
}

impl Cache {
    /// An empty cache that keeps at most `max_members` members (the least recently seen go).
    #[must_use]
    pub fn new(max_members: usize) -> Self {
        Self {
            me: None,
            members: HashMap::new(),
            order: VecDeque::new(),
            max_members,
            channels: HashMap::new(),
            roles: HashMap::new(),
            voice: HashMap::new(),
            timeouts: HashMap::new(),
        }
    }

    /// Updates the cache from `event`.
    pub fn apply(&mut self, event: &Event) {
        match event {
            Event::Ready(r) => self.me = Some(r.clone()),
            Event::MemberJoined(m) | Event::MemberUpdated(m) => self.remember(m.clone()),
            Event::MemberRolesUpdated(r) => {
                if let Some(m) = self.members.get_mut(&r.member_id) {
                    m.role_ids.clone_from(&r.role_ids);
                }
            }
            Event::MemberTimedOut(t) => match t.until {
                Some(until) => drop(self.timeouts.insert(t.member_id.clone(), until)),
                None => drop(self.timeouts.remove(&t.member_id)),
            },
            Event::MemberLeft(id) => {
                self.members.remove(id);
                self.voice.remove(id);
                self.timeouts.remove(id);
            }
            Event::ChannelCreated(c) | Event::ChannelUpdated(c) | Event::DmCreated(c) => {
                self.channels.insert(c.channel_id.clone(), c.clone());
            }
            Event::ChannelDeleted(id) | Event::DmClosed(id) => drop(self.channels.remove(id)),
            Event::RoleCreated(r) | Event::RoleUpdated(r) => {
                self.roles.insert(r.role_id.clone(), r.clone());
            }
            Event::RoleDeleted(id) => drop(self.roles.remove(id)),
            Event::VoiceStateUpdated(v) if v.channel_id.is_some() => {
                self.voice.insert(v.member_id.clone(), v.clone());
            }
            Event::VoiceStateUpdated(v) => drop(self.voice.remove(&v.member_id)),
            _ => {}
        }
    }

    /// Keeps `member` (from an interaction or a host read).
    pub fn remember(&mut self, member: Member) {
        let id = member.member_id.clone();
        if self.members.insert(id.clone(), member).is_none() {
            self.order.push_back(id);
        }
        while self.members.len() > self.max_members {
            match self.order.pop_front() {
                Some(old) => drop(self.members.remove(&old)),
                None => break,
            }
        }
        self.order.retain(|id| self.members.contains_key(id));
    }

    /// Reads every channel and role from the host (two calls), replacing those cached.
    ///
    /// # Errors
    /// The first refusal.
    pub fn prefetch(&mut self) -> Result<(), HostError> {
        self.channels = crate::host::community::list_channels()?
            .into_iter()
            .map(|c| (c.channel_id.clone(), c))
            .collect();
        self.roles = crate::host::community::list_roles()?
            .into_iter()
            .map(|r| (r.role_id.clone(), r))
            .collect();
        Ok(())
    }

    /// Who the bot is, once `ready` arrived.
    #[must_use]
    pub const fn me(&self) -> Option<&Ready> {
        self.me.as_ref()
    }

    /// A cached member.
    #[must_use]
    pub fn member(&self, id: &str) -> Option<&Member> {
        self.members.get(id)
    }

    /// The cached members, in no order.
    pub fn members(&self) -> impl Iterator<Item = &Member> {
        self.members.values()
    }

    /// A cached channel.
    #[must_use]
    pub fn channel(&self, id: &str) -> Option<&Channel> {
        self.channels.get(id)
    }

    /// The cached channels, in no order.
    pub fn channels(&self) -> impl Iterator<Item = &Channel> {
        self.channels.values()
    }

    /// A cached role.
    #[must_use]
    pub fn role(&self, id: &str) -> Option<&Role> {
        self.roles.get(id)
    }

    /// The cached roles, highest first.
    #[must_use]
    pub fn roles(&self) -> Vec<Role> {
        let mut all: Vec<Role> = self.roles.values().cloned().collect();
        all.sort_by_key(|r| std::cmp::Reverse(r.position));
        all
    }

    /// A member's voice state, while it is in a voice channel the bot can see.
    #[must_use]
    pub fn voice_state(&self, member_id: &str) -> Option<&VoiceStateChange> {
        self.voice.get(member_id)
    }

    /// The members in voice channel `channel_id`.
    #[must_use]
    pub fn voice_members(&self, channel_id: &str) -> Vec<&Id> {
        self.voice
            .values()
            .filter(|v| v.channel_id.as_deref() == Some(channel_id))
            .map(|v| &v.member_id)
            .collect()
    }

    /// When a member's timeout ends, when the bot saw one.
    #[must_use]
    pub fn timeout_until(&self, member_id: &str) -> Option<Timestamp> {
        self.timeouts.get(member_id).copied()
    }

    /// What a cached member's roles grant (an estimate; see [`Permissions::from_roles`]).
    #[must_use]
    pub fn permissions_of(&self, member_id: &str) -> Option<Permissions> {
        let roles: Vec<Role> = self.roles.values().cloned().collect();
        self.member(member_id)
            .map(|m| Permissions::from_roles(&m.role_ids, &roles))
    }
}
