//! How each command's outcome is written and read.
//!
//! One `written` and one `read` a type, each matching every arm, so an arm
//! added to an outcome does not compile until it has a spelling both ways.

use serde_json::Value;

use super::{
    AgentAction, CacheOutcome, CleanOutcome, ClearOutcome, EffortOutcome, Forced, Group,
    ImageRefused, LoginOutcome, LogoutOutcome, ModelOutcome, NotesOutcome, Problem, Release,
    Resource, ResumeOutcome, Retained, RoomOutcome, SandboxOutcome, SettingOutcome, Shown,
    SpeedOutcome, Standing, Stop, ThemeOutcome, TurnOutcome, maybe_problem,
};
use crate::bounds::{IMAGE_BYTES, Name};
use crate::error::{ErrorCode, Refusal};
use crate::wire::{self, Fields, Writing};

/// `object`, with `problem` under `key` where there is one.
fn noting(object: Writing, key: &str, problem: Option<&Problem>) -> Writing {
    object.maybe(key, problem.map(Problem::written))
}

/// The problem an arm is nothing but.
fn failed(kind: &str, problem: &Problem) -> Writing {
    Writing::kind(kind).with("problem", problem.written())
}

fn problem(fields: &mut Fields) -> Result<Problem, Refusal> {
    Problem::read(fields.take("problem")?)
}

impl TurnOutcome {
    pub(super) fn written(&self) -> Value {
        match self {
            Self::Ran { stop } => Writing::kind("ran").with("stop", stop.as_str()),
            Self::Rejected { guard, why, stop } => Writing::kind("rejected")
                .text("guard", guard)
                .text("why", why)
                .maybe("stop", stop.map(Stop::as_str)),
            Self::Undecided { problem, stop } => {
                failed("undecided", problem).maybe("stop", stop.map(Stop::as_str))
            }
            Self::Failed(problem) => failed("failed", problem),
            Self::Warned {
                route,
                sentence,
                source,
            } => Writing::kind("warned")
                .text("route", route)
                .text("sentence", sentence)
                .text("source", source),
        }
        .finish()
    }

    pub(super) fn read(value: Value) -> Result<Self, Refusal> {
        let mut fields = Fields::of(value)?;
        let turn = match fields.kind()?.as_str() {
            "warned" => Self::Warned {
                route: fields.text("route")?,
                sentence: fields.text("sentence")?,
                source: fields.text("source")?,
            },
            "ran" => Self::Ran {
                stop: Stop::named(&fields.string("stop")?)?,
            },
            "rejected" => Self::Rejected {
                guard: fields.text("guard")?,
                why: fields.text("why")?,
                stop: Stop::maybe(&mut fields)?,
            },
            "undecided" => Self::Undecided {
                problem: problem(&mut fields)?,
                stop: Stop::maybe(&mut fields)?,
            },
            "failed" => Self::Failed(problem(&mut fields)?),
            _ => return Err(ErrorCode::Malformed.into()),
        };
        fields.done()?;
        Ok(turn)
    }
}

impl RoomOutcome {
    pub(super) fn written(&self) -> Value {
        match self {
            Self::Made { replaced } => Writing::kind("made").with("replaced", *replaced),
            Self::Nothing => Writing::kind("nothing"),
            Self::Stopped => Writing::kind("stopped"),
            Self::Failed(problem) => failed("failed", problem),
        }
        .finish()
    }

    pub(super) fn read(value: Value) -> Result<Self, Refusal> {
        let mut fields = Fields::of(value)?;
        let room = match fields.kind()?.as_str() {
            "made" => Self::Made {
                replaced: fields.number("replaced")?,
            },
            "nothing" => Self::Nothing,
            "stopped" => Self::Stopped,
            "failed" => Self::Failed(problem(&mut fields)?),
            _ => return Err(ErrorCode::Malformed.into()),
        };
        fields.done()?;
        Ok(room)
    }
}

