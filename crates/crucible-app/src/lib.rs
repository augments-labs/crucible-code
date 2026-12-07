//! What a run of crucible is assembled from, and the conversation it then owns.
//!
//! This is the composition root. Every concrete thing a run needs — the
//! provider a name resolves to, the credential it is given, the tools, the
//! sandbox, the hosted servers, the session on disk — is built here and handed
//! downward as a trait object, which is what leaves every crate below free of
//! the others. What comes back up is a [`Conversation`]: a runner and the
//! session it records to, driven by inputs no terminal has to supply and
//! answering with values no terminal has to draw.
//!
//! A front end drives that conversation through [`client`], with the requests
//! `crucible-client-api` defines: the terminal is one client, a consumer with
//! no terminal is another, and what either is told is translated there from
//! the runner's own events and errors rather than serialized from them.
//!
//! What it deliberately does not know: how the command line was spelled, which
//! stays in the binary's own `cli` module with the terminal it adapts to; and
//! how anything is drawn, which is `crucible-tui`'s. The binary's probes and
//! generators reach past this crate to the concrete owners they measure. The
//! command line may not: the few concrete names it still spells are a list the
//! repository checks hold, and only let shrink.
//!
//! The login store is also reached outside any conversation, by [`auth`]:
//! `crucible auth status`, `login` and `logout` read and change it through
//! the routes `/login` and `/logout` take, and are local commands rather than
//! requests of the client contract. `crucible update` is another, run on the
//! application's services by [`update`].
//!
//! Nothing in here reads the environment or the disk on its own account
//! except through a parameter it was handed: the lookup, the home, the
//! workspace. That is what lets a startup be failed every way it can fail
//! without a key or a home directory anywhere near the test. The one exception
//! is `proof`, which only a test build has: it reads from the environment which
//! agents that build's binary can start.

pub mod access;
pub mod agent_download;
pub mod auth;
pub mod backends;
pub mod branching;
pub mod catalog_fetch;
pub mod client;
pub mod content_use;
mod conversation;
pub mod doctor;
mod error;
pub mod extensions;
pub mod external;
mod following;
pub mod installing;
pub mod launching;
pub mod math;
pub mod mcp;
mod models;
pub mod native;
pub mod outside;
pub mod own_program;
pub mod probing;
#[cfg(feature = "proof")]
pub mod proof;
pub mod providers;
pub mod remember;
pub mod runtime;
#[cfg(test)]
mod sample;
pub mod sandbox;
pub mod selecting;
pub mod services;
pub mod sessions;
pub mod speed;
pub mod startup;
pub mod subscription;
pub mod switching;
pub mod update;

pub use conversation::{Conversation, Settled, Unpicked};
pub use error::AppError;
