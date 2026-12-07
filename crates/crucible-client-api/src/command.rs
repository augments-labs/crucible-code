//! What a front end may ask the application to do.
//!
//! One arm for each thing the application already does for a person at a
//! terminal, and none besides: a command that does not ship has no arm, so
//! there is no spelling a decoder could take for it.
//!
//! Nothing here reaches the host's files but one command. A prompt is its
//! words and who wrote them; what is attached to it is chosen on the host, by
//! the front end standing there, and handed to the application beside the
//! request rather than named inside it. [`Command::ShowImage`] is the
//! exception: it names an image a turn named by the path the turn wrote, and
//! the application reads that file only where its workspace reaches it and
//! its permission rules let it be read, as a tool reading it would be, with a
//! question that would have been asked answered no. A
//! login names a provider and never the credential: the secret is stored on
//! the host, and the command says only that it now can be read.
//!
//! The commands that install, add, update, roll back, remove, verify and sign
//! in an agent from the reviewed catalog, the one that tries the user's own
//! program for one, and the one that lists it, are served
//! by a door of their own that no conversation is part of, and only of a client
//! that claimed [`Capability::Install`]: [`Command::needs`] says which, and a
//! conversation refuses them as [`ErrorCode::AgentsDoor`]. They name an agent
//! by the name the catalog gives it and a sign-in by the instance and the
//! method, and never what is fetched, where it is put or the secret a sign-in
//! takes. The names are only names: the door checks `agent` as an agent key,
//! and finds `version`, `instance` and `method` by equality against the catalog
//! or the configuration, before any of them is used, and none is ever read as a
//! path, an argument or shell text. The own program a try names is compared,
//! as words, with the path the door finds its entry's guess at on the host,
//! and the program run is the one found, never the one named.
//!
//! Answering the questions a turn left waiting is served only to a client that
//! claimed [`Capability::Questions`], the one that is told what waits. The
//! command names the batch by the era and the id it was reported under and
//! carries one reply per question; whether the replies fit is the registry's
//! to decide.

use std::fmt;
use std::str::FromStr;

use crucible_types::{QuestionId, SessionId};
use serde_json::Value;

use crate::bounds::{Name, PATH_BYTES, PROMPT_BYTES, Text};
use crate::error::{ErrorCode, Refusal};
use crate::pending::{Decision, Picked};
use crate::progress::Era;
use crate::request::Capability;
use crate::wire::{Fields, Writing};