impl ClearOutcome {
    pub(super) fn written(&self) -> Value {
        match self {
            Self::Nothing => Writing::kind("nothing"),
            Self::Started { unclosed } => {
                noting(Writing::kind("started"), "unclosed", unclosed.as_ref())
            }
            Self::Failed(problem) => failed("failed", problem),
        }
        .finish()
    }

    pub(super) fn read(value: Value) -> Result<Self, Refusal> {
        let mut fields = Fields::of(value)?;
        let cleared = match fields.kind()?.as_str() {
            "nothing" => Self::Nothing,
            "started" => Self::Started {
                unclosed: maybe_problem(&mut fields, "unclosed")?,
            },
            "failed" => Self::Failed(problem(&mut fields)?),
            _ => return Err(ErrorCode::Malformed.into()),
        };
        fields.done()?;
        Ok(cleared)
    }
}

impl ResumeOutcome {
    pub(super) fn written(&self) -> Value {
        match self {
            Self::Same => Writing::kind("same"),
            Self::Picked { unclosed } => {
                noting(Writing::kind("picked"), "unclosed", unclosed.as_ref())
            }
            Self::Unknown => Writing::kind("unknown"),
            Self::NextLaunch => Writing::kind("next_launch"),
            Self::Failed(problem) => failed("failed", problem),
        }
        .finish()
    }

    pub(super) fn read(value: Value) -> Result<Self, Refusal> {
        let mut fields = Fields::of(value)?;
        let resumed = match fields.kind()?.as_str() {
            "same" => Self::Same,
            "picked" => Self::Picked {
                unclosed: maybe_problem(&mut fields, "unclosed")?,
            },
            "unknown" => Self::Unknown,
            "next_launch" => Self::NextLaunch,
            "failed" => Self::Failed(problem(&mut fields)?),
            _ => return Err(ErrorCode::Malformed.into()),
        };
        fields.done()?;
        Ok(resumed)
    }
}

impl ModelOutcome {
    pub(super) fn written(&self) -> Value {
        match self {
            Self::Unsupported => Writing::kind("unsupported"),
            Self::Unreachable(problem) => failed("unreachable", problem),
            Self::CacheHeld(problem) => failed("cache_held", problem),
            Self::Taken {
                retained,
                unwritten,
            } => noting(
                retained.onto(Writing::kind("taken")),
                "unwritten",
                unwritten.as_ref(),
            ),
            Self::MovedOff {
                provider,
                retained,
                unwritten,
            } => noting(
                retained.onto(Writing::kind("moved_off").text("provider", provider)),
                "unwritten",
                unwritten.as_ref(),
            ),
            Self::MovedOnto { onto, unwritten } => noting(
                Writing::kind("moved_onto").text("onto", onto),
                "unwritten",
                unwritten.as_ref(),
            ),
        }
        .finish()
    }

    pub(super) fn read(value: Value) -> Result<Self, Refusal> {
        let mut fields = Fields::of(value)?;
        let model = match fields.kind()?.as_str() {
            "unsupported" => Self::Unsupported,
            "unreachable" => Self::Unreachable(problem(&mut fields)?),
            "cache_held" => Self::CacheHeld(problem(&mut fields)?),
            "taken" => Self::Taken {
                retained: Retained::from(&mut fields)?,
                unwritten: maybe_problem(&mut fields, "unwritten")?,
            },
            "moved_off" => Self::MovedOff {
                provider: fields.text("provider")?,
                retained: Retained::from(&mut fields)?,
                unwritten: maybe_problem(&mut fields, "unwritten")?,
            },
            "moved_onto" => Self::MovedOnto {
                onto: fields.text("onto")?,
                unwritten: maybe_problem(&mut fields, "unwritten")?,
            },
            _ => return Err(ErrorCode::Malformed.into()),
        };
        fields.done()?;
        Ok(model)
    }
}

