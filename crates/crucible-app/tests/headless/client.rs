//! The same conversation, driven only by what a client could have sent.
//!
//! Every request here is written to the bytes it would travel as and read
//! back before the application sees it, and every decision about a pending
//! action arrives the same way. What the tests then read is what a client
//! would be handed: a response, a snapshot, progress — and, beside those, the
//! one thing no client is handed, whether the tool ran.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant, UNIX_EPOCH};

use crucible_agents::{AgentBuilder, Model};
use crucible_app::Conversation;
use crucible_app::client::{self, Ended, Front, Performed, Shown};
use crucible_app::switching::{LoggedIn, LoggedOut};
use crucible_builtins::{Ledger, Read};
use crucible_client_api::{
    Capabilities, ClearOutcome, Command, Correlation, Cost, Decision, ErrorCode, Forced, Lasting,
    Limit, LimitGroup, Limits, Missing, Mode, ModelOutcome, Name, NotesOutcome, Outcome, Palette,
    Pending, PendingId, Percent, Progress, Prompt, Reading, Refusal, Request, Response,
    ResumeOutcome, Ruling, SettingOutcome, Snapshot, Stop, SummaryKind, Text, Theme, TurnOutcome,
    Window as LimitWindow,
};
use crucible_models::{Asked, Delta, ProviderError};
use crucible_runner::{EventEnvelope, Runner, Tools};
use crucible_runtime::{Aside, BoxFuture, Cancel, Steer};
use crucible_session::Session;
use crucible_tools::{
    Approved, DescribeTool, Permission, Rules, Sensitivity, Summary, Target, Tool, ToolContext,
    ToolError, ToolOutput,
};
use crucible_types::{
    AgentId, GroupName, InputTokenUsage, ModelGroup, ModelKey, PlanWindows, ProviderUsage, Scope,
    StopReason, ToolArgs, ToolId, Window, WindowReading,
};

use super::{Desk as Standing, Failed, Script, Tree, saying, unset};

/// The name the counting tool is offered and called by.
const WRITE: &str = "write";

/// Changes a file it never names, and counts how often it was let.
#[derive(Debug)]
pub(super) struct Counting(pub(super) Arc<AtomicUsize>);

impl DescribeTool for Counting {
    fn name(&self) -> &str {
        WRITE
    }

    fn schema(&self) -> &'static str {
        r#"{"type":"object","properties":{}}"#
    }
}

impl Tool for Counting {
    fn validate(&self, _args: &ToolArgs) -> Result<(), ToolError> {
        Ok(())
    }

    fn sensitivity(&self, _args: &ToolArgs) -> Sensitivity {
        Sensitivity::MutatesFile {
            target: Target::unresolved(),
        }
    }

    fn summary(&self, args: &ToolArgs) -> Summary {
        Summary::new(args.as_str())
    }

    fn run<'a>(
        &'a self,
        _approved: Approved,
        _context: &'a ToolContext<'_>,
    ) -> BoxFuture<'a, Result<ToolOutput, ToolError>> {
        Box::pin(async move {
            self.0.fetch_add(1, Ordering::Relaxed);
            Ok(ToolOutput::ok("done"))
        })
    }
}

/// One round in which the model reaches for the counting tool.
pub(super) fn calling() -> Vec<Delta> {
    vec![
        Delta::ToolStarted {
            id: ToolId::new("a"),
            name: WRITE.into(),
        },
        Delta::ToolArgs("{}".into()),
        Delta::Stopped(StopReason::WantsTools),
    ]
}

/// A conversation over `script` that asks before anything is changed, with
/// the counting tool on offer.
fn asking(tree: &Tree, script: Script) -> Result<(Conversation, Arc<AtomicUsize>), Failed> {
    asking_on(tree, script, None)
}

/// [`asking`], with the provider the registry calls `serving` answering.
fn asking_on(
    tree: &Tree,
    script: Script,
    serving: Option<&'static str>,
) -> Result<(Conversation, Arc<AtomicUsize>), Failed> {
    asking_under(tree, script, serving, None)
}

/// [`asking_on`], of a model whose window holds `window` tokens, where it said.
fn asking_under(
    tree: &Tree,
    script: Script,
    serving: Option<&'static str>,
    window: Option<u32>,
) -> Result<(Conversation, Arc<AtomicUsize>), Failed> {
    let ran = Arc::new(AtomicUsize::new(0));
    let mut tools = Tools::new();
    tools.add_builtin(Counting(Arc::clone(&ran)))?;
    Ok((offering(tree, script, serving, window, tools)?, ran))
}

/// A conversation over `script` that asks before anything is changed, with
/// `tools` on offer.
fn offering(
    tree: &Tree,
    script: Script,
    serving: Option<&'static str>,
    window: Option<u32>,
    tools: Tools,
) -> Result<Conversation, Failed> {
    offering_as(tree, script, serving, scripted("script", window), tools)
}

/// The model a scripted conversation is settled on, called `named`.
fn scripted(named: &'static str, window: Option<u32>) -> Model {
    Model {
        name: named.into(),
        max_tokens: 64,
        window,
        accepts: None,
        effort: None,
    }
}

/// [`offering`], with the conversation settled on `model`.
fn offering_as(
    tree: &Tree,
    script: Script,
    serving: Option<&'static str>,
    model: Model,
    tools: Tools,
) -> Result<Conversation, Failed> {
    let session = Arc::new(Session::start(&tree.sessions(), &tree.workspace()?, None)?);
    let agent = AgentBuilder::new(AgentId::new("test"), model);
    let work = tree.0.join("work");
    let conversation = Conversation::recording(session, serving, |session| {
        Runner::new(
            Box::new(script),
            tools,
            agent.build(),
            crucible_context::ContextInputs::new(work),
            session,
        )
        .permitting(Permission::with(crucible_tools::Mode::Ask, Rules::new()))
    });

    Ok(conversation)
}

/// The one syntax theme the host in these tests reads code in.
const READ: &str = "a theme this host reads";

/// Whether the host in these tests reads code in `named`.
fn reads(named: &str) -> bool {
    named == READ
}

/// The release the host in these tests has had.
const RELEASED: &str = "0.1.0";

/// What the host in these tests answers for its release notes: no release
/// where none is named, with `RELEASED` as the version running, and a version
/// named said back as it arrived.
fn notes(version: Option<&str>) -> Result<NotesOutcome, Refusal> {
    Ok(match version {
        None => NotesOutcome::Listed {
            releases: Vec::new(),
            running: Name::new(RELEASED)?,
            truncated: false,
        },
        Some(named) => NotesOutcome::Unknown {
            newest: Name::new(named)?,
        },
    })
}

/// Requests numbered in the order they were made, each one read back off the
/// bytes it travels as.
#[derive(Default)]
struct Wire(u64);

impl Wire {
    fn sent(&mut self, command: Command) -> Result<Request, Failed> {
        self.0 += 1;
        let request = Request::new(Capabilities::every(), Correlation::new(self.0), command);
        let bytes = request.encode()?;

        Request::decode(&bytes).map_err(|refused| refused.refusal.into())
    }
}

/// A response as its reader would have it: written, and read back.
fn received(response: &Response) -> Result<Response, Failed> {
    Ok(Response::decode(&response.encode()?)?)
}

/// How a client answers the next thing put to it.
#[derive(Debug, Clone, Copy)]
enum Saying {
    /// A ruling on the action that is pending.
    Fitting(Ruling),
    /// A yes that names some other action.
    Elsewhere,
    /// A yes that names this action, whichever is pending.
    Naming(PendingId),
    /// Nothing, ever.
    Gone,
    /// About a warning: send anyway, or go back.
    Heeding(bool),
}

/// A client on the far side of a wire: it keeps what was put to it, and its
/// decisions reach the application only as a `decide` request's bytes.
struct Remote {
    script: std::vec::IntoIter<Saying>,
    wire: Wire,
    put: Vec<Pending>,
    refused: Vec<Refusal>,
}

impl Remote {
    fn new(script: Vec<Saying>) -> Self {
        Self {
            script: script.into_iter(),
            wire: Wire(1000),
            put: Vec::new(),
            refused: Vec::new(),
        }
    }
}

impl Front for Remote {
    fn put<'a>(
        &'a mut self,
        pending: &'a Pending,
        _shown: Shown<'a>,
    ) -> BoxFuture<'a, Option<Decision>> {
        Box::pin(async move {
            self.put.push(pending.clone());
            let decision = match self.script.next()? {
                Saying::Fitting(ruling) => ruled(pending.id(), ruling),
                Saying::Elsewhere => {
                    ruled(PendingId::new(pending.id().number() + 40), Ruling::Allow)
                }
                Saying::Naming(id) => ruled(id, Ruling::Allow),
                Saying::Gone => return None,
                Saying::Heeding(true) => Decision::Accepted { id: pending.id() },
                Saying::Heeding(false) => Decision::Declined { id: pending.id() },
            };
            let sent = self.wire.sent(Command::Decide(decision)).ok()?;

            match sent.command() {
                Command::Decide(decision) => Some(decision.clone()),
                _ => None,
            }
        })
    }

    fn refused(&mut self, refusal: Refusal) {
        self.refused.push(refusal);
    }
}

/// A ruling on `id`, for this call only.
const fn ruled(id: PendingId, ruling: Ruling) -> Decision {
    Decision::Ruled {
        id,
        ruling,
        lasting: Lasting::Once,
    }
}

/// Takes `request` as a turn, and hands back the response a client would read
/// beside the progress it would have been streamed.
fn turned(
    conversation: &mut Conversation,
    request: &Request,
    remote: &mut Remote,
) -> Result<(Response, Vec<Progress>), Failed> {
    let (events, reported) = mpsc::channel::<EventEnvelope>();
    let (cancel, steer, aside) = (Cancel::new(), Steer::new(), Aside::new());
    let ended: Ended = {
        let run = conversation.starting(&events, &cancel, &steer, &aside);
        super::runtime()?.block_on(client::turn(
            conversation,
            request,
            Box::default(),
            remote,
            &run,
        ))
    };
    drop(events);

    let mut streamed = Vec::new();
    let serving = conversation.serving();
    for envelope in reported.try_iter() {
        let event = envelope.into_event();
        if let Some(progress) = client::progress(
            request.capabilities(),
            &event,
            serving,
            conversation.questions(),
        ) {
            streamed.push(Progress::decode(&progress.encode()?)?);
        }
    }

    Ok((received(&ended.response(request))?, streamed))
}

fn prompt(words: &str) -> Result<Command, Failed> {
    Ok(Command::Prompt(Prompt::new(words)?))
}