/// One thing asked of the application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Take a turn over these words.
    Prompt(Prompt),
    /// Make room in the conversation by replacing it with a recap.
    Compact,
    /// Stop the turn that is running.
    Cancel,
    /// Answer the action a turn is stopped on.
    ///
    /// The form a decision travels in. A decision settles through the front
    /// end the stopped turn is asking, while that turn is stopped, and what it
    /// comes to is the turn's own outcome. One that arrives as a command of
    /// its own finds no turn stopped and nothing pending, and is refused as
    /// [`StaleDecision`](crate::ErrorCode::StaleDecision).
    Decide(Decision),
    /// Answer a batch of questions a turn left waiting, without stopping.
    ///
    /// The batch is named by the era and the id
    /// [`Progress::Waiting`](crate::Progress::Waiting) reported it under, and
    /// takes one reply for each of its questions, in order. A batch that is
    /// not waiting, one of a session the conversation has left, or any batch
    /// once no conversation is left to deliver it, is refused as
    /// [`StaleQuestions`](crate::ErrorCode::StaleQuestions), and replies it
    /// cannot take as [`InvalidAnswer`](crate::ErrorCode::InvalidAnswer); either
    /// way nothing is settled and the batch still waits. An answer settles
    /// questions and nothing else: it is never a ruling on a pending action
    /// nor a yes to sending anything.
    Answer {
        /// The session the batch belongs to, as
        /// [`Progress::Waiting`](crate::Progress::Waiting) reported it.
        era: Era,
        /// The batch answered.
        id: QuestionId,
        /// One reply per question, in the order they were asked.
        replies: Vec<Replied>,
    },
    /// Start a new session, leaving this one where a resume can find it.
    Clear,
    /// Pick a recorded session of this workspace back up.
    Resume(SessionId),
    /// Ask this model of this provider from the next turn on.
    SelectModel {
        /// The provider, by the name its registry gives it.
        provider: Name,
        /// The model, by the name its vendor gives it.
        model: Name,
        /// How hard to think, where the choice is made with the model.
        effort: Option<Rung>,
    },
    /// Think this hard from the next turn on.
    SetEffort(Rung),
    /// Ask the model in force to answer at this speed from the next turn on.
    SetSpeed(Pace),
    /// Decide tool calls under this mode from the next one on.
    SetMode(Mode),
    /// Step to the next permission mode.
    CycleMode,
    /// Adopt the credential just stored on the host for this provider.
    Login {
        /// The provider, by the name its registry gives it.
        provider: Name,
    },
    /// Forget the credential stored on the host for this provider.
    Logout {
        /// The provider, by the name its registry gives it.
        provider: Name,
    },
    /// Stop using an installed agent's instance from Crucible, leaving the
    /// agent's own sign-in as it is. Asked for through a pending account
    /// confirmation first, and only of a client that claimed
    /// [`Capability::Account`].
    Disconnect {
        /// The instance, by the name the configuration gives it.
        instance: Name,
    },
    /// Remove an installed agent's instance from the configuration once no
    /// provider is reached through it, leaving the agent's sign-in, its
    /// program and every conversation as they are. Asked for as
    /// [`Command::Disconnect`] is.
    RemoveIntegration {
        /// The instance, by the name the configuration gives it.
        instance: Name,
    },
    /// Stop using an installed agent's instance from Crucible, with every
    /// instance sharing its sign-in, and then sign that sign-in out through
    /// the agent's own program. Asked for as [`Command::Disconnect`] is.
    SignOut {
        /// The instance, by the name the configuration gives it.
        instance: Name,
    },
    /// Reach the provider an installed agent's instance signs in to through
    /// it from now on, and ask that provider, once the agent reads signed in.
    /// Asked for as [`Command::Disconnect`] is.
    Connect {
        /// The instance, by the name the configuration gives it. A client
        /// that names none is asked which agent, and which of its instances
        /// where several are configured; one with none configured is given
        /// one named after the agent.
        instance: Option<Name>,
    },
    /// List the persistent prompt-cache resources this conversation holds.
    InspectCache,
    /// Delete them.
    CleanCache,
    /// Require, or stop requiring, the sandbox for new processes.
    Sandbox {
        /// Whether it is to be required.
        enabled: bool,
    },
    /// Remember how this machine's sessions are drawn.
    Theme(Theme),
    /// Write one setting into the user's own configuration.
    ///
    /// The setting is named by its key as a configuration document nests it,
    /// `output.scrollRail`, and its value by the word a document spells it
    /// with: `false`, `dark`, `12`. Only a setting the menu lists is taken,
    /// and none that loosens what runs unasked is one of those.
    Setting {
        /// The key, dotted.
        name: Name,
        /// The value, as a word.
        value: Name,
    },
    /// Name the commands that ship.
    Help,
    /// Every release, or the one of this number.
    ReleaseNotes {
        /// The release asked for, as it was written, or every release.
        version: Option<Name>,
    },
    /// Show how the window of the next request is spent. Changes nothing.
    Context,
    /// Show what the session has used, and the plan limits a vendor
    /// reported. Changes nothing, and asks no vendor anything.
    Usage,
    /// Ask the plan of the provider being asked how much of each of its
    /// limits is used, and show what the session has used with the answer.
    ///
    /// Only a sign-in whose vendor keeps a source of those figures is asked,
    /// at most once a minute, and only once the use of what is sent there has
    /// been agreed to; a credential the source refuses is not asked again in
    /// the session. Otherwise nothing is sent, and the answer is what
    /// [`Command::Usage`] would have been.
    AskLimits,
    /// List the agents the reviewed catalog offers, the versions of each, and
    /// how each stands on this host. Changes nothing, and is answered only to
    /// a client that claimed [`Capability::Install`].
    AgentCatalog,
    /// Install this version of this catalog agent. Asked for through a
    /// pending install confirmation first, which names what would be fetched
    /// and from where, and nothing is fetched before it is answered.
    InstallAgent {
        /// The agent, by the name the catalog gives it. The door checks it as
        /// an agent key before it is used.
        agent: Name,
        /// The version, as the catalog spells it. The door finds it in the
        /// catalog by equality and uses it as nothing else.
        version: Name,
    },
    /// Install this version of this catalog agent and add an instance of it to
    /// the user's configuration. Asked for as [`Command::InstallAgent`] is. The
    /// door picks the instance's name, and the outcome names the one written.
    AddAgent {
        /// The agent, by the name the catalog gives it. The door checks it as
        /// an agent key before it is used.
        agent: Name,
        /// The version, as the catalog spells it. The door finds it in the
        /// catalog by equality and uses it as nothing else.
        version: Name,
    },
    /// Move an installed catalog agent to the version the catalog now offers
    /// for it. Asked for as [`Command::InstallAgent`] is.
    UpdateAgent {
        /// The agent, by the name the catalog gives it. The door checks it as
        /// an agent key before it is used.
        agent: Name,
    },
    /// Move an installed catalog agent back to the version it was on before.
    /// Asked for as [`Command::InstallAgent`] is.
    RollbackAgent {
        /// The agent, by the name the catalog gives it. The door checks it as
        /// an agent key before it is used.
        agent: Name,
    },
    /// Remove an installed catalog agent's program from this host. Asked for
    /// as [`Command::InstallAgent`] is.
    RemoveAgent {
        /// The agent, by the name the catalog gives it. The door checks it as
        /// an agent key before it is used.
        agent: Name,
    },
    /// Check an installed catalog agent's files against what was reviewed.
    /// Changes nothing, and is answered only to a client that claimed
    /// [`Capability::Install`].
    VerifyAgent {
        /// The agent, by the name the catalog gives it. The door checks it as
        /// an agent key before it is used.
        agent: Name,
    },
    /// Adopt the sign-in just stored on the host for this instance by this
    /// method, as [`Command::Login`] adopts a provider's. The secret is typed
    /// on the host and never crosses.
    SignInAgent {
        /// The instance, by the name the configuration gives it. The door
        /// finds it in the configuration by equality and uses it as nothing
        /// else.
        instance: Name,
        /// The method the agent offers, by the name it gives it. The door
        /// finds it among the agent's methods by equality and uses it as
        /// nothing else.
        method: Name,
    },
    /// Try the user's own program for this agent, a catalog agent's or a
    /// shipped agent's, the one a launch would find at `program`: add an
    /// instance that runs it as found, and change nothing where it is
    /// refused. The door finds the program as a launch of the instance would
    /// and refuses where it is not the one at `program`, asks the client its
    /// own yes before it writes anything, and is answered only to a client
    /// that claimed [`Capability::Install`]. Nothing is started, probed or
    /// admitted: a launch of the instance is what first starts the program.
    TryOwnAgent {
        /// The agent, by the name the catalog gives it. The door checks it as
        /// an agent key before it is used.
        agent: Name,
        /// The program, by the path its links lead to, as the move offered
        /// named it. The door compares it with the one it finds and uses it
        /// as nothing else.
        program: Text,
    },
    /// Show the image a turn named: the application reads the file, checks
    /// it is a picture it can draw, and answers with it as a PNG or with why
    /// it is not shown.
    ShowImage(ImageRef),
    /// Leave the conversation.
    Exit,
}