impl EffortOutcome {
    pub(super) fn written(&self) -> Value {
        match self {
            Self::Unasked => Writing::kind("unasked"),
            Self::Unsupported => Writing::kind("unsupported"),
            Self::Taken { unwritten } => {
                noting(Writing::kind("taken"), "unwritten", unwritten.as_ref())
            }
        }
        .finish()
    }

    pub(super) fn read(value: Value) -> Result<Self, Refusal> {
        let mut fields = Fields::of(value)?;
        let effort = match fields.kind()?.as_str() {
            "unasked" => Self::Unasked,
            "unsupported" => Self::Unsupported,
            "taken" => Self::Taken {
                unwritten: maybe_problem(&mut fields, "unwritten")?,
            },
            _ => return Err(ErrorCode::Malformed.into()),
        };
        fields.done()?;
        Ok(effort)
    }
}

impl SpeedOutcome {
    pub(super) fn written(&self) -> Value {
        match self {
            Self::Unasked => Writing::kind("unasked"),
            Self::Unsupported => Writing::kind("unsupported"),
            Self::Own => Writing::kind("own"),
            Self::Taken { unwritten } => {
                noting(Writing::kind("taken"), "unwritten", unwritten.as_ref())
            }
        }
        .finish()
    }

    pub(super) fn read(value: Value) -> Result<Self, Refusal> {
        let mut fields = Fields::of(value)?;
        let speed = match fields.kind()?.as_str() {
            "unasked" => Self::Unasked,
            "unsupported" => Self::Unsupported,
            "own" => Self::Own,
            "taken" => Self::Taken {
                unwritten: maybe_problem(&mut fields, "unwritten")?,
            },
            _ => return Err(ErrorCode::Malformed.into()),
        };
        fields.done()?;
        Ok(speed)
    }
}

impl LoginOutcome {
    pub(super) fn written(&self) -> Value {
        match self {
            Self::Unusable(problem) => failed("unusable", problem),
            Self::Elsewhere => Writing::kind("elsewhere"),
            Self::CacheHeld(problem) => failed("cache_held", problem),
            Self::Serving {
                retained,
                unwritten,
            } => noting(
                retained.onto(Writing::kind("serving")),
                "unwritten",
                unwritten.as_ref(),
            ),
            Self::AgentConnected { said, onto } => Writing::kind("agent_connected")
                .text("said", said)
                .maybe("onto", onto.as_ref().map(Name::as_str)),
            Self::ConnectUnsaved { said, problem } => {
                failed("connect_unsaved", problem).text("said", said)
            }
            Self::Undecided => Writing::kind("undecided"),
            Self::NextLaunch {
                provider,
                unwritten,
            } => noting(
                Writing::kind("next_launch").text("provider", provider),
                "unwritten",
                unwritten.as_ref(),
            ),
            Self::Stored { provider } => Writing::kind("stored").text("provider", provider),
            Self::MovedOff {
                provider,
                retained,
                unwritten,
            } => noting(
                retained.onto(Writing::kind("moved_off").text("provider", provider)),
                "unwritten",
                unwritten.as_ref(),
            ),
            Self::AgentChosen { action } => {
                Writing::kind("agent_chosen").with("action", action.written())
            }
        }
        .finish()
    }

    pub(super) fn read(value: Value) -> Result<Self, Refusal> {
        let mut fields = Fields::of(value)?;
        let login = match fields.kind()?.as_str() {
            "unusable" => Self::Unusable(problem(&mut fields)?),
            "elsewhere" => Self::Elsewhere,
            "cache_held" => Self::CacheHeld(problem(&mut fields)?),
            "serving" => Self::Serving {
                retained: Retained::from(&mut fields)?,
                unwritten: maybe_problem(&mut fields, "unwritten")?,
            },
            "agent_connected" => Self::AgentConnected {
                said: fields.text("said")?,
                onto: fields
                    .maybe("onto")
                    .map(|value| Name::new(value.as_str().ok_or(ErrorCode::Malformed)?))
                    .transpose()?,
            },
            "connect_unsaved" => Self::ConnectUnsaved {
                said: fields.text("said")?,
                problem: problem(&mut fields)?,
            },
            "undecided" => Self::Undecided,
            "next_launch" => Self::NextLaunch {
                provider: fields.text("provider")?,
                unwritten: maybe_problem(&mut fields, "unwritten")?,
            },
            "stored" => Self::Stored {
                provider: fields.text("provider")?,
            },
            "moved_off" => Self::MovedOff {
                provider: fields.text("provider")?,
                retained: Retained::from(&mut fields)?,
                unwritten: maybe_problem(&mut fields, "unwritten")?,
            },
            "agent_chosen" => Self::AgentChosen {
                action: AgentAction::read(fields.take("action")?)?,
            },
            _ => return Err(ErrorCode::Malformed.into()),
        };
        fields.done()?;
        Ok(login)
    }
}