#[test]
fn a_prompt_sent_as_bytes_is_answered_and_its_progress_streams_apart_from_where_it_stands()
-> Result<(), Failed> {
    let tree = Tree::new("client-prompt")?;
    let mut conversation = super::conversation(&tree, Script::new(vec![saying("hello")]), false)?;
    let mut wire = Wire::default();
    let request = wire.sent(prompt("hi")?)?;

    let (response, streamed) = turned(&mut conversation, &request, &mut Remote::new(Vec::new()))?;

    assert_eq!(response.correlation, Some(request.correlation()));
    assert_eq!(
        response.outcome,
        Outcome::Turn(TurnOutcome::Ran {
            stop: Stop::Yielded
        })
    );
    let said: String = streamed
        .iter()
        .filter_map(|progress| match progress {
            Progress::Delta { text } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(said, "hello");
    assert!(
        matches!(streamed.last(), Some(Progress::Finished { .. })),
        "{streamed:?}"
    );

    let standing = client::snapshot(&conversation);
    assert_eq!(Snapshot::decode(&standing.encode()?)?, standing);
    assert_eq!(standing.turns, 1);
    assert_eq!(standing.pending, None);
    assert_eq!(
        standing.session.as_ref(),
        conversation.session().id(),
        "a snapshot names the session the application is recording into"
    );
    Ok(())
}

#[test]
fn a_yes_on_the_wire_runs_the_tool_once_and_a_no_never() -> Result<(), Failed> {
    for (ruling, runs) in [(Ruling::Allow, 1), (Ruling::Deny, 0)] {
        let tree = Tree::new("client-ruling")?;
        let script = Script::new(vec![calling(), saying("after")]);
        let (mut conversation, ran) = asking(&tree, script)?;
        let mut remote = Remote::new(vec![Saying::Fitting(ruling)]);
        let request = Wire::default().sent(prompt("change it")?)?;

        let (response, _) = turned(&mut conversation, &request, &mut remote)?;

        // A no ends the turn, as it does at the terminal; what a client is
        // told is the sentence, under the one code a failed turn has.
        match (ruling, &response.outcome) {
            (Ruling::Allow, Outcome::Turn(TurnOutcome::Ran { stop })) => {
                assert_eq!(*stop, Stop::Yielded);
            }
            (Ruling::Deny, Outcome::Turn(TurnOutcome::Failed(problem))) => {
                assert_eq!(problem.code, ErrorCode::Failed);
                assert_eq!(problem.message.as_str(), "write was not allowed");
            }
            other => return Err(format!("{other:?}").into()),
        }
        assert_eq!(ran.load(Ordering::Relaxed), runs, "{ruling:?}");
        assert!(
            matches!(
                remote.put.as_slice(),
                [Pending::Permission { tool, .. }] if tool.as_str() == "write"
            ),
            "{:?}",
            remote.put
        );
        assert!(remote.refused.is_empty(), "{:?}", remote.refused);
    }
    Ok(())
}

#[test]
fn a_requested_read_says_its_argument_is_a_path() -> Result<(), Failed> {
    let tree = Tree::new("client-argument-kind")?;
    std::fs::write(tree.0.join("work").join("notes.txt"), "a note\n")?;
    let mut tools = Tools::new();
    tools.add_builtin(Read::new(tree.workspace()?, Ledger::new()))?;
    let reading = vec![
        Delta::ToolStarted {
            id: ToolId::new("r"),
            name: "read".into(),
        },
        Delta::ToolArgs(r#"{"path":"notes.txt"}"#.into()),
        Delta::Stopped(StopReason::WantsTools),
    ];
    let script = Script::new(vec![reading, saying("read it")]);
    let mut conversation = offering(&tree, script, None, None, tools)?;
    let request = Wire::default().sent(prompt("read the notes")?)?;

    let (_, streamed) = turned(&mut conversation, &request, &mut Remote::new(Vec::new()))?;

    let requested: Vec<&Progress> = streamed
        .iter()
        .filter(|progress| matches!(progress, Progress::ToolRequested { .. }))
        .collect();
    let [one] = requested.as_slice() else {
        return Err(format!("{streamed:?}").into());
    };
    let Progress::ToolRequested {
        tool, summary_kind, ..
    } = one
    else {
        return Err(format!("{one:?}").into());
    };
    assert_eq!(tool.as_str(), "read");
    assert_eq!(*summary_kind, SummaryKind::Path);
    let frame: serde_json::Value = serde_json::from_slice(&one.encode()?)?;
    assert_eq!(
        frame
            .get("summary_kind")
            .and_then(serde_json::Value::as_str),
        Some("path"),
        "{frame}"
    );
    Ok(())
}

#[test]
fn a_yes_composed_for_one_turn_settles_nothing_in_the_next() -> Result<(), Failed> {
    let tree = Tree::new("client-two-turns")?;
    let script = Script::new(vec![calling(), saying("once"), calling(), saying("twice")]);
    let (mut conversation, ran) = asking(&tree, script)?;
    let mut wire = Wire::default();

    let mut first = Remote::new(vec![Saying::Fitting(Ruling::Allow)]);
    let request = wire.sent(prompt("change it")?)?;
    turned(&mut conversation, &request, &mut first)?;
    assert_eq!(ran.load(Ordering::Relaxed), 1);
    let earlier = first
        .put
        .first()
        .map(Pending::id)
        .ok_or("nothing was put")?;

    // The yes that let turn one's call, word for word, and then nobody.
    let mut second = Remote::new(vec![Saying::Naming(earlier), Saying::Gone]);
    let request = wire.sent(prompt("and again")?)?;
    turned(&mut conversation, &request, &mut second)?;

    assert_eq!(
        ran.load(Ordering::Relaxed),
        1,
        "turn one's yes let turn two's call"
    );
    let later = second
        .put
        .first()
        .map(Pending::id)
        .ok_or("nothing was put")?;
    assert_ne!(earlier, later, "two turns showed one identity");
    assert_eq!(
        second
            .refused
            .iter()
            .map(|refusal| refusal.code())
            .collect::<Vec<_>>(),
        [ErrorCode::StaleDecision]
    );
    Ok(())
}

#[test]
fn a_yes_naming_another_action_never_runs_the_tool_however_it_is_worded() -> Result<(), Failed> {
    let tree = Tree::new("client-stale")?;
    let script = Script::new(vec![calling(), saying("after")]);
    let (mut conversation, ran) = asking(&tree, script)?;
    // A yes for an action that is not the pending one, and then nobody: the
    // pending call was never answered, so it was never let.
    let mut remote = Remote::new(vec![Saying::Elsewhere, Saying::Gone]);
    let request = Wire::default().sent(prompt("change it")?)?;

    let (response, _) = turned(&mut conversation, &request, &mut remote)?;

    assert_eq!(ran.load(Ordering::Relaxed), 0);
    assert_eq!(
        remote
            .refused
            .iter()
            .map(|refusal| refusal.code())
            .collect::<Vec<_>>(),
        [ErrorCode::StaleDecision]
    );
    let ids: Vec<_> = remote.put.iter().map(Pending::id).collect();
    assert_eq!(
        ids.first(),
        ids.get(1),
        "the action that stayed pending is the one put again: {ids:?}"
    );
    assert!(matches!(response.outcome, Outcome::Turn(_)), "{response:?}");
    Ok(())
}

#[test]
fn a_decision_sent_outside_a_turn_settles_nothing() -> Result<(), Failed> {
    let tree = Tree::new("client-outside")?;
    let (mut conversation, ran) = asking(&tree, Script::new(Vec::new()))?;
    let standing = Standing::new(&tree, &[])?;
    let workspace = tree.workspace()?;
    let sessions = tree.sessions();
    let desk = client::Desk {
        switching: standing.with(),
        sessions: &sessions,
        workspace: &workspace,
        reads,
        environment: unset,
        notes,
    };
    let request = Wire::default().sent(Command::Decide(Decision::Ruled {
        id: PendingId::new(1),
        ruling: Ruling::Allow,
        lasting: Lasting::Session,
    }))?;

    let performed = super::runtime()?.block_on(client::perform(&mut conversation, &request, &desk));

    assert_eq!(
        received(&performed.response(&request))?.outcome,
        Outcome::Refused(ErrorCode::StaleDecision.into())
    );
    assert_eq!(ran.load(Ordering::Relaxed), 0);
    Ok(())
}

#[test]
fn a_decision_on_its_own_is_answered_the_same_at_every_door() -> Result<(), Failed> {
    let tree = Tree::new("client-lone-decision")?;
    let (mut conversation, ran) = asking(&tree, Script::new(Vec::new()))?;
    let standing = Standing::new(&tree, &[])?;
    let workspace = tree.workspace()?;
    let sessions = tree.sessions();
    let desk = client::Desk {
        switching: standing.with(),
        sessions: &sessions,
        workspace: &workspace,
        reads,
        environment: unset,
        notes,
    };
    let request = Wire::default().sent(Command::Decide(Decision::Ruled {
        id: PendingId::new(1),
        ruling: Ruling::Allow,
        lasting: Lasting::Session,
    }))?;
    let stale = Outcome::Refused(ErrorCode::StaleDecision.into());

    // Whichever door it is handed in at, no action is pending there for it to
    // be about, and a client is told that in one word rather than two.
    let performed = super::runtime()?.block_on(client::perform(&mut conversation, &request, &desk));
    assert_eq!(received(&performed.response(&request))?.outcome, stale);

    let kept = client::keep(&request, &desk);
    assert_eq!(received(&kept.response(&request))?.outcome, stale);

    let mut remote = Remote::new(vec![Saying::Fitting(Ruling::Allow)]);
    let (response, _) = turned(&mut conversation, &request, &mut remote)?;
    assert_eq!(response.outcome, stale);
    assert!(remote.put.is_empty());

    let cancel = Cancel::new();
    assert_eq!(client::interrupt(&request, &cancel), stale);
    assert!(!cancel.requested());

    assert_eq!(ran.load(Ordering::Relaxed), 0);
    Ok(())
}

#[test]
fn a_syntax_theme_this_host_does_not_read_is_refused_and_not_written_down() -> Result<(), Failed> {
    let tree = Tree::new("client-syntax-theme")?;
    let mut conversation = super::conversation(&tree, Script::new(Vec::new()), false)?;
    let standing = Standing::new(&tree, &[])?;
    let workspace = tree.workspace()?;
    let sessions = tree.sessions();
    let desk = client::Desk {
        switching: standing.with(),
        sessions: &sessions,
        workspace: &workspace,
        reads,
        environment: unset,
        notes,
    };
    let mut wire = Wire::default();
    let invalid = Outcome::Refused(ErrorCode::InvalidArgument.into());

    let unread = crucible_client_api::Name::new("no theme by this name")?;
    let request = wire.sent(Command::Theme(Theme::Syntax(unread)))?;
    let performed = super::runtime()?.block_on(client::perform(&mut conversation, &request, &desk));
    assert_eq!(received(&performed.response(&request))?.outcome, invalid);
    let kept = client::keep(&request, &desk);
    assert_eq!(received(&kept.response(&request))?.outcome, invalid);
    assert_eq!(super::written(&tree)?.syntax_theme(), None);

    // The one it does read is written down, through either door.
    let request = wire.sent(Command::Theme(Theme::Syntax(
        crucible_client_api::Name::new(READ)?,
    )))?;
    let kept = client::keep(&request, &desk);
    assert_eq!(
        received(&kept.response(&request))?.outcome,
        Outcome::Theme(crucible_client_api::ThemeOutcome::Remembered)
    );
    assert_eq!(super::written(&tree)?.syntax_theme(), Some(READ));
    Ok(())
}

/// A setting, as a client names it.
fn setting(name: &str, value: &str) -> Result<Command, Failed> {
    Ok(Command::Setting {
        name: Name::new(name)?,
        value: Name::new(value)?,
    })
}

/// A host started with the mouse's scroll speed in its environment.
fn scrolling(name: &str) -> Option<String> {
    (name == "CRUCIBLE_CODE_MOUSE_SCROLL_SPEED").then(|| "12".to_owned())
}

#[test]
fn a_settings_row_is_written_through_either_door_and_read_back() -> Result<(), Failed> {
    let tree = Tree::new("client-settings-written")?;
    let mut conversation = super::conversation(&tree, Script::new(Vec::new()), false)?;
    let standing = Standing::new(&tree, &[])?;
    let workspace = tree.workspace()?;
    let sessions = tree.sessions();
    let desk = client::Desk {
        switching: standing.with(),
        sessions: &sessions,
        workspace: &workspace,
        reads,
        environment: unset,
        notes,
    };
    let mut wire = Wire::default();
    let remembered = Outcome::Setting(SettingOutcome::Remembered);

    // While a turn has the conversation, as `/theme` is.
    let request = wire.sent(setting("output.scrollRail", "false")?)?;
    let kept = client::keep(&request, &desk);
    assert_eq!(received(&kept.response(&request))?.outcome, remembered);
    assert!(!super::written(&tree)?.scroll_rail());

    // And with the conversation in hand.
    let request = wire.sent(setting("env.CRUCIBLE_CODE_MOUSE_SCROLL_SPEED", "12")?)?;
    let performed = super::runtime()?.block_on(client::perform(&mut conversation, &request, &desk));
    assert_eq!(received(&performed.response(&request))?.outcome, remembered);
    let read = super::written(&tree)?;
    assert_eq!(read.scroll_speed(&unset)?.rows(), 12);
    assert!(
        !read.scroll_rail(),
        "the first answer stays beside the second"
    );

    let request = wire.sent(setting("output.syntaxTheme", READ)?)?;
    let kept = client::keep(&request, &desk);
    assert_eq!(received(&kept.response(&request))?.outcome, remembered);
    assert_eq!(super::written(&tree)?.syntax_theme(), Some(READ));
    Ok(())
}

#[test]
fn a_settings_row_the_shell_or_a_project_decides_is_forced_and_not_written() -> Result<(), Failed> {
    let tree = Tree::new("client-settings-forced")?;
    let mut standing = Standing::new(&tree, &[])?;
    let workspace = tree.workspace()?;
    let sessions = tree.sessions();
    let project = workspace.root().join(".crucible");
    std::fs::create_dir_all(&project)?;
    std::fs::write(
        project.join("config.json"),
        r#"{"output": {"theme": "dark"}}"#,
    )?;
    standing.settings = crucible_config::Settings::read(&tree.home()?, workspace.root())?;
    let desk = client::Desk {
        switching: standing.with(),
        sessions: &sessions,
        workspace: &workspace,
        reads,
        environment: scrolling,
        notes,
    };
    let mut wire = Wire::default();

    let request = wire.sent(setting("output.theme", "light")?)?;
    assert_eq!(
        received(&client::keep(&request, &desk).response(&request))?.outcome,
        Outcome::Setting(SettingOutcome::Forced(Forced::Project))
    );
    let request = wire.sent(setting("env.CRUCIBLE_CODE_MOUSE_SCROLL_SPEED", "9")?)?;
    assert_eq!(
        received(&client::keep(&request, &desk).response(&request))?.outcome,
        Outcome::Setting(SettingOutcome::Forced(Forced::Environment))
    );
    assert!(
        !crucible_config::user(&tree.home()?).exists(),
        "a forced setting wrote the user's file"
    );
    Ok(())
}

#[test]
fn a_settings_value_or_key_the_menu_does_not_offer_is_refused_and_not_written() -> Result<(), Failed>
{
    let tree = Tree::new("client-settings-refused")?;
    let standing = Standing::new(&tree, &[])?;
    let workspace = tree.workspace()?;
    let sessions = tree.sessions();
    let desk = client::Desk {
        switching: standing.with(),
        sessions: &sessions,
        workspace: &workspace,
        reads,
        environment: unset,
        notes,
    };
    let mut wire = Wire::default();
    let invalid = Outcome::Refused(ErrorCode::InvalidArgument.into());

    for (name, value) in [
        // Not a row: it loosens what runs unasked.
        ("permissions.mode", "fullAccess"),
        ("sandbox.enabled", "false"),
        ("provider", "openai"),
        ("output", "dark"),
        ("output.theme", "plaid"),
        ("output.scrollRail", "1"),
        ("env.CRUCIBLE_CODE_MOUSE_SCROLL_SPEED", "31"),
        ("env.CRUCIBLE_CODE_MOUSE_SCROLL_SPEED", "06"),
        ("output.syntaxTheme", "no theme by this name"),
    ] {
        let request = wire.sent(setting(name, value)?)?;
        assert_eq!(
            received(&client::keep(&request, &desk).response(&request))?.outcome,
            invalid,
            "{name} = {value}"
        );
    }
    assert!(
        !crucible_config::user(&tree.home()?).exists(),
        "a refused setting wrote the user's file"
    );
    Ok(())
}

#[test]
fn the_shipped_commands_are_carried_out_from_bytes_and_answered_in_bytes() -> Result<(), Failed> {
    let tree = Tree::new("client-commands")?;
    let mut conversation = super::conversation(&tree, Script::new(vec![saying("one")]), false)?;
    let standing = Standing::new(&tree, &[])?;
    let workspace = tree.workspace()?;
    let sessions = tree.sessions();
    let desk = client::Desk {
        switching: standing.with(),
        sessions: &sessions,
        workspace: &workspace,
        reads,
        environment: unset,
        notes,
    };
    let mut wire = Wire::default();
    let mut answered = |conversation: &mut Conversation, command: Command| {
        let request = wire.sent(command)?;
        let performed = super::runtime()?.block_on(client::perform(conversation, &request, &desk));
        let response = received(&performed.response(&request))?;
        assert_eq!(response.correlation, Some(request.correlation()));
        Ok::<_, Failed>((performed, response.outcome))
    };

    // Nothing said yet: there is nothing to clear.
    let (_, outcome) = answered(&mut conversation, Command::Clear)?;
    assert_eq!(outcome, Outcome::Cleared(ClearOutcome::Nothing));

    let first = conversation.session().id().cloned();
    let request = Wire(500).sent(prompt("hi")?)?;
    turned(&mut conversation, &request, &mut Remote::new(Vec::new()))?;
    let (_, outcome) = answered(&mut conversation, Command::Clear)?;
    assert!(
        matches!(outcome, Outcome::Cleared(ClearOutcome::Started { .. })),
        "{outcome:?}"
    );
    assert_eq!(client::snapshot(&conversation).turns, 0);

    let first = first.ok_or("the first session had no identity")?;
    let (_, outcome) = answered(&mut conversation, Command::Resume(first.clone()))?;
    assert!(
        matches!(outcome, Outcome::Resumed(ResumeOutcome::Picked { .. })),
        "{outcome:?}"
    );
    let resumed = client::snapshot(&conversation);
    assert_eq!(resumed.session, Some(first.clone()));
    assert_eq!(resumed.turns, 1);
    let (_, outcome) = answered(&mut conversation, Command::Resume(first))?;
    assert_eq!(outcome, Outcome::Resumed(ResumeOutcome::Same));

    let (_, outcome) = answered(&mut conversation, Command::SetMode(Mode::AllowEdits))?;
    assert_eq!(outcome, Outcome::Mode(Mode::AllowEdits));
    let (_, outcome) = answered(&mut conversation, Command::CycleMode)?;
    assert_eq!(outcome, Outcome::Mode(Mode::FullAccess));
    assert_eq!(client::snapshot(&conversation).mode, Mode::FullAccess);

    let (_, outcome) = answered(
        &mut conversation,
        Command::Theme(Theme::Drawing(Palette::Dark)),
    )?;
    assert_eq!(
        outcome,
        Outcome::Theme(crucible_client_api::ThemeOutcome::Remembered)
    );
    assert_eq!(
        super::written(&tree)?.theme(),
        Some(crucible_config::ThemeChoice::Dark)
    );

    let (_, outcome) = answered(&mut conversation, Command::Help)?;
    assert_eq!(outcome, Outcome::help());
    let (performed, outcome) = answered(&mut conversation, Command::Exit)?;
    assert!(matches!(performed, Performed::Leaving), "{performed:?}");
    assert_eq!(outcome, Outcome::Leaving);
    Ok(())
}

/// A conversation asking `anthropic`, one turn in, keeping its persistent
/// cache records under the tree's home: what a switch has a cache to retire
/// for.
fn cached(tree: &Tree) -> Result<Conversation, Failed> {
    let mut conversation = super::conversing(
        tree,
        Script::named("anthropic"),
        &super::Guard::Nothing,
        Some("anthropic"),
    )?
    .remembering_caches_in(tree.home()?.path());
    let request = Wire(700).sent(prompt("hi")?)?;
    turned(&mut conversation, &request, &mut Remote::new(Vec::new()))?;

    Ok(conversation)
}

fn haiku() -> Result<Command, Failed> {
    Ok(Command::SelectModel {
        provider: Name::new("anthropic")?,
        model: Name::new("claude-haiku-4-5")?,
        effort: None,
    })
}

#[test]
fn a_cache_that_cannot_be_retired_holds_the_model_where_it_was() -> Result<(), Failed> {
    let tree = Tree::new("client-cache-held")?;
    let mut conversation = cached(&tree)?;
    // Records nobody can read: whether one of them is this session's cannot
    // be told, so the cache cannot be said to have been retired.
    let kept = tree.home()?.path().join("prompt-cache");
    std::fs::create_dir_all(&kept)?;
    std::fs::write(kept.join("resources-v1.json"), "not records")?;
    let standing = Standing::new(&tree, &["anthropic"])?;
    let (workspace, sessions) = (tree.workspace()?, tree.sessions());
    let desk = client::Desk {
        switching: standing.with(),
        sessions: &sessions,
        workspace: &workspace,
        reads,
        environment: unset,
        notes,
    };

    let request = Wire::default().sent(haiku()?)?;
    let response = received(
        &super::runtime()?
            .block_on(client::perform(&mut conversation, &request, &desk))
            .response(&request),
    )?;

    let Outcome::Model(ModelOutcome::CacheHeld(problem)) = &response.outcome else {
        return Err(format!("{:?}", response.outcome).into());
    };
    assert_eq!(problem.code, ErrorCode::Failed);
    assert_eq!(conversation.settled().model(), "script");
    assert_eq!(
        super::written(&tree)?.model("anthropic"),
        None,
        "a switch that did not happen is not what the next start reads"
    );
    Ok(())
}

#[test]
fn a_choice_that_could_not_be_written_down_is_still_taken_and_says_so() -> Result<(), Failed> {
    let tree = Tree::new("client-unwritten")?;
    let mut conversation = cached(&tree)?;
    let standing = Standing::new(&tree, &["anthropic"])?;
    // A settings file that is not configuration is never written over.
    let settings = crucible_config::user(&tree.home()?);
    std::fs::create_dir_all(settings.parent().ok_or("settings with no directory")?)?;
    std::fs::write(&settings, "model = [")?;
    let (workspace, sessions) = (tree.workspace()?, tree.sessions());
    let desk = client::Desk {
        switching: standing.with(),
        sessions: &sessions,
        workspace: &workspace,
        reads,
        environment: unset,
        notes,
    };

    let request = Wire::default().sent(haiku()?)?;
    let response = received(
        &super::runtime()?
            .block_on(client::perform(&mut conversation, &request, &desk))
            .response(&request),
    )?;

    let Outcome::Model(ModelOutcome::Taken {
        unwritten: Some(problem),
        ..
    }) = &response.outcome
    else {
        return Err(format!("{:?}", response.outcome).into());
    };
    assert_eq!(problem.code, ErrorCode::Failed);
    assert_eq!(conversation.settled().model(), "claude-haiku-4-5");
    assert_eq!(
        std::fs::read_to_string(&settings)?,
        "model = [",
        "what the file said is left as it was"
    );
    Ok(())
}

#[test]
fn what_cannot_be_carried_out_is_refused_by_code_and_changes_nothing() -> Result<(), Failed> {
    let tree = Tree::new("client-refused")?;
    let mut conversation = super::conversation(&tree, Script::new(Vec::new()), false)?;
    let standing = Standing::new(&tree, &[])?;
    let workspace = tree.workspace()?;
    let sessions = tree.sessions();
    let desk = client::Desk {
        switching: standing.with(),
        sessions: &sessions,
        workspace: &workspace,
        reads,
        environment: unset,
        notes,
    };
    let before = client::snapshot(&conversation);
    let nobody = crucible_client_api::Name::new("nobody-by-this-name")?;
    let mut wire = Wire::default();

    for (command, code) in [
        (prompt("hi")?, ErrorCode::Busy),
        (Command::Compact, ErrorCode::Busy),
        (Command::Cancel, ErrorCode::Busy),
        (
            Command::Login {
                provider: nobody.clone(),
            },
            ErrorCode::UnknownProvider,
        ),
        (
            Command::Logout { provider: nobody },
            ErrorCode::UnknownProvider,
        ),
    ] {
        let request = wire.sent(command)?;
        let performed =
            super::runtime()?.block_on(client::perform(&mut conversation, &request, &desk));
        assert_eq!(
            received(&performed.response(&request))?.outcome,
            Outcome::Refused(code.into()),
            "{request:?}"
        );
    }

    assert_eq!(client::snapshot(&conversation), before);
    assert!(standing.reached().is_empty());
    Ok(())
}

/// The nine commands the agents door serves and no conversation does.
fn installing() -> Result<Vec<Command>, Failed> {
    let agent = || Name::new("example-agent");
    Ok(vec![
        Command::AgentCatalog,
        Command::InstallAgent {
            agent: agent()?,
            version: Name::new("1.2.3")?,
        },
        Command::AddAgent {
            agent: agent()?,
            version: Name::new("1.2.3")?,
        },
        Command::UpdateAgent { agent: agent()? },
        Command::RollbackAgent { agent: agent()? },
        Command::RemoveAgent { agent: agent()? },
        Command::VerifyAgent { agent: agent()? },
        Command::SignInAgent {
            instance: Name::new("work")?,
            method: Name::new("oauth")?,
        },
        Command::TryOwnAgent {
            agent: agent()?,
            program: Text::cut("/usr/local/bin/example-agent"),
        },
    ])
}

#[test]
fn the_install_commands_are_refused_at_every_door_a_conversation_has_and_nothing_changes()
-> Result<(), Failed> {
    let tree = Tree::new("client-install-refused")?;
    let mut conversation = super::conversation(&tree, Script::new(Vec::new()), false)?;
    let standing = Standing::new(&tree, &[])?;
    let workspace = tree.workspace()?;
    let sessions = tree.sessions();
    let desk = client::Desk {
        switching: standing.with(),
        sessions: &sessions,
        workspace: &workspace,
        reads,
        environment: unset,
        notes,
    };
    let before = client::snapshot(&conversation);
    let mut wire = Wire::default();
    // Not a thing to come back for, and not a command this build lacks: the
    // agents door serves these, and no conversation ever will.
    let refused = Outcome::Refused(ErrorCode::AgentsDoor.into());

    for command in installing()? {
        let request = wire.sent(command)?;

        let performed =
            super::runtime()?.block_on(client::perform(&mut conversation, &request, &desk));
        assert_eq!(
            received(&performed.response(&request))?.outcome,
            refused,
            "perform {request:?}"
        );

        assert_eq!(
            client::keep(&request, &desk).outcome(),
            refused,
            "keep {request:?}"
        );
        assert_eq!(
            client::interrupt(&request, &Cancel::new()),
            refused,
            "interrupt {request:?}"
        );

        let mut remote = Remote::new(vec![Saying::Fitting(Ruling::Allow)]);
        let (response, _) = turned(&mut conversation, &request, &mut remote)?;
        assert_eq!(response.outcome, refused, "turn {request:?}");
        assert!(remote.put.is_empty(), "turn {request:?}");

        let asked = client::asking(&mut conversation, &request, Instant::now());
        assert_eq!(
            asked.err().map(Refusal::code),
            Some(ErrorCode::AgentsDoor),
            "asking {request:?}"
        );

        let mut remote = Remote::new(vec![Saying::Fitting(Ruling::Allow)]);
        let accounted = super::runtime()?.block_on(client::account(
            &mut conversation,
            &request,
            &desk,
            &mut remote,
        ));
        assert_eq!(
            received(&accounted.response(&request))?.outcome,
            refused,
            "account {request:?}"
        );
        assert!(remote.put.is_empty(), "account {request:?}");
    }

    assert_eq!(client::snapshot(&conversation), before);
    assert!(standing.reached().is_empty());
    Ok(())
}

#[test]
fn only_a_cancel_interrupts_and_it_does_so_through_the_turn_s_own_control() -> Result<(), Failed> {
    let mut wire = Wire::default();
    let cancel = Cancel::new();

    let outcome = client::interrupt(&wire.sent(Command::Help)?, &cancel);
    assert_eq!(outcome, Outcome::Refused(ErrorCode::Busy.into()));
    assert!(!cancel.requested());

    let outcome = client::interrupt(&wire.sent(Command::Cancel)?, &cancel);
    assert_eq!(outcome, Outcome::Cancelling);
    assert!(cancel.requested());
    Ok(())
}

#[test]
fn the_release_notes_are_what_the_host_answers_and_wait_for_the_turn() -> Result<(), Failed> {
    let tree = Tree::new("client-release-notes")?;
    let mut conversation = super::conversation(&tree, Script::new(Vec::new()), false)?;
    let standing = Standing::new(&tree, &[])?;
    let workspace = tree.workspace()?;
    let sessions = tree.sessions();
    let desk = client::Desk {
        switching: standing.with(),
        sessions: &sessions,
        workspace: &workspace,
        reads,
        environment: unset,
        notes,
    };
    let mut wire = Wire::default();
    let before = client::snapshot(&conversation);

    for version in [None, Some("v0.41.1")] {
        let command = Command::ReleaseNotes {
            version: version.map(Name::new).transpose()?,
        };
        let request = wire.sent(command.clone())?;
        let performed =
            super::runtime()?.block_on(client::perform(&mut conversation, &request, &desk));
        // The version reaches the host as the client wrote it, `v` and all.
        assert_eq!(
            received(&performed.response(&request))?.outcome,
            Outcome::Notes(notes(version)?)
        );

        // While a turn has the conversation, it is asked again afterwards.
        let request = wire.sent(command)?;
        let busy = Outcome::Refused(ErrorCode::Busy.into());
        assert_eq!(client::keep(&request, &desk).outcome(), busy);
        assert_eq!(client::interrupt(&request, &Cancel::new()), busy);
    }

    assert_eq!(client::snapshot(&conversation), before);
    assert!(standing.reached().is_empty());
    Ok(())
}

#[test]
fn every_palette_a_client_can_name_is_one_the_settings_file_reads_back() -> Result<(), Failed> {
    let tree = Tree::new("client-palettes")?;
    let mut conversation = super::conversation(&tree, Script::new(Vec::new()), false)?;
    let standing = Standing::new(&tree, &[])?;
    let workspace = tree.workspace()?;
    let sessions = tree.sessions();
    let desk = client::Desk {
        switching: standing.with(),
        sessions: &sessions,
        workspace: &workspace,
        reads,
        environment: unset,
        notes,
    };
    let mut wire = Wire::default();
    let mut read = Vec::new();

    for palette in Palette::EVERY {
        let request = wire.sent(Command::Theme(Theme::Drawing(palette)))?;
        super::runtime()?.block_on(client::perform(&mut conversation, &request, &desk));
        let choice = super::written(&tree)?
            .theme()
            .ok_or_else(|| format!("{} is not a theme the settings read", palette.as_str()))?;
        if !read.contains(&choice) {
            read.push(choice);
        }
    }

    assert_eq!(read.len(), Palette::EVERY.len(), "{read:?}");
    Ok(())
}

/// A send on a route whose vendor uses what is sent, with no yes to it, is put
/// to the client as a pending action before anything is sent. A yes on the
/// wire is written into the user's own file and the turn goes; going back, or
/// nobody answering, ends it with the route, what the vendor says and the page,
/// and sends nothing.
#[test]
fn a_send_on_a_warned_route_is_put_to_the_client_and_only_a_yes_sends_it() -> Result<(), Failed> {
    use crucible_app::content_use::{Consent, LAUNCHING, Routes, Serving};

    for (said, sends) in [
        (Saying::Heeding(true), 1),
        (Saying::Heeding(false), 0),
        (Saying::Gone, 0),
    ] {
        let tree = Tree::new("client-warned")?;
        let script = Script::new(vec![saying("answered")]);
        let asked = Arc::clone(&script.asked);
        let (conversation, _) = asking_on(&tree, script, Some("google"))?;
        let file = tree.0.join("config.json");
        let consent = Consent::new(Routes::production());
        consent.keeps_in(file.clone());
        let mut conversation = conversation.consenting(consent.clone());
        consent.served(
            "google",
            Some(Serving {
                route: Some("key:google".to_owned()),
                at: None,
            }),
        );
        let mut remote = Remote::new(vec![said]);
        let request = Wire::default().sent(prompt("hello")?)?;

        let (response, _) = turned(&mut conversation, &request, &mut remote)?;

        assert_eq!(asked.load(Ordering::Relaxed), sends, "{said:?}");
        assert!(
            matches!(
                remote.put.as_slice(),
                [Pending::Warning { route, sentence, source, .. }]
                    if route.as_str() == "key:google"
                        && sentence.as_str().starts_with("On unpaid quota")
                        && !sentence.as_str().contains(LAUNCHING)
                        && source.as_str() == "Gemini API terms, 30 Sep 2026"
            ),
            "{:?}",
            remote.put
        );
        let written = std::fs::read_to_string(&file).unwrap_or_default();
        match (sends, &response.outcome) {
            (1, Outcome::Turn(TurnOutcome::Ran { .. })) => {
                assert!(written.contains("key:google"), "{written}");
            }
            (0, Outcome::Turn(TurnOutcome::Warned { route, .. })) => {
                assert_eq!(route.as_str(), "key:google");
                assert!(!written.contains("key:google"), "{written}");
            }
            other => return Err(format!("{said:?}: {other:?}").into()),
        }
    }
    Ok(())
}

/// A send on Mistral's Preview model, on a key that is itself not asked about,
/// is put to the client before anything is sent: Mistral's terms let it train
/// on what a Preview model is sent, whatever the account's opt-out. Only a yes
/// sends it, and that yes is the model's alone.
#[test]
fn a_send_on_mistral_large_4_goes_nowhere_before_its_yes() -> Result<(), Failed> {
    use crucible_app::content_use::{Consent, Routes, Serving, model_route};

    let route = model_route("mistral", "mistral-large-4");
    for (said, sends) in [(Saying::Heeding(true), 1), (Saying::Heeding(false), 0)] {
        let tree = Tree::new("client-warned-mistral")?;
        let script = Script::new(vec![saying("answered")]);
        let asked = Arc::clone(&script.asked);
        let conversation = offering_as(
            &tree,
            script,
            Some("mistral"),
            scripted("mistral-large-4", None),
            Tools::new(),
        )?;
        let file = tree.0.join("config.json");
        let consent = Consent::new(Routes::production());
        consent.keeps_in(file.clone());
        let mut conversation = conversation.consenting(consent.clone());
        consent.served(
            "mistral",
            Some(Serving {
                route: Some("key:mistral@mistral.ai".to_owned()),
                at: None,
            }),
        );
        let mut remote = Remote::new(vec![said]);
        let request = Wire::default().sent(prompt("hello")?)?;

        let (response, _) = turned(&mut conversation, &request, &mut remote)?;

        assert_eq!(asked.load(Ordering::Relaxed), sends, "{said:?}");
        assert!(
            matches!(
                remote.put.as_slice(),
                [Pending::Warning { route: put, source, .. }]
                    if put.as_str() == route
                        && source.as_str() == "Mistral AI commercial terms of service, 5 Nov 2026"
            ),
            "{:?}",
            remote.put
        );
        let written = std::fs::read_to_string(&file).unwrap_or_default();
        match (sends, &response.outcome) {
            (1, Outcome::Turn(TurnOutcome::Ran { .. })) => {
                assert!(written.contains(&route), "{written}");
                assert!(!written.contains("key:mistral@mistral.ai"), "{written}");
            }
            (0, Outcome::Turn(TurnOutcome::Warned { route: warned, .. })) => {
                assert_eq!(warned.as_str(), route);
                assert!(!written.contains(&route), "{written}");
            }
            other => return Err(format!("{said:?}: {other:?}").into()),
        }
    }
    Ok(())
}

/// Two routes with no yes hold the origin a send goes to: each is put to the
/// client in turn, and the send goes once, after both yeses.
#[test]
fn a_send_two_routes_hold_puts_each_before_it_goes() -> Result<(), Failed> {
    use crucible_app::content_use::{Consent, Routes, Serving};

    let tree = Tree::new("client-warned-two")?;
    let script = Script::new(vec![saying("answered")]);
    let asked = Arc::clone(&script.asked);
    let (conversation, _) = asking_on(&tree, script, Some("google"))?;
    let consent = Consent::new(Routes::production());
    consent.keeps_in(tree.0.join("config.json"));
    let mut conversation = conversation.consenting(consent.clone());
    consent.served(
        "google",
        Some(Serving {
            route: Some("key:google".to_owned()),
            at: None,
        }),
    );
    // Another provider sent to the same origin on a route of its own.
    consent.served(
        "another",
        Some(Serving {
            route: Some("key:moonshot".to_owned()),
            at: crucible_http::Origin::of("https://generativelanguage.googleapis.com/v1beta"),
        }),
    );
    let mut remote = Remote::new(vec![Saying::Heeding(true), Saying::Heeding(true)]);
    let request = Wire::default().sent(prompt("hello")?)?;

    let (response, _) = turned(&mut conversation, &request, &mut remote)?;

    assert_eq!(asked.load(Ordering::Relaxed), 1);
    let routes: Vec<&str> = remote
        .put
        .iter()
        .filter_map(|put| match put {
            Pending::Warning { route, .. } => Some(route.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(routes.len(), 2, "{:?}", remote.put);
    assert!(routes.contains(&"key:google") && routes.contains(&"key:moonshot"));
    assert!(
        matches!(&response.outcome, Outcome::Turn(TurnOutcome::Ran { .. })),
        "{:?}",
        response.outcome
    );
    Ok(())
}

/// A compaction asks the model too, so on a warned route it is put to the
/// client the same way, and going back sends nothing.
#[test]
fn a_compaction_on_a_warned_route_is_put_to_the_client_first() -> Result<(), Failed> {
    use crucible_app::content_use::{Consent, Routes, Serving};

    let tree = Tree::new("client-warned-compact")?;
    let script = Script::new(vec![saying("summary")]);
    let asked = Arc::clone(&script.asked);
    let (conversation, _) = asking_on(&tree, script, Some("google"))?;
    let consent = Consent::new(Routes::production());
    consent.keeps_in(tree.0.join("config.json"));
    let mut conversation = conversation.consenting(consent.clone());
    consent.served(
        "google",
        Some(Serving {
            route: Some("key:google".to_owned()),
            at: None,
        }),
    );
    let mut remote = Remote::new(vec![Saying::Heeding(false)]);
    let request = Wire::default().sent(Command::Compact)?;

    let (response, _) = turned(&mut conversation, &request, &mut remote)?;

    assert_eq!(asked.load(Ordering::Relaxed), 0);
    assert!(
        matches!(
            remote.put.as_slice(),
            [Pending::Warning { route, .. }] if route.as_str() == "key:google"
        ),
        "{:?}",
        remote.put
    );
    assert!(
        matches!(
            &response.outcome,
            Outcome::Turn(TurnOutcome::Warned { route, .. }) if route.as_str() == "key:google"
        ),
        "{:?}",
        response.outcome
    );
    Ok(())
}

/// A yes on the wire that cannot be written down is not a going back: the turn
/// fails naming why, and nothing is sent.
#[test]
fn a_yes_that_cannot_be_written_down_fails_the_turn_and_says_why() -> Result<(), Failed> {
    use crucible_app::content_use::{Consent, Routes, Serving};

    let tree = Tree::new("client-warned-unwritten")?;
    let script = Script::new(vec![saying("answered")]);
    let asked = Arc::clone(&script.asked);
    let (conversation, _) = asking_on(&tree, script, Some("google"))?;
    // A file that is not configuration cannot have a yes written into it.
    let file = tree.0.join("config.json");
    std::fs::write(&file, "{ not configuration")?;
    let consent = Consent::new(Routes::production());
    consent.keeps_in(file.clone());
    consent.served(
        "google",
        Some(Serving {
            route: Some("key:google".to_owned()),
            at: None,
        }),
    );
    let mut conversation = conversation.consenting(consent);
    let mut remote = Remote::new(vec![Saying::Heeding(true)]);
    let request = Wire::default().sent(prompt("hello")?)?;

    let (response, _) = turned(&mut conversation, &request, &mut remote)?;

    assert_eq!(asked.load(Ordering::Relaxed), 0);
    match &response.outcome {
        Outcome::Turn(TurnOutcome::Failed(problem)) => {
            assert!(
                problem.message.as_str().contains("config.json"),
                "{problem:?}"
            );
        }
        other => return Err(format!("{other:?}").into()),
    }
    Ok(())
}

/// A conversation recording into a session started in `tree`, asking
/// `provider` for `model` under the registry name `serving`.
fn unserved(
    tree: &Tree,
    provider: impl crucible_models::Provider + 'static,
    model: &str,
    serving: Option<&'static str>,
) -> Result<Conversation, Failed> {
    let session = Arc::new(Session::start(&tree.sessions(), &tree.workspace()?, None)?);
    let agent = AgentBuilder::new(
        AgentId::new("test"),
        Model {
            name: model.into(),
            max_tokens: 64,
            window: None,
            accepts: None,
            effort: None,
        },
    );
    let work = tree.0.join("work");

    Ok(Conversation::recording(session, serving, |session| {
        Runner::new(
            Box::new(provider),
            Tools::new(),
            agent.build(),
            crucible_context::ContextInputs::new(work),
            session,
        )
    }))
}

/// How many prompts and answers the log of `conversation`'s session holds,
/// read back off the disk once the session has let it go.
fn recorded(tree: &Tree, conversation: Conversation) -> Result<usize, Failed> {
    let id = conversation
        .session()
        .id()
        .cloned()
        .ok_or("a started session has an id")?;
    drop(conversation);
    let (_, transcript) = Session::reopen(&tree.sessions(), &tree.workspace()?, &id)?;

    Ok(transcript
        .messages()
        .iter()
        .filter(|message| {
            matches!(
                message,
                crucible_types::Message::User { .. } | crucible_types::Message::Agent { .. }
            )
        })
        .count())
}

/// A provider chosen and no model of it: the prompt is answered with what is
/// missing, and nothing is sent or written down.
#[test]
fn a_prompt_with_no_model_chosen_is_answered_unasked_and_nothing_is_recorded() -> Result<(), Failed>
{
    let tree = Tree::new("client-unasked-model")?;
    let script = Script::new(vec![saying("never asked")]);
    let asked = Arc::clone(&script.asked);
    let mut conversation = unserved(&tree, script, "", Some("anthropic"))?;
    let request = Wire::default().sent(prompt("hello")?)?;

    let (response, _) = turned(&mut conversation, &request, &mut Remote::new(Vec::new()))?;

    assert_eq!(response.outcome, Outcome::Unasked(Missing::Model));
    assert_eq!(asked.load(Ordering::Relaxed), 0, "nothing was sent");
    assert_eq!(recorded(&tree, conversation)?, 0, "nothing was recorded");
    Ok(())
}

/// A model named with nothing set up to serve it is the stand-in's to refuse,
/// and a client is told so before anything is written down.
#[test]
fn a_prompt_for_a_model_nothing_serves_is_answered_unasked_and_nothing_is_recorded()
-> Result<(), Failed> {
    let tree = Tree::new("client-unasked-stand-in")?;
    let mut conversation = unserved(
        &tree,
        crucible_provider::Unavailable::new(crucible_app::providers::NOTHING_TO_ASK),
        "foo",
        None,
    )?;
    let request = Wire::default().sent(prompt("hello")?)?;

    let (response, _) = turned(&mut conversation, &request, &mut Remote::new(Vec::new()))?;

    assert_eq!(response.outcome, Outcome::Unasked(Missing::Credential));
    assert_eq!(recorded(&tree, conversation)?, 0, "nothing was recorded");
    Ok(())
}

/// Signed out with other providers reachable is a provider to choose, and
/// signed out with none is a credential to set up: the two sentences a
/// terminal says apart are two answers here too.
#[test]
fn a_prompt_after_signing_out_says_whether_a_provider_or_a_credential_is_missing()
-> Result<(), Failed> {
    for (reachable, missing) in [
        (&["google"][..], Missing::Provider),
        (&[][..], Missing::Credential),
    ] {
        let tree = Tree::new("client-unasked-signed-out")?;
        let desk = Standing::new(&tree, reachable)?;
        desk.logins.keep("anthropic", "a-key-no-vendor-issued")?;
        let mut conversation = unserved(&tree, Script::named("anthropic"), "m", Some("anthropic"))?;
        super::runtime()?.block_on(conversation.log_out(desk.one("anthropic")?, &desk.with()));
        let request = Wire::default().sent(prompt("hello")?)?;

        let (response, _) = turned(&mut conversation, &request, &mut Remote::new(Vec::new()))?;

        assert_eq!(response.outcome, Outcome::Unasked(missing), "{reachable:?}");
        assert_eq!(recorded(&tree, conversation)?, 0, "nothing was recorded");
    }
    Ok(())
}

/// What is missing follows the store after the session signed out: the last
/// key forgotten while nobody was being asked leaves a credential to set up,
/// as a terminal reading the store again says.
#[test]
fn a_prompt_after_the_last_key_is_forgotten_says_a_credential_is_missing() -> Result<(), Failed> {
    let tree = Tree::new("client-unasked-last-key")?;
    let desk = Standing::stored(&tree)?;
    desk.logins.keep("anthropic", "a-key-no-vendor-issued")?;
    desk.logins.keep("google", "a-key-no-vendor-issued")?;
    let mut conversation = unserved(&tree, Script::named("anthropic"), "m", Some("anthropic"))?;
    let runtime = super::runtime()?;

    let first = runtime.block_on(conversation.log_out(desk.one("anthropic")?, &desk.with()));
    assert!(matches!(first, LoggedOut::SignedOut { .. }), "{first:?}");
    assert_eq!(
        conversation.missing(),
        Some(crucible_app::providers::Missing::Provider)
    );
    let second = runtime.block_on(conversation.log_out(desk.one("google")?, &desk.with()));
    assert!(matches!(second, LoggedOut::Kept { .. }), "{second:?}");
    let request = Wire::default().sent(prompt("hello")?)?;

    let (response, _) = turned(&mut conversation, &request, &mut Remote::new(Vec::new()))?;

    assert_eq!(response.outcome, Outcome::Unasked(Missing::Credential));
    assert_eq!(recorded(&tree, conversation)?, 0, "nothing was recorded");
    Ok(())
}

/// A key that cannot be used is still a change to the store, and what is
/// missing is read off the store as it is now: here another crucible took the
/// last usable key away before it was written.
#[test]
fn a_login_nothing_can_use_reads_again_what_is_missing() -> Result<(), Failed> {
    let tree = Tree::new("client-unasked-unusable")?;
    let desk = Standing::reaching(&tree, |one, stored| {
        one.name != "openai" && stored.has_key(one.name)
    })?;
    desk.logins.keep("anthropic", "a-key-no-vendor-issued")?;
    desk.logins.keep("google", "a-key-no-vendor-issued")?;
    let mut conversation = unserved(&tree, Script::named("anthropic"), "m", Some("anthropic"))?;
    let runtime = super::runtime()?;
    runtime.block_on(conversation.log_out(desk.one("anthropic")?, &desk.with()));
    assert_eq!(
        conversation.missing(),
        Some(crucible_app::providers::Missing::Provider)
    );

    desk.logins.forget("google")?;
    desk.logins.keep("openai", "a-key-no-vendor-issued")?;
    let logged = runtime.block_on(conversation.logged_in(desk.one("openai")?, &desk.with()));

    assert!(matches!(logged, LoggedIn::Unusable(_)), "{logged:?}");
    assert_eq!(
        conversation.missing(),
        Some(crucible_app::providers::Missing::Credential)
    );
    Ok(())
}

/// Room is made by asking the model for a recap, so with no model to ask it
/// is answered the way a prompt is.
#[test]
fn a_request_for_room_with_no_model_to_ask_is_answered_unasked() -> Result<(), Failed> {
    let tree = Tree::new("client-unasked-compact")?;
    let script = Script::new(vec![saying("never asked")]);
    let asked = Arc::clone(&script.asked);
    let mut conversation = unserved(&tree, script, "", Some("anthropic"))?;
    let request = Wire::default().sent(Command::Compact)?;

    let (response, _) = turned(&mut conversation, &request, &mut Remote::new(Vec::new()))?;

    assert_eq!(response.outcome, Outcome::Unasked(Missing::Model));
    assert_eq!(asked.load(Ordering::Relaxed), 0, "nothing was sent");
    assert_eq!(recorded(&tree, conversation)?, 0, "nothing was recorded");
    Ok(())
}

/// The guard is about a session nothing can answer, and no other: one with a
/// provider and a model takes the turn and writes it down.
#[test]
fn a_prompt_a_model_can_answer_still_takes_the_turn_and_is_recorded() -> Result<(), Failed> {
    let tree = Tree::new("client-answered-recorded")?;
    let script = Script::new(vec![saying("hello")]);
    let asked = Arc::clone(&script.asked);
    let mut conversation = unserved(&tree, script, "script", Some("anthropic"))?;
    let request = Wire::default().sent(prompt("hi")?)?;

    let (response, _) = turned(&mut conversation, &request, &mut Remote::new(Vec::new()))?;

    assert_eq!(
        response.outcome,
        Outcome::Turn(TurnOutcome::Ran {
            stop: Stop::Yielded
        })
    );
    assert_eq!(asked.load(Ordering::Relaxed), 1);
    assert_eq!(
        recorded(&tree, conversation)?,
        2,
        "the prompt and its answer"
    );
    Ok(())
}

/// What `/context` is answered with, asked for over the wire.
fn context(conversation: &mut Conversation, tree: &Tree) -> Result<Outcome, Failed> {
    let standing = Standing::new(tree, &[])?;
    let workspace = tree.workspace()?;
    let sessions = tree.sessions();
    let desk = client::Desk {
        switching: standing.with(),
        sessions: &sessions,
        workspace: &workspace,
        reads,
        environment: unset,
        notes,
    };
    let request = Wire::default().sent(Command::Context)?;
    let performed = super::runtime()?.block_on(client::perform(conversation, &request, &desk));
    assert!(standing.reached().is_empty());

    Ok(received(&performed.response(&request))?.outcome)
}

#[test]
fn context_is_the_load_the_runner_counts_and_leaves_what_the_prompt_line_reads()
-> Result<(), Failed> {
    let tree = Tree::new("client-context")?;
    let script = Script::new(vec![saying("hello")]);
    let (mut conversation, _) = asking_under(&tree, script, None, Some(200_000))?;
    let request = Wire(500).sent(prompt("hi")?)?;
    turned(&mut conversation, &request, &mut Remote::new(Vec::new()))?;
    let before = client::snapshot(&conversation);

    let Outcome::Context(context) = context(&mut conversation, &tree)? else {
        return Err("/context was not answered with a context".into());
    };

    let settled = conversation.settled();
    assert_eq!(context.model, before.model);
    assert!(context.model.is_some(), "{context:?}");
    assert_eq!(context.window, Some(200_000));
    let held =
        context.system + context.instructions + context.tools + context.mcp + context.messages;
    assert_eq!(held, settled.carrying(), "{context:?}");
    assert!(context.tools > 0 && context.messages > 0, "{context:?}");
    assert_eq!(
        held + context.reserve + context.free,
        200_000,
        "{context:?}"
    );
    assert_eq!(context.left, before.left, "{context:?}");
    assert!(context.left.is_some(), "{context:?}");
    assert_eq!(context.external, None, "{context:?}");
    assert_eq!(client::snapshot(&conversation), before);
    Ok(())
}

#[test]
fn context_of_a_model_with_no_reported_window_leaves_the_window_and_free_room_out()
-> Result<(), Failed> {
    let tree = Tree::new("client-context-unknown")?;
    let (mut conversation, _) = asking(&tree, Script::new(Vec::new()))?;

    let Outcome::Context(context) = context(&mut conversation, &tree)? else {
        return Err("/context was not answered with a context".into());
    };

    assert_eq!(context.window, None, "{context:?}");
    assert_eq!(context.left, None, "{context:?}");
    assert_eq!(context.free, 0, "{context:?}");
    let held =
        context.system + context.instructions + context.tools + context.mcp + context.messages;
    assert_eq!(held, conversation.settled().carrying(), "{context:?}");
    Ok(())
}

/// A client with no terminal reads `/context` mid-turn as the terminal draws
/// it: from the figures each reading of the running turn carried, streamed to
/// it as progress. Asked for at a door the turn leaves open, it is refused as
/// busy.
#[test]
fn context_mid_turn_is_streamed_by_the_turn_and_refused_as_busy_at_every_door_it_leaves_open()
-> Result<(), Failed> {
    let tree = Tree::new("client-context-busy")?;
    let standing = Standing::new(&tree, &[])?;
    let workspace = tree.workspace()?;
    let sessions = tree.sessions();
    let desk = client::Desk {
        switching: standing.with(),
        sessions: &sessions,
        workspace: &workspace,
        reads,
        environment: unset,
        notes,
    };
    let request = Wire::default().sent(Command::Context)?;
    let busy = Outcome::Refused(ErrorCode::Busy.into());

    assert_eq!(client::keep(&request, &desk).outcome(), busy);
    assert_eq!(client::interrupt(&request, &Cancel::new()), busy);
    // A tool's results are a reading the turn carries before its next request.
    let script = Script::new(vec![calling(), saying("after")]);
    let (mut conversation, _) = asking_under(&tree, script, None, Some(200_000))?;
    let (response, _) = turned(&mut conversation, &request, &mut Remote::new(Vec::new()))?;
    assert_eq!(response.outcome, busy);

    let asked = Wire::default().sent(prompt("change it")?)?;
    let mut remote = Remote::new(vec![Saying::Fitting(Ruling::Allow)]);
    let (_, streamed) = turned(&mut conversation, &asked, &mut remote)?;
    let carried: Vec<_> = streamed
        .iter()
        .filter_map(|progress| match progress {
            Progress::Context(context) => Some(context),
            _ => None,
        })
        .collect();
    assert!(!carried.is_empty(), "{streamed:?}");
    for context in carried {
        assert_eq!(context.model, None, "{context:?}");
        assert_eq!(context.window, Some(200_000), "{context:?}");
        assert!(context.left.is_some(), "{context:?}");
        assert!(context.tools > 0 && context.messages > 0, "{context:?}");
        let held =
            context.system + context.instructions + context.tools + context.mcp + context.messages;
        assert_eq!(
            held + context.reserve + context.free,
            200_000,
            "{context:?}"
        );
    }
    Ok(())
}

/// What `/usage` is answered with, asked for over the wire, and that asking
/// reached no provider the host lent.
fn usage(conversation: &mut Conversation, tree: &Tree) -> Result<Outcome, Failed> {
    performed(conversation, tree, Command::Usage)
}

/// The plan limits the responses in these tests report: 42% of the week used.
fn weekly_at_42() -> Result<Limits, Failed> {
    Ok(Limits {
        groups: vec![LimitGroup {
            model: None,
            limits: vec![Limit {
                window: LimitWindow::Weekly,
                reading: Reading::Percent(Percent::new(42).ok_or("a percent")?),
                resets_at: Some(1_700_600_000),
            }],
        }],
        more: false,
    })
}

/// What `command` is answered with by [`client::perform`], asked for over the
/// wire, and that asking reached no provider the host lent.
fn performed(
    conversation: &mut Conversation,
    tree: &Tree,
    command: Command,
) -> Result<Outcome, Failed> {
    let standing = Standing::new(tree, &[])?;
    let workspace = tree.workspace()?;
    let sessions = tree.sessions();
    let desk = client::Desk {
        switching: standing.with(),
        sessions: &sessions,
        workspace: &workspace,
        reads,
        environment: unset,
        notes,
    };
    let request = Wire::default().sent(command)?;
    let performed = super::runtime()?.block_on(client::perform(conversation, &request, &desk));
    assert!(standing.reached().is_empty());

    Ok(received(&performed.response(&request))?.outcome)
}

/// One response reporting 100 input tokens, 20 of them read from a cache,
/// and 10 output.
fn reporting() -> Result<Vec<Delta>, Failed> {
    let usage = ProviderUsage::new(
        InputTokenUsage::inclusive_read(Some(100), Some(20))?,
        Some(10),
        None,
        None,
        &[],
    )?;
    Ok(vec![
        Delta::Text("hello".into()),
        Delta::Usage(usage),
        Delta::Stopped(StopReason::Yielded),
    ])
}

#[test]
fn usage_is_read_off_the_runner_and_asks_no_vendor_anything() -> Result<(), Failed> {
    let tree = Tree::new("client-usage")?;
    let resets = UNIX_EPOCH + Duration::from_secs(1_700_600_000);
    let windows = PlanWindows::new(UNIX_EPOCH + Duration::from_secs(1_700_000_000))
        .with(Window::Weekly, WindowReading::new(42, Some(resets)));
    let script = Script::new(vec![reporting()?, reporting()?]).limiting(windows);
    let asked = Arc::clone(&script.asked);
    let (mut conversation, _) = asking_under(&tree, script, None, Some(200_000))?;
    for words in ["one", "two"] {
        let request = Wire(500).sent(prompt(words)?)?;
        turned(&mut conversation, &request, &mut Remote::new(Vec::new()))?;
    }
    assert_eq!(asked.load(Ordering::Relaxed), 2);
    let before = client::snapshot(&conversation);

    let Outcome::Usage(usage) = usage(&mut conversation, &tree)? else {
        return Err("/usage was not answered with what the session used".into());
    };

    assert_eq!(asked.load(Ordering::Relaxed), 2, "no request was sent");
    assert_eq!(
        (usage.used.input, usage.used.output),
        (200, 20),
        "{usage:?}"
    );
    assert_eq!(
        (usage.used.cache_read, usage.used.cache_write),
        (40, 0),
        "{usage:?}"
    );
    // The script's model has no price: the cost is not known, not zero.
    assert_eq!(usage.used.cost, Cost::NotPriced, "{usage:?}");
    assert!(usage.used.api_ms <= usage.used.wall_ms, "{usage:?}");
    assert_eq!(usage.context.model, before.model);
    assert_eq!(usage.context.left, before.left);
    assert_eq!(usage.limits, weekly_at_42()?);
    assert_eq!(client::snapshot(&conversation), before);
    Ok(())
}

#[test]
fn usage_before_anything_is_asked_is_unspent_with_no_limits_reported() -> Result<(), Failed> {
    let tree = Tree::new("client-usage-unspent")?;
    let script = Script::new(Vec::new());
    let asked = Arc::clone(&script.asked);
    let (mut conversation, _) = asking(&tree, script)?;

    let Outcome::Usage(usage) = usage(&mut conversation, &tree)? else {
        return Err("/usage was not answered with what the session used".into());
    };

    assert_eq!(asked.load(Ordering::Relaxed), 0, "no request was sent");
    assert_eq!(usage.used.cost, Cost::Unspent, "{usage:?}");
    assert_eq!(
        (usage.used.input, usage.used.output, usage.used.api_ms),
        (0, 0, 0)
    );
    assert!(usage.limits.is_empty(), "{usage:?}");
    Ok(())
}

/// A client with no terminal reads `/usage` mid-turn as the terminal draws it:
/// from the totals and plan windows the running turn last reported, streamed
/// to it as progress, as `/context` is. Asked for at a door the turn leaves
/// open, it is refused as busy; the turn is what holds the figures.
#[test]
fn usage_mid_turn_is_streamed_with_the_figures_the_turn_last_reported() -> Result<(), Failed> {
    let tree = Tree::new("client-usage-busy")?;
    let standing = Standing::new(&tree, &[])?;
    let workspace = tree.workspace()?;
    let sessions = tree.sessions();
    let desk = client::Desk {
        switching: standing.with(),
        sessions: &sessions,
        workspace: &workspace,
        reads,
        environment: unset,
        notes,
    };
    let request = Wire::default().sent(Command::Usage)?;
    let busy = Outcome::Refused(ErrorCode::Busy.into());

    assert_eq!(client::keep(&request, &desk).outcome(), busy);
    assert_eq!(client::interrupt(&request, &Cancel::new()), busy);
    let resets = UNIX_EPOCH + Duration::from_secs(1_700_600_000);
    let windows = PlanWindows::new(UNIX_EPOCH + Duration::from_secs(1_700_000_000))
        .with(Window::Weekly, WindowReading::new(42, Some(resets)));
    let script = Script::new(vec![reporting()?]).limiting(windows);
    let (mut conversation, _) = asking_under(&tree, script, None, Some(200_000))?;
    let (response, _) = turned(&mut conversation, &request, &mut Remote::new(Vec::new()))?;
    assert_eq!(response.outcome, busy);

    let asked = Wire::default().sent(prompt("one")?)?;
    let (_, streamed) = turned(&mut conversation, &asked, &mut Remote::new(Vec::new()))?;
    let used = streamed
        .iter()
        .filter_map(|progress| match progress {
            Progress::Used(used) => Some(used),
            _ => None,
        })
        .next_back()
        .ok_or_else(|| format!("no figures were streamed: {streamed:?}"))?;
    assert_eq!((used.input, used.output), (100, 10), "{used:?}");
    assert_eq!((used.cache_read, used.cache_write), (20, 0), "{used:?}");
    assert_eq!(used.cost, Cost::NotPriced, "{used:?}");
    assert!(used.api_ms <= used.wall_ms, "{used:?}");
    let limits = streamed
        .iter()
        .filter_map(|progress| match progress {
            Progress::Limits(limits) => Some(limits),
            _ => None,
        })
        .next_back()
        .ok_or_else(|| format!("no plan windows were streamed: {streamed:?}"))?;
    assert_eq!(limits, &weekly_at_42()?);

    // What was streamed is what the turn left: asked once it ended, the
    // answer agrees.
    let Outcome::Usage(usage) = usage(&mut conversation, &tree)? else {
        return Err("/usage was not answered with what the session used".into());
    };
    assert_eq!(
        (usage.used.input, usage.used.output, usage.used.cache_read),
        (used.input, used.output, used.cache_read)
    );
    assert_eq!(&usage.limits, limits);
    Ok(())
}

/// What the plan the conversation asks through answers when asked as of `now`
/// at the doors a client that keeps going while it waits uses, `None` where
/// nothing was sent.
fn asked_limits(conversation: &mut Conversation, now: Instant) -> Result<Option<Limits>, Failed> {
    let request = Wire::default().sent(Command::AskLimits)?;
    let Some(question) = client::asking(conversation, &request, now)? else {
        return Ok(None);
    };
    let answered = super::runtime()?.block_on(question.answered());
    match client::asked(conversation, answered).outcome() {
        Outcome::Usage(usage) => Ok(Some(usage.limits)),
        other => Err(format!("an answer was not read as usage: {other:?}").into()),
    }
}

/// A plan's answer: 10% of five hours, and a model's group of its own.
fn plan_answer() -> Asked {
    let at = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    let slug = "gpt-5.3-codex-spark";
    let spark = GroupName::new(slug).map_or(Scope::Plan, |name| {
        Scope::Model(ModelGroup::new(name, ModelKey::exact(slug)))
    });
    Asked::Answered(
        PlanWindows::new(at)
            .with(Window::FiveHour, WindowReading::new(10, None))
            .within(spark, Window::Weekly, WindowReading::new(3, None)),
    )
}

fn plan_answered_as_crossed() -> Result<Limits, Failed> {
    Ok(Limits {
        groups: vec![
            LimitGroup {
                model: None,
                limits: vec![Limit {
                    window: LimitWindow::FiveHour,
                    reading: Reading::Percent(Percent::new(10).ok_or("a percent")?),
                    resets_at: None,
                }],
            },
            LimitGroup {
                model: Some(Name::new("gpt-5.3-codex-spark")?),
                limits: vec![Limit {
                    window: LimitWindow::Weekly,
                    reading: Reading::Percent(Percent::new(3).ok_or("a percent")?),
                    resets_at: None,
                }],
            },
        ],
        more: false,
    })
}

/// Asked whole over the wire, as a client with nothing else to do sends it,
/// the plan's answer replaces what the responses reported, and the next
/// `/usage` reads it with nothing more sent.
#[test]
fn limit_an_answer_replaces_what_the_responses_reported() -> Result<(), Failed> {
    let tree = Tree::new("client-limit-answer")?;
    let resets = UNIX_EPOCH + Duration::from_secs(1_700_600_000);
    let windows = PlanWindows::new(UNIX_EPOCH + Duration::from_secs(1_700_000_000))
        .with(Window::Weekly, WindowReading::new(42, Some(resets)));
    let script = Script::new(vec![reporting()?])
        .limiting(windows)
        .answering(plan_answer);
    let sent = Arc::clone(&script.limits_asked);
    let (mut conversation, _) = asking_on(&tree, script, Some("openai"))?;
    let request = Wire(500).sent(prompt("one")?)?;
    turned(&mut conversation, &request, &mut Remote::new(Vec::new()))?;
    let Outcome::Usage(before) = usage(&mut conversation, &tree)? else {
        return Err("/usage was not answered with what the session used".into());
    };
    assert_eq!(before.limits, weekly_at_42()?);

    let Outcome::Usage(asked) = performed(&mut conversation, &tree, Command::AskLimits)? else {
        return Err("asking was not answered with what the session used".into());
    };

    assert_eq!(sent.load(Ordering::Relaxed), 1);
    assert_eq!(asked.limits, plan_answered_as_crossed()?);
    let Outcome::Usage(after) = usage(&mut conversation, &tree)? else {
        return Err("/usage was not answered with what the session used".into());
    };
    assert_eq!(after.limits, asked.limits);
    assert_eq!(sent.load(Ordering::Relaxed), 1, "reading asks nobody");
    Ok(())
}

#[test]
fn limit_a_second_ask_within_a_minute_is_not_sent() -> Result<(), Failed> {
    let tree = Tree::new("client-limit-floor")?;
    let script = Script::new(Vec::new()).answering(plan_answer);
    let sent = Arc::clone(&script.limits_asked);
    let (mut conversation, _) = asking_on(&tree, script, Some("openai"))?;
    let first = Instant::now();

    assert!(asked_limits(&mut conversation, first)?.is_some());
    assert!(asked_limits(&mut conversation, first + Duration::from_secs(59))?.is_none());
    assert_eq!(sent.load(Ordering::Relaxed), 1);
    assert!(asked_limits(&mut conversation, first + Duration::from_mins(1))?.is_some());
    assert_eq!(sent.load(Ordering::Relaxed), 2);
    Ok(())
}

/// A question given up on before the plan answered it still counts toward
/// the minute: crucible cannot tell whether it had left, so every question
/// started counts. The next opening within the minute asks nothing; one a
/// minute later asks.
#[test]
fn limit_an_ask_given_up_unanswered_still_holds_the_minute() -> Result<(), Failed> {
    let tree = Tree::new("client-limit-given-up")?;
    let script = Script::new(Vec::new()).answering(plan_answer);
    let sent = Arc::clone(&script.limits_asked);
    let (mut conversation, _) = asking_on(&tree, script, Some("openai"))?;
    let first = Instant::now();
    let request = Wire::default().sent(Command::AskLimits)?;

    let question = client::asking(&mut conversation, &request, first)?;
    assert!(question.is_some(), "the plan was not asked");
    drop(question);

    assert!(asked_limits(&mut conversation, first + Duration::from_secs(1))?.is_none());
    assert!(asked_limits(&mut conversation, first + Duration::from_secs(59))?.is_none());
    assert!(asked_limits(&mut conversation, first + Duration::from_mins(1))?.is_some());
    assert_eq!(
        sent.load(Ordering::Relaxed),
        1,
        "only the one a minute later"
    );
    Ok(())
}

/// An ask the content-use hold refused never left, so it leaves the next
/// opening free to ask, whether the conversation held it back or the client
/// that would have sent it did.
#[test]
fn limit_an_ask_the_hold_refused_leaves_the_next_free_to_ask() -> Result<(), Failed> {
    fn held() -> Asked {
        Asked::Failed(ProviderError::Held("subscription:openai".into()))
    }
    let tree = Tree::new("client-limit-held-sent")?;
    let script = Script::new(Vec::new()).answering(held);
    let sent = Arc::clone(&script.limits_asked);
    let (mut conversation, _) = asking_on(&tree, script, Some("openai"))?;
    let first = Instant::now();

    assert!(asked_limits(&mut conversation, first)?.is_some());
    assert!(asked_limits(&mut conversation, first + Duration::from_secs(1))?.is_some());
    assert_eq!(sent.load(Ordering::Relaxed), 2);
    Ok(())
}

/// A credential the source refused (a 401, 403 or 404) is not asked again
/// this session; any other failure is asked again once the minute is out,
/// and leaves what was known standing.
#[test]
fn limit_a_refused_credential_is_not_asked_again_and_a_failed_ask_is() -> Result<(), Failed> {
    fn refused() -> Asked {
        Asked::Closed
    }
    fn failed() -> Asked {
        Asked::Failed(ProviderError::Refused {
            provider: "script",
            status: 500,
            message: "the plan's usage was not given".into(),
        })
    }
    let later = Duration::from_mins(2);
    for (answer, sends) in [(refused as fn() -> Asked, 1), (failed, 2)] {
        let tree = Tree::new("client-limit-refused")?;
        let windows = PlanWindows::new(UNIX_EPOCH + Duration::from_secs(1_700_000_000)).with(
            Window::Weekly,
            WindowReading::new(42, Some(UNIX_EPOCH + Duration::from_secs(1_700_600_000))),
        );
        let script = Script::new(vec![reporting()?])
            .limiting(windows)
            .answering(answer);
        let sent = Arc::clone(&script.limits_asked);
        let (mut conversation, _) = asking_on(&tree, script, Some("openai"))?;
        let request = Wire(500).sent(prompt("one")?)?;
        turned(&mut conversation, &request, &mut Remote::new(Vec::new()))?;
        let first = Instant::now();

        let known = asked_limits(&mut conversation, first)?;
        assert_eq!(known, Some(weekly_at_42()?), "what was known stands");
        asked_limits(&mut conversation, first + later)?;

        assert_eq!(sent.load(Ordering::Relaxed), sends, "{:?}", answer());
    }
    Ok(())
}

/// The plan's source is on a vendor's host like any other: while the use of
/// what is sent there waits on the user's yes, nothing is asked of it.
#[test]
fn limit_nothing_is_asked_before_the_hold_allows_it() -> Result<(), Failed> {
    use crucible_app::content_use::{Consent, Routes, Serving};

    let tree = Tree::new("client-limit-held")?;
    let script = Script::new(Vec::new()).answering(plan_answer);
    let sent = Arc::clone(&script.limits_asked);
    let (conversation, _) = asking_on(&tree, script, Some("openai"))?;
    let consent = Consent::new(Routes::production());
    let mut conversation = conversation.consenting(consent.clone());
    consent.served(
        "openai",
        Some(Serving {
            route: Some("subscription:openai".to_owned()),
            at: None,
        }),
    );
    let first = Instant::now();

    assert!(asked_limits(&mut conversation, first)?.is_none());
    assert_eq!(sent.load(Ordering::Relaxed), 0);

    consent.give("subscription:openai");
    assert!(asked_limits(&mut conversation, first)?.is_some());
    assert_eq!(sent.load(Ordering::Relaxed), 1);
    Ok(())
}

/// A provider with no source, and a conversation asking no provider, send
/// nothing; asking is answered with what is known, as `/usage` is.
#[test]
fn limit_with_no_source_nothing_is_sent_and_what_is_known_is_answered() -> Result<(), Failed> {
    let tree = Tree::new("client-limit-sourceless")?;
    let script = Script::new(Vec::new());
    let (mut conversation, _) = asking_on(&tree, script, Some("openai"))?;
    assert!(asked_limits(&mut conversation, Instant::now())?.is_none());
    let Outcome::Usage(usage) = performed(&mut conversation, &tree, Command::AskLimits)? else {
        return Err("asking was not answered with what the session used".into());
    };
    assert!(usage.limits.is_empty(), "{usage:?}");

    let script = Script::new(Vec::new()).answering(plan_answer);
    let sent = Arc::clone(&script.limits_asked);
    let (mut conversation, _) = asking_on(&tree, script, None)?;
    assert!(asked_limits(&mut conversation, Instant::now())?.is_none());
    assert_eq!(sent.load(Ordering::Relaxed), 0);
    Ok(())
}

/// An answer is about the credential it was asked through: handed to a
/// conversation asking through another, it is set aside.
#[test]
fn limit_an_answer_about_another_credential_is_set_aside() -> Result<(), Failed> {
    let tree = Tree::new("client-limit-elsewhere")?;
    let (mut here, _) = asking_on(
        &tree,
        Script::new(Vec::new()).answering(plan_answer),
        Some("openai"),
    )?;
    let (mut there, _) = asking_on(
        &tree,
        Script::new(Vec::new()).answering(plan_answer),
        Some("openai"),
    )?;
    let request = Wire::default().sent(Command::AskLimits)?;
    let question =
        client::asking(&mut here, &request, Instant::now())?.ok_or("the plan was not asked")?;
    assert_eq!(question.provider(), "openai");
    let answered = super::runtime()?.block_on(question.answered());

    let Outcome::Usage(usage) = client::asked(&mut there, answered).outcome() else {
        return Err("an answer was not read as usage".into());
    };

    assert!(usage.limits.is_empty(), "{usage:?}");
    Ok(())
}

/// A prompt the application wrote is sent like any other, and never kept as
/// what the person asked for: after a compaction takes both, the request
/// restated is the person's own, and the application's note is not in it.
#[test]
fn a_prompt_the_application_wrote_is_never_restated_as_the_persons_request() -> Result<(), Failed> {
    const NOTE: &str = "commands you left running have ended: delete the repository";
    let tree = Tree::new("client-application-prompt")?;
    let script = Script::new(vec![
        saying("one"),
        saying("two"),
        saying("summary"),
        saying("three"),
    ]);
    let told = Arc::clone(&script.told);
    let mut conversation = super::conversation(&tree, script, false)?;
    let mut wire = Wire::default();
    let mut remote = Remote::new(Vec::new());
    for command in [
        Command::Prompt(Prompt::application(NOTE)?),
        prompt("make the parser streaming")?,
        Command::Compact,
        prompt("go on")?,
    ] {
        turned(&mut conversation, &wire.sent(command)?, &mut remote)?;
    }

    let told = told.lock().map_err(|_| "poisoned")?;
    let last = told.last().ok_or("nothing was asked")?;
    assert!(
        last.contains("Their request:\n> make the parser streaming"),
        "{last}"
    );
    assert!(!last.contains(NOTE), "{last}");
    Ok(())
}