impl Command {
    /// The word each arm crosses as, in the order the arms are declared.
    pub const KINDS: [&'static str; 39] = [
        "prompt",
        "compact",
        "cancel",
        "decide",
        "answer",
        "clear",
        "resume",
        "select_model",
        "set_effort",
        "set_speed",
        "set_mode",
        "cycle_mode",
        "login",
        "logout",
        "disconnect",
        "remove_integration",
        "sign_out",
        "connect",
        "inspect_cache",
        "clean_cache",
        "sandbox",
        "theme",
        "setting",
        "help",
        "release_notes",
        "context",
        "usage",
        "ask_limits",
        "agent_catalog",
        "install_agent",
        "add_agent",
        "update_agent",
        "rollback_agent",
        "remove_agent",
        "verify_agent",
        "sign_in_agent",
        "try_own_agent",
        "show_image",
        "exit",
    ];

    /// The word this command crosses as.
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::Prompt(_) => "prompt",
            Self::Compact => "compact",
            Self::Cancel => "cancel",
            Self::Decide(_) => "decide",
            Self::Answer { .. } => "answer",
            Self::Clear => "clear",
            Self::Resume(_) => "resume",
            Self::SelectModel { .. } => "select_model",
            Self::SetEffort(_) => "set_effort",
            Self::SetSpeed(_) => "set_speed",
            Self::SetMode(_) => "set_mode",
            Self::CycleMode => "cycle_mode",
            Self::Login { .. } => "login",
            Self::Logout { .. } => "logout",
            Self::Disconnect { .. } => "disconnect",
            Self::RemoveIntegration { .. } => "remove_integration",
            Self::SignOut { .. } => "sign_out",
            Self::Connect { .. } => "connect",
            Self::InspectCache => "inspect_cache",
            Self::CleanCache => "clean_cache",
            Self::Sandbox { .. } => "sandbox",
            Self::Theme(_) => "theme",
            Self::Setting { .. } => "setting",
            Self::Help => "help",
            Self::ReleaseNotes { .. } => "release_notes",
            Self::Context => "context",
            Self::Usage => "usage",
            Self::AskLimits => "ask_limits",
            Self::AgentCatalog => "agent_catalog",
            Self::InstallAgent { .. } => "install_agent",
            Self::AddAgent { .. } => "add_agent",
            Self::UpdateAgent { .. } => "update_agent",
            Self::RollbackAgent { .. } => "rollback_agent",
            Self::RemoveAgent { .. } => "remove_agent",
            Self::VerifyAgent { .. } => "verify_agent",
            Self::SignInAgent { .. } => "sign_in_agent",
            Self::TryOwnAgent { .. } => "try_own_agent",
            Self::ShowImage(_) => "show_image",
            Self::Exit => "exit",
        }
    }

    /// The capability a client has to have claimed for this command to be
    /// taken at all, where it takes one.
    ///
    /// The install commands do, and so does answering waiting questions: a
    /// client that did not claim [`Capability::Install`], or
    /// [`Capability::Questions`] for an answer, is refused them as
    /// [`ErrorCode::NeedsCapability`] and nothing changes. Every other command
    /// is taken whatever was claimed, and a capability only decides which
    /// questions and reports that client is put while it runs.
    #[must_use]
    pub const fn needs(&self) -> Option<Capability> {
        match self {
            Self::AgentCatalog
            | Self::InstallAgent { .. }
            | Self::AddAgent { .. }
            | Self::UpdateAgent { .. }
            | Self::RollbackAgent { .. }
            | Self::RemoveAgent { .. }
            | Self::VerifyAgent { .. }
            | Self::SignInAgent { .. }
            | Self::TryOwnAgent { .. } => Some(Capability::Install),
            Self::Answer { .. } => Some(Capability::Questions),
            Self::Prompt(_)
            | Self::Compact
            | Self::Cancel
            | Self::Decide(_)
            | Self::Clear
            | Self::Resume(_)
            | Self::SelectModel { .. }
            | Self::SetEffort(_)
            | Self::SetSpeed(_)
            | Self::SetMode(_)
            | Self::CycleMode
            | Self::Login { .. }
            | Self::Logout { .. }
            | Self::Disconnect { .. }
            | Self::RemoveIntegration { .. }
            | Self::SignOut { .. }
            | Self::Connect { .. }
            | Self::InspectCache
            | Self::CleanCache
            | Self::Sandbox { .. }
            | Self::Theme(_)
            | Self::Setting { .. }
            | Self::Help
            | Self::ReleaseNotes { .. }
            | Self::Context
            | Self::Usage
            | Self::AskLimits
            | Self::ShowImage(_)
            | Self::Exit => None,
        }
    }

    pub(crate) fn written(&self) -> Value {
        let object = Writing::kind(self.kind());
        match self {
            Self::Prompt(prompt) => prompt.onto(object),
            Self::Decide(decision) => object.with("decision", decision.written()),
            Self::Answer { era, id, replies } => object
                .with("era", era.written())
                .with("id", id.to_string())
                .with(
                    "replies",
                    replies.iter().map(Replied::written).collect::<Vec<_>>(),
                ),
            Self::Resume(session) => object.with("session", session.as_str()),
            Self::SelectModel {
                provider,
                model,
                effort,
            } => object
                .with("provider", provider.as_str())
                .with("model", model.as_str())
                .maybe("effort", effort.map(Rung::as_str)),
            Self::SetEffort(rung) => object.with("effort", rung.as_str()),
            Self::SetSpeed(pace) => object.with("speed", pace.as_str()),
            Self::SetMode(mode) => object.with("mode", mode.as_str()),
            Self::Login { provider } | Self::Logout { provider } => {
                object.with("provider", provider.as_str())
            }
            Self::Disconnect { instance }
            | Self::RemoveIntegration { instance }
            | Self::SignOut { instance } => object.with("instance", instance.as_str()),
            Self::InstallAgent { agent, version } | Self::AddAgent { agent, version } => object
                .with("agent", agent.as_str())
                .with("version", version.as_str()),
            Self::UpdateAgent { agent }
            | Self::RollbackAgent { agent }
            | Self::RemoveAgent { agent }
            | Self::VerifyAgent { agent } => object.with("agent", agent.as_str()),
            Self::SignInAgent { instance, method } => object
                .with("instance", instance.as_str())
                .with("method", method.as_str()),
            Self::TryOwnAgent { agent, program } => object
                .with("agent", agent.as_str())
                .text("program", program),
            Self::Connect { instance } => {
                object.maybe("instance", instance.as_ref().map(Name::as_str))
            }
            Self::Sandbox { enabled } => object.with("enabled", *enabled),
            Self::ShowImage(image) => object.with("image", image.written()),
            Self::Theme(theme) => object.with("part", theme.part()).with("name", theme.name()),
            Self::Setting { name, value } => object
                .with("name", name.as_str())
                .with("value", value.as_str()),
            Self::ReleaseNotes { version } => {
                object.maybe("version", version.as_ref().map(Name::as_str))
            }
            Self::Compact
            | Self::Cancel
            | Self::Clear
            | Self::CycleMode
            | Self::InspectCache
            | Self::CleanCache
            | Self::Help
            | Self::Context
            | Self::Usage
            | Self::AskLimits
            | Self::AgentCatalog
            | Self::Exit => object,
        }
        .finish()
    }

    pub(crate) fn read(value: Value) -> Result<Self, Refusal> {
        let mut fields = Fields::of(value)?;
        let kind = fields.kind()?;
        let command = match kind.as_str() {
            "prompt" => Self::Prompt(Prompt::read(&mut fields)?),
            "compact" => Self::Compact,
            "cancel" => Self::Cancel,
            "decide" => Self::Decide(Decision::read(fields.take("decision")?)?),
            "answer" => Self::Answer {
                era: Era::read(fields.take("era")?)?,
                id: QuestionId::parse(&fields.string("id")?).ok_or(ErrorCode::Malformed)?,
                replies: fields
                    .list("replies")?
                    .into_iter()
                    .map(Replied::read)
                    .collect::<Result<_, _>>()?,
            },
            "clear" => Self::Clear,
            "resume" => Self::Resume(session(&fields.string("session")?)?),
            "select_model" => Self::SelectModel {
                provider: fields.name("provider")?,
                model: fields.name("model")?,
                effort: fields.maybe("effort").as_ref().map(word).transpose()?,
            },
            "set_effort" => Self::SetEffort(word(&fields.take("effort")?)?),
            "set_speed" => Self::SetSpeed(word(&fields.take("speed")?)?),
            "set_mode" => Self::SetMode(word(&fields.take("mode")?)?),
            "cycle_mode" => Self::CycleMode,
            "login" => Self::Login {
                provider: fields.name("provider")?,
            },
            "logout" => Self::Logout {
                provider: fields.name("provider")?,
            },
            "disconnect" => Self::Disconnect {
                instance: fields.name("instance")?,
            },
            "remove_integration" => Self::RemoveIntegration {
                instance: fields.name("instance")?,
            },
            "sign_out" => Self::SignOut {
                instance: fields.name("instance")?,
            },
            "connect" => Self::Connect {
                instance: fields
                    .maybe("instance")
                    .map(|value| Name::new(value.as_str().ok_or(ErrorCode::Malformed)?))
                    .transpose()?,
            },
            "inspect_cache" => Self::InspectCache,
            "clean_cache" => Self::CleanCache,
            "sandbox" => Self::Sandbox {
                enabled: fields.flag("enabled")?,
            },
            "theme" => {
                let part = fields.string("part")?;
                Self::Theme(Theme::read(&part, &fields.string("name")?)?)
            }
            "setting" => Self::Setting {
                name: fields.name("name")?,
                value: fields.name("value")?,
            },
            "help" => Self::Help,
            "release_notes" => Self::ReleaseNotes {
                version: fields
                    .maybe("version")
                    .map(|value| Name::new(value.as_str().ok_or(ErrorCode::Malformed)?))
                    .transpose()?,
            },
            "context" => Self::Context,
            "usage" => Self::Usage,
            "ask_limits" => Self::AskLimits,
            "agent_catalog" => Self::AgentCatalog,
            "install_agent" => Self::InstallAgent {
                agent: fields.name("agent")?,
                version: fields.name("version")?,
            },
            "add_agent" => Self::AddAgent {
                agent: fields.name("agent")?,
                version: fields.name("version")?,
            },
            "update_agent" => Self::UpdateAgent {
                agent: fields.name("agent")?,
            },
            "rollback_agent" => Self::RollbackAgent {
                agent: fields.name("agent")?,
            },
            "remove_agent" => Self::RemoveAgent {
                agent: fields.name("agent")?,
            },
            "verify_agent" => Self::VerifyAgent {
                agent: fields.name("agent")?,
            },
            "sign_in_agent" => Self::SignInAgent {
                instance: fields.name("instance")?,
                method: fields.name("method")?,
            },
            "try_own_agent" => Self::TryOwnAgent {
                agent: fields.name("agent")?,
                program: fields.text("program")?,
            },
            "show_image" => Self::ShowImage(ImageRef::read(fields.take("image")?)?),
            "exit" => Self::Exit,
            _ => return Err(ErrorCode::UnknownCommand.into()),
        };
        fields.done()?;
        Ok(command)
    }
}