impl AgentAction {
    fn written(&self) -> Value {
        match self {
            Self::Install { agent, version } => Writing::kind("install")
                .with("agent", agent.as_str())
                .with("version", version.as_str()),
            Self::Update { agent } => Writing::kind("update").with("agent", agent.as_str()),
            Self::Rollback { agent } => Writing::kind("rollback").with("agent", agent.as_str()),
            Self::SignIn { instance, method } => Writing::kind("sign_in")
                .with("instance", instance.as_str())
                .with("method", method.as_str()),
            Self::TryOwn { agent, program } => Writing::kind("try_own")
                .with("agent", agent.as_str())
                .text("program", program),
        }
        .finish()
    }

    fn read(value: Value) -> Result<Self, Refusal> {
        let mut fields = Fields::of(value)?;
        let action = match fields.kind()?.as_str() {
            "install" => Self::Install {
                agent: fields.name("agent")?,
                version: fields.name("version")?,
            },
            "update" => Self::Update {
                agent: fields.name("agent")?,
            },
            "rollback" => Self::Rollback {
                agent: fields.name("agent")?,
            },
            "sign_in" => Self::SignIn {
                instance: fields.name("instance")?,
                method: fields.name("method")?,
            },
            "try_own" => Self::TryOwn {
                agent: fields.name("agent")?,
                program: fields.text("program")?,
            },
            _ => return Err(ErrorCode::Malformed.into()),
        };
        fields.done()?;
        Ok(action)
    }
}

impl Standing {
    fn written(&self) -> Value {
        match self {
            Self::Environment(variable) => Writing::kind("environment").text("variable", variable),
            Self::StoredKey => Writing::kind("stored_key"),
            Self::Subscription => Writing::kind("subscription"),
            Self::External { instance } => Writing::kind("external").text("instance", instance),
        }
        .finish()
    }

    fn read(value: Value) -> Result<Self, Refusal> {
        let mut fields = Fields::of(value)?;
        let standing = match fields.kind()?.as_str() {
            "environment" => Self::Environment(fields.text("variable")?),
            "stored_key" => Self::StoredKey,
            "subscription" => Self::Subscription,
            "external" => Self::External {
                instance: fields.text("instance")?,
            },
            _ => return Err(ErrorCode::Malformed.into()),
        };
        fields.done()?;
        Ok(standing)
    }
}

impl LogoutOutcome {
    pub(super) fn written(&self) -> Value {
        match self {
            Self::CacheHeld(problem) => failed("cache_held", problem),
            Self::Unforgotten { retained, problem } => {
                retained.onto(failed("unforgotten", problem))
            }
            Self::Kept { retained } => retained.onto(Writing::kind("kept")),
            Self::StillServed { retained, standing } => retained
                .onto(Writing::kind("still_served"))
                .with("standing", standing.written()),
            Self::SignedOut { retained } => retained.onto(Writing::kind("signed_out")),
            Self::Disconnected { said } => Writing::kind("disconnected").text("said", said),
            Self::NewWorkDisabledWorkNotConfirmedStopped { said } => {
                Writing::kind("new_work_disabled_work_not_confirmed_stopped").text("said", said)
            }
            Self::StoppedForThisRunOnly { said, problem } => {
                failed("stopped_for_this_run_only", problem).text("said", said)
            }
            Self::IntegrationRemoved { said } => {
                Writing::kind("integration_removed").text("said", said)
            }
            Self::AgentSignedOut { said } => Writing::kind("agent_signed_out").text("said", said),
            Self::SignOutUnverified { said } => {
                Writing::kind("sign_out_unverified").text("said", said)
            }
            Self::StillReferenced { said } => Writing::kind("still_referenced").text("said", said),
            Self::HoldUnkept { said, problem } => failed("hold_unkept", problem).text("said", said),
            Self::Undecided => Writing::kind("undecided"),
        }
        .finish()
    }

