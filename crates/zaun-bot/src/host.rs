//! How the SDK's own code reaches the host. In a component these are the WIT imports
//! ([`crate::raw`]); in a native build (tests) they are [`crate::testing`]'s fake host, which
//! records each call and answers what a test queued.

#[cfg(target_arch = "wasm32")]
pub use crate::bindings::zaun::bot::{
    access, attachments, audit, automod, channels, community, community_settings, expressions,
    interactions, invites, log, messages, presences, reactions, roles, search, storage,
    voice_moderation,
};

#[cfg(not(target_arch = "wasm32"))]
pub use crate::testing::fake::{
    access, attachments, audit, automod, channels, community, community_settings, expressions,
    interactions, invites, log, messages, presences, reactions, roles, search, storage,
    voice_moderation,
};