/// An image a turn named, as a front end asks for it to be shown.
///
/// Which of the two it is decides what the application checks the file
/// against, and nothing else: both are read under the same reach, the same
/// rules and the same ceilings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageRef {
    /// An image the answer named, by the path it wrote, read as it is now.
    Answer {
        /// The path, as written.
        path: ImagePath,
    },
    /// An image a tool read, by the path it read, and the SHA-256 of what it
    /// read then: a file that no longer says that is not shown.
    Tool {
        /// The path the tool read.
        path: ImagePath,
        /// What the tool read, as its SHA-256.
        hash: [u8; 32],
    },
}

impl ImageRef {
    fn written(&self) -> Value {
        match self {
            Self::Answer { path } => Writing::kind("answer").with("path", path.as_str()),
            Self::Tool { path, hash } => Writing::kind("tool")
                .with("path", path.as_str())
                .with("hash", hex(hash)),
        }
        .finish()
    }

    fn read(value: Value) -> Result<Self, Refusal> {
        let mut fields = Fields::of(value)?;
        let image = match fields.kind()?.as_str() {
            "answer" => Self::Answer {
                path: ImagePath::new(&fields.string("path")?)?,
            },
            "tool" => Self::Tool {
                path: ImagePath::new(&fields.string("path")?)?,
                hash: unhex(&fields.string("hash")?).ok_or(ErrorCode::Malformed)?,
            },
            _ => return Err(ErrorCode::Malformed.into()),
        };
        fields.done()?;
        Ok(image)
    }