    pub(super) fn read(value: Value) -> Result<Self, Refusal> {
        let mut fields = Fields::of(value)?;
        let logout = match fields.kind()?.as_str() {
            "cache_held" => Self::CacheHeld(problem(&mut fields)?),
            "unforgotten" => Self::Unforgotten {
                retained: Retained::from(&mut fields)?,
                problem: problem(&mut fields)?,
            },
            "kept" => Self::Kept {
                retained: Retained::from(&mut fields)?,
            },
            "still_served" => Self::StillServed {
                retained: Retained::from(&mut fields)?,
                standing: Standing::read(fields.take("standing")?)?,
            },
            "signed_out" => Self::SignedOut {
                retained: Retained::from(&mut fields)?,
            },
            "disconnected" => Self::Disconnected {
                said: fields.text("said")?,
            },
            "new_work_disabled_work_not_confirmed_stopped" => {
                Self::NewWorkDisabledWorkNotConfirmedStopped {
                    said: fields.text("said")?,
                }
            }
            "stopped_for_this_run_only" => Self::StoppedForThisRunOnly {
                said: fields.text("said")?,
                problem: problem(&mut fields)?,
            },
            "integration_removed" => Self::IntegrationRemoved {
                said: fields.text("said")?,
            },
            "agent_signed_out" => Self::AgentSignedOut {
                said: fields.text("said")?,
            },
            "sign_out_unverified" => Self::SignOutUnverified {
                said: fields.text("said")?,
            },
            "still_referenced" => Self::StillReferenced {
                said: fields.text("said")?,
            },
            "hold_unkept" => Self::HoldUnkept {
                said: fields.text("said")?,
                problem: problem(&mut fields)?,
            },
            "undecided" => Self::Undecided,
            _ => return Err(ErrorCode::Malformed.into()),
        };
        fields.done()?;
        Ok(logout)
    }
}

impl Resource {
    fn written(&self) -> Value {
        Writing::new()
            .text("state", &self.state)
            .maybe("expires_at", self.expires_at)
            .text("isolation", &self.isolation)
            .with("exclusive", self.exclusive)
            .text("protocol", &self.protocol)
            .finish()
    }

    fn read(value: Value) -> Result<Self, Refusal> {
        let mut fields = Fields::of(value)?;
        let resource = Self {
            state: fields.text("state")?,
            expires_at: fields.maybe_number("expires_at")?,
            isolation: fields.text("isolation")?,
            exclusive: fields.flag("exclusive")?,
            protocol: fields.text("protocol")?,
        };
        fields.done()?;
        Ok(resource)
    }
}

impl CacheOutcome {
    pub(super) fn written(&self) -> Value {
        match self {
            Self::Listed {
                resources,
                truncated,
            } => Writing::kind("listed")
                .with(
                    "resources",
                    resources.iter().map(Resource::written).collect::<Vec<_>>(),
                )
                .with("truncated", *truncated),
            Self::Failed(problem) => failed("failed", problem),
        }
        .finish()
    }