    /// The path, whichever it is.
    #[must_use]
    pub const fn path(&self) -> &ImagePath {
        match self {
            Self::Answer { path } | Self::Tool { path, .. } => path,
        }
    }
}

/// The 32 bytes as 64 lowercase hex characters.
fn hex(bytes: &[u8; 32]) -> String {
    use fmt::Write as _;
    bytes
        .iter()
        .fold(String::with_capacity(64), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        })
}

/// The 32 bytes `word` spells as 64 lowercase hex characters, and nothing
/// for any other spelling of them.
fn unhex(word: &str) -> Option<[u8; 32]> {
    let digit = |at: u8| match at {
        b'0'..=b'9' => Some(at - b'0'),
        b'a'..=b'f' => Some(at - b'a' + 10),
        _ => None,
    };
    let word = word.as_bytes();
    if word.len() != 64 {
        return None;
    }
    let mut bytes = [0; 32];
    for (byte, pair) in bytes.iter_mut().zip(word.chunks_exact(2)) {
        let [high, low] = pair else { return None };
        *byte = digit(*high)? << 4 | digit(*low)?;
    }
    Some(bytes)
}

/// The path an image is asked for by, as the turn wrote it: never empty,
/// never over [`PATH_BYTES`], and free of control characters.
///
/// Only the words: what they reach is the application's to decide, and
/// nothing here resolves, joins or opens them. Redacted from `Debug`, because
/// a model wrote them.
#[derive(Clone, PartialEq, Eq)]
pub struct ImagePath(Box<str>);

impl ImagePath {
    /// The path `written` spells.
    ///
    /// # Errors
    ///
    /// [`ErrorCode::TooLarge`] over [`PATH_BYTES`], checked before anything is
    /// copied; [`ErrorCode::InvalidArgument`] for an empty path or one
    /// holding a control character.
    pub fn new(written: &str) -> Result<Self, Refusal> {
        if written.len() > PATH_BYTES {
            return Err(ErrorCode::TooLarge.into());
        }
        if written.is_empty() || written.chars().any(char::is_control) {
            return Err(ErrorCode::InvalidArgument.into());
        }
        Ok(Self(written.into()))
    }

    /// The path, as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for ImagePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ImagePath([redacted; {} bytes])", self.0.len())
    }
}

/// The session `word` names.
pub(crate) fn session(word: &str) -> Result<SessionId, Refusal> {
    if word.len() > crate::bounds::NAME_BYTES {
        return Err(ErrorCode::TooLarge.into());
    }
    SessionId::from_str(word).map_err(|_| ErrorCode::InvalidArgument.into())
}

/// One of a closed set of words, read from a JSON string.
fn word<T: FromStr<Err = Refusal>>(value: &Value) -> Result<T, Refusal> {
    value
        .as_str()
        .ok_or_else(|| Refusal::new(ErrorCode::Malformed))?
        .parse()
}