    pub(super) fn read(value: Value) -> Result<Self, Refusal> {
        let mut fields = Fields::of(value)?;
        let cache = match fields.kind()?.as_str() {
            "listed" => Self::Listed {
                resources: fields
                    .list("resources")?
                    .into_iter()
                    .map(Resource::read)
                    .collect::<Result<_, _>>()?,
                truncated: fields.flag("truncated")?,
            },
            "failed" => Self::Failed(problem(&mut fields)?),
            _ => return Err(ErrorCode::Malformed.into()),
        };
        fields.done()?;
        Ok(cache)
    }
}

impl CleanOutcome {
    pub(super) fn written(&self) -> Value {
        match self {
            Self::Counted {
                inspected,
                deleted,
                ambiguous,
                orphaned,
            } => Writing::kind("counted")
                .with("inspected", *inspected)
                .with("deleted", *deleted)
                .with("ambiguous", *ambiguous)
                .with("orphaned", *orphaned),
            Self::Failed(problem) => failed("failed", problem),
        }
        .finish()
    }

    pub(super) fn read(value: Value) -> Result<Self, Refusal> {
        let mut fields = Fields::of(value)?;
        let cleaned = match fields.kind()?.as_str() {
            "counted" => Self::Counted {
                inspected: fields.number("inspected")?,
                deleted: fields.number("deleted")?,
                ambiguous: fields.number("ambiguous")?,
                orphaned: fields.number("orphaned")?,
            },
            "failed" => Self::Failed(problem(&mut fields)?),
            _ => return Err(ErrorCode::Malformed.into()),
        };
        fields.done()?;
        Ok(cleaned)
    }
}

impl SandboxOutcome {
    pub(super) fn written(&self) -> Value {
        match self {
            Self::Set { enabled } => Writing::kind("set").with("enabled", *enabled),
            Self::Unchanged(problem) => failed("unchanged", problem),
        }
        .finish()
    }

    pub(super) fn read(value: Value) -> Result<Self, Refusal> {
        let mut fields = Fields::of(value)?;
        let sandbox = match fields.kind()?.as_str() {
            "set" => Self::Set {
                enabled: fields.flag("enabled")?,
            },
            "unchanged" => Self::Unchanged(problem(&mut fields)?),
            _ => return Err(ErrorCode::Malformed.into()),
        };
        fields.done()?;
        Ok(sandbox)
    }
}

impl ThemeOutcome {
    pub(super) fn written(&self) -> Value {
        match self {
            Self::Remembered => Writing::kind("remembered"),
            Self::Unwritten(problem) => failed("unwritten", problem),
        }
        .finish()
    }

    pub(super) fn read(value: Value) -> Result<Self, Refusal> {
        let mut fields = Fields::of(value)?;
        let theme = match fields.kind()?.as_str() {
            "remembered" => Self::Remembered,
            "unwritten" => Self::Unwritten(problem(&mut fields)?),
            _ => return Err(ErrorCode::Malformed.into()),
        };
        fields.done()?;
        Ok(theme)
    }
}

impl SettingOutcome {
    pub(super) fn written(&self) -> Value {
        match self {
            Self::Remembered => Writing::kind("remembered"),
            Self::Forced(by) => Writing::kind("forced").with(
                "by",
                match by {
                    Forced::Environment => "environment",
                    Forced::Project => "project",
                },
            ),
            Self::Unwritten(problem) => failed("unwritten", problem),
        }
        .finish()
    }

    pub(super) fn read(value: Value) -> Result<Self, Refusal> {
        let mut fields = Fields::of(value)?;
        let setting = match fields.kind()?.as_str() {
            "remembered" => Self::Remembered,
            "forced" => Self::Forced(match fields.string("by")?.as_str() {
                "environment" => Forced::Environment,
                "project" => Forced::Project,
                _ => return Err(ErrorCode::Malformed.into()),
            }),
            "unwritten" => Self::Unwritten(problem(&mut fields)?),
            _ => return Err(ErrorCode::Malformed.into()),
        };
        fields.done()?;
        Ok(setting)
    }
}

impl Group {
    fn written(&self) -> Value {
        Writing::new()
            .with("kind", self.kind.as_str())
            .with("count", self.count)
            .finish()
    }