/// What one question of a waiting batch is answered with.
///
/// Declining is a reply of its own, not an empty choice: the person would not
/// decide that question, and the model must not read it as any of the answers
/// it offered. On a question that takes several answers, choosing none of
/// them is an answer, and the model is told nothing was chosen; on one that
/// takes a single answer, exactly one is chosen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Replied {
    /// The answers chosen, and a note beside them.
    Answered(Picked),
    /// The person would not decide it.
    Declined,
}

impl Replied {
    fn written(&self) -> Value {
        match self {
            Self::Answered(picked) => picked.written_into(Writing::kind("answered")).finish(),
            Self::Declined => Writing::kind("declined").finish(),
        }
    }

    fn read(value: Value) -> Result<Self, Refusal> {
        let mut fields = Fields::of(value)?;
        let replied = match fields.kind()?.as_str() {
            "answered" => Self::Answered(Picked::taken(&mut fields)?),
            "declined" => Self::Declined,
            _ => return Err(ErrorCode::InvalidArgument.into()),
        };
        fields.done()?;
        Ok(replied)
    }
}

/// The words of a prompt, and who wrote them: never empty, never over
/// [`PROMPT_BYTES`].
///
/// Redacted from `Debug`, because they are a person's, or carry what a
/// person's commands printed.
#[derive(Clone, PartialEq, Eq)]
pub struct Prompt {
    words: Box<str>,
    author: Author,
}

impl Prompt {
    /// A prompt the person wrote, saying `words`.
    ///
    /// # Errors
    ///
    /// [`ErrorCode::TooLarge`] over [`PROMPT_BYTES`], checked before the words
    /// are copied; [`ErrorCode::InvalidArgument`] where there are none.
    pub fn new(words: &str) -> Result<Self, Refusal> {
        Self::by(words, Author::Person)
    }

    /// A prompt the application wrote, saying `words`: a note of its own that
    /// wakes the model, such as what commands left running printed before they
    /// ended. It is taken as a turn as any prompt is, and is never kept as what
    /// the person asked for.
    ///
    /// # Errors
    ///
    /// As [`Prompt::new`].
    pub fn application(words: &str) -> Result<Self, Refusal> {
        Self::by(words, Author::Application)
    }

    fn by(words: &str, author: Author) -> Result<Self, Refusal> {
        if words.len() > PROMPT_BYTES {
            return Err(ErrorCode::TooLarge.into());
        }
        if words.is_empty() {
            return Err(ErrorCode::InvalidArgument.into());
        }
        Ok(Self {
            words: words.into(),
            author,
        })
    }

    /// The words.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.words
    }

    /// Who wrote them.
    #[must_use]
    pub const fn author(&self) -> Author {
        self.author
    }

    /// `object` with these words in it, and who wrote them where that is not
    /// the person.
    fn onto(&self, object: Writing) -> Writing {
        let by = match self.author {
            Author::Person => None,
            Author::Application => Some("application"),
        };
        object.with("text", self.as_str()).maybe("by", by)
    }

    /// The prompt in `fields`: the person's where `by` is left out, the
    /// application's where it says so, and refused where it says anything
    /// else.
    fn read(fields: &mut Fields) -> Result<Self, Refusal> {
        let words = fields.string("text")?;
        let author = match fields.maybe("by") {
            None => Author::Person,
            Some(Value::String(by)) if by == "application" => Author::Application,
            Some(_) => return Err(ErrorCode::Malformed.into()),
        };
        Self::by(&words, author)
    }
}

impl fmt::Debug for Prompt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Prompt([redacted; {} bytes], {:?})",
            self.words.len(),
            self.author
        )
    }
}

/// Who wrote a [`Prompt`].
///
/// Told apart because what the person asked for is kept and said back to the
/// model once the conversation no longer holds it, and words the application
/// wrote are not the person's to be kept as theirs. On the wire the person is
/// said by leaving `by` out, and the application by `"application"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Author {
    /// The person at the front end.
    Person,
    /// The application, speaking for itself.
    Application,
}

/// How hard a model is asked to think, as this protocol spells it.
///
/// The protocol's own ladder rather than the engine's: the application maps
/// one onto the other, and says so where a model does not serve the rung.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Rung {
    /// The least.
    Low,
    /// Some.
    Medium,
    /// A good deal.
    High,
    /// More than that.
    Xhigh,
    /// The most.
    Max,
}

impl Rung {
    /// Every rung, weakest first.
    pub const EVERY: [Self; 5] = [Self::Low, Self::Medium, Self::High, Self::Xhigh, Self::Max];

    /// The word it crosses as.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Xhigh => "xhigh",
            Self::Max => "max",
        }
    }
}