    fn read(value: Value) -> Result<Self, Refusal> {
        let mut fields = Fields::of(value)?;
        let group = Self {
            kind: fields.name("kind")?,
            count: fields.number("count")?,
        };
        fields.done()?;
        Ok(group)
    }
}

impl Release {
    fn written(&self) -> Value {
        Writing::new()
            .with("version", self.version.as_str())
            .with("date", self.date.as_str())
            .with(
                "groups",
                self.groups.iter().map(Group::written).collect::<Vec<_>>(),
            )
            .maybe("text", self.text.as_ref().map(wire::written))
            .finish()
    }

    fn read(value: Value) -> Result<Self, Refusal> {
        let mut fields = Fields::of(value)?;
        let release = Self {
            version: fields.name("version")?,
            date: fields.name("date")?,
            groups: fields
                .list("groups")?
                .into_iter()
                .map(Group::read)
                .collect::<Result<_, _>>()?,
            text: fields.maybe("text").map(wire::text).transpose()?,
        };
        fields.done()?;
        Ok(release)
    }
}

impl NotesOutcome {
    pub(super) fn written(&self) -> Value {
        match self {
            Self::Listed {
                releases,
                running,
                truncated,
            } => Writing::kind("listed")
                .with(
                    "releases",
                    releases.iter().map(Release::written).collect::<Vec<_>>(),
                )
                .with("running", running.as_str())
                .with("truncated", *truncated),
            Self::One(release) => Writing::kind("one").with("release", release.written()),
            Self::Unknown { newest } => Writing::kind("unknown").with("newest", newest.as_str()),
            Self::NotAVersion { newest } => {
                Writing::kind("not_a_version").with("newest", newest.as_str())
            }
        }
        .finish()
    }

    pub(super) fn read(value: Value) -> Result<Self, Refusal> {
        let mut fields = Fields::of(value)?;
        let notes = match fields.kind()?.as_str() {
            "listed" => Self::Listed {
                releases: fields
                    .list("releases")?
                    .into_iter()
                    .map(Release::read)
                    .collect::<Result<_, _>>()?,
                running: fields.name("running")?,
                truncated: fields.flag("truncated")?,
            },
            "one" => Self::One(Release::read(fields.take("release")?)?),
            "unknown" => Self::Unknown {
                newest: fields.name("newest")?,
            },
            "not_a_version" => Self::NotAVersion {
                newest: fields.name("newest")?,
            },
            _ => return Err(ErrorCode::Malformed.into()),
        };
        fields.done()?;
        Ok(notes)
    }
}

/// An image shown, or why it is not, as one object whose kind says which: the
/// PNG as base64 beside its size, or the reason alone.
pub(super) fn image(image: &Result<Shown, ImageRefused>) -> Value {
    match image {
        Ok(Shown { png, pixels }) => Writing::kind("shown")
            .bytes("png", png)
            .with("width", pixels.0)
            .with("height", pixels.1),
        Err(why) => Writing::kind(why.as_str()),
    }
    .finish()
}

/// The image [`image`] wrote: a PNG over [`IMAGE_BYTES`] is refused by the
/// length of its base64, before any of it is decoded.
pub(super) fn read_image(value: Value) -> Result<Result<Shown, ImageRefused>, Refusal> {
    let mut fields = Fields::of(value)?;
    let kind = fields.kind()?;
    let image = if kind == "shown" {
        let png = fields.bytes("png", IMAGE_BYTES)?;
        let mut side = |key| {
            u32::try_from(fields.number(key)?)
                .ok()
                .filter(|side| *side > 0)
                .ok_or_else(|| Refusal::new(ErrorCode::Malformed))
        };
        let pixels = (side("width")?, side("height")?);
        Ok(Shown { png, pixels })
    } else {
        Err(ImageRefused::EVERY
            .into_iter()
            .find(|why| why.as_str() == kind)
            .ok_or(ErrorCode::Malformed)?)
    };
    fields.done()?;
    Ok(image)
}