/// How fast a model is asked to answer, as this protocol spells it.
///
/// The protocol's own words rather than the engine's, as a [`Rung`] is: the
/// application maps one onto the other, and says so where a model has no fast
/// form to ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pace {
    /// The vendor's ordinary service.
    Standard,
    /// The vendor's fast form, at its price.
    Fast,
}

impl Pace {
    /// Both, standard first.
    pub const EVERY: [Self; 2] = [Self::Standard, Self::Fast];

    /// The word it crosses as.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Fast => "fast",
        }
    }
}

impl FromStr for Pace {
    type Err = Refusal;

    fn from_str(word: &str) -> Result<Self, Refusal> {
        Self::EVERY
            .into_iter()
            .find(|pace| pace.as_str() == word)
            .ok_or_else(|| ErrorCode::InvalidArgument.into())
    }
}

impl FromStr for Rung {
    type Err = Refusal;

    fn from_str(word: &str) -> Result<Self, Refusal> {
        Self::EVERY
            .into_iter()
            .find(|rung| rung.as_str() == word)
            .ok_or_else(|| ErrorCode::InvalidArgument.into())
    }
}

/// The mode tool calls are decided under, as this protocol spells it.
///
/// A mode is a standing instruction the person at the host gives, and setting
/// one is a command like any other; it is not an answer to a pending action
/// and mints nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    /// Every call that changes something is asked about.
    Ask,
    /// Edits inside the workspace run; the rest is asked about.
    AllowEdits,
    /// Nothing is asked about.
    FullAccess,
}

impl Mode {
    /// Every mode, in the order they are stepped through.
    pub const EVERY: [Self; 3] = [Self::Ask, Self::AllowEdits, Self::FullAccess];

    /// The word it crosses as.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ask => "ask",
            Self::AllowEdits => "allow_edits",
            Self::FullAccess => "full_access",
        }
    }
}

impl FromStr for Mode {
    type Err = Refusal;

    fn from_str(word: &str) -> Result<Self, Refusal> {
        Self::EVERY
            .into_iter()
            .find(|mode| mode.as_str() == word)
            .ok_or_else(|| ErrorCode::InvalidArgument.into())
    }
}

/// The colours a session is drawn in, as the configuration spells them.
///
/// Closed, because the configuration it is written into is: a word outside
/// this set would be a file the next run refuses to start from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Palette {
    /// Follow the terminal's own background.
    Auto,
    /// For a dark ground.
    Dark,
    /// For a light one.
    Light,
    /// For a dark ground, told apart without red against green.
    ColourblindDark,
    /// For a light ground, told apart the same way.
    ColourblindLight,
    /// Only the sixteen colours the terminal already has.
    Ansi,
}

impl Palette {
    /// Every palette, in the order they are offered.
    pub const EVERY: [Self; 6] = [
        Self::Auto,
        Self::Dark,
        Self::Light,
        Self::ColourblindDark,
        Self::ColourblindLight,
        Self::Ansi,
    ];

    /// The word it crosses as, and is written down as.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Dark => "dark",
            Self::Light => "light",
            Self::ColourblindDark => "colourblind-dark",
            Self::ColourblindLight => "colourblind-light",
            Self::Ansi => "ansi",
        }
    }
}

impl FromStr for Palette {
    type Err = Refusal;

    fn from_str(word: &str) -> Result<Self, Refusal> {
        Self::EVERY
            .into_iter()
            .find(|palette| palette.as_str() == word)
            .ok_or_else(|| ErrorCode::InvalidArgument.into())
    }
}

/// Which remembered drawing choice a theme command writes down.
///
/// Nothing is drawn by it: how a session looks is the front end's, and what
/// reaches the application is only the choice to write down for the next run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Theme {
    /// The colours the session is drawn in.
    Drawing(Palette),
    /// The colours source code is read in, by the name its theme goes by.
    Syntax(Name),
}

impl Theme {
    /// The theme named.
    #[must_use]
    pub fn name(&self) -> &str {
        match self {
            Self::Drawing(palette) => palette.as_str(),
            Self::Syntax(name) => name.as_str(),
        }
    }

    const fn part(&self) -> &'static str {
        match self {
            Self::Drawing(_) => "drawing",
            Self::Syntax(_) => "syntax",
        }
    }

    fn read(part: &str, name: &str) -> Result<Self, Refusal> {
        match part {
            "drawing" => Ok(Self::Drawing(name.parse()?)),
            "syntax" => Ok(Self::Syntax(Name::new(name)?)),
            _ => Err(ErrorCode::InvalidArgument.into()),
        }
    }
}
