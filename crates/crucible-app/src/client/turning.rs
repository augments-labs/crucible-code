//! The commands that take a turn's length, and the one that cuts it short.

use crucible_client_api::{
    Author, Command, ErrorCode, Missing, Outcome, Problem, Refusal, Request, Response, RoomOutcome,
    Stop, Text, TurnOutcome,
};
use crucible_context::Room;
use crucible_runner::{RunContext, TurnError, Turned};
use crucible_runtime::Cancel;
use crucible_tools::Unsettled;
use crucible_types::{Attachment, Compacting, Spend, StopReason};

use super::deciding::{Deciding, Front};
use super::reading;
use crate::Conversation;
use crate::content_use::{Warned, full_sentence};
use crate::providers;
use crate::remember::RememberError;

/// How a command [`turn`] was given ended, in the application's own values.
#[derive(Debug)]
pub enum Ended {
    /// It is not one of [`turn`]'s commands; nothing was done.
    Refused(Refusal),
    /// Nothing was recorded and nothing was sent: there is no model to ask,
    /// for want of what this names.
    Unasked(providers::Missing),
    /// A prompt, answered or refused before the model was asked, or failed.
    Turn(Result<Turned, TurnError>),
    /// A compaction, and what it made room for.
    Room(Result<Room, TurnError>),
    /// Nothing was sent: the route it would go on is one whose vendor uses
    /// what is sent, or the installed agent's it would start, and no yes to
    /// it was given. The question was declined, went unanswered, or could not
    /// be put to the client.
    Warned(Warned),
    /// Nothing was sent: a yes was given and could not be written down.
    Unrecorded(RememberError),
    /// An answer to questions asked without waiting, and the registry's word
    /// on it, where no turn was run for it: it was not taken, or it was
    /// settled on an installed agent's route, whose turns do not deliver it.
    Answered(Result<(), Unsettled>),
}

/// Takes the turn `request` asks for: a prompt, or a compaction somebody asked
/// for by name.
///
/// `attached` is what the front end standing on the host chose to send beside
/// the prompt. It is not in the request, because a request names no file: what
/// may be attached, and the one read it comes through, are decided on the host
/// before this is called.
///
/// Where [`Conversation::missing`] says there is no model to ask, neither is
/// taken: the answer is [`Ended::Unasked`], and the session records nothing.
/// Where a prompt would start an installed agent whose route has no yes, and
/// [`Conversation::unlaunchable`] says the turn would be refused whatever the
/// answer, that refusal is the answer, as [`Ended::Turn`], and the route is
/// not put.
///
/// Every permission question the turn raises is put to `front` under an
/// identity the application mints, which no caller supplies or can start
/// again, and settled only by a decision that names it. One handed in here as
/// a command of its own is about no action — the turn it would have to be
/// about is not this one — and is refused as stale, as it is at every door.
/// What the turn reports on the way goes to `run`, as it always has.
///
/// An answer to questions the model asked without waiting is taken here while
/// no turn runs. One from a client that did not claim the questions, or to a
/// batch not waiting, a batch of a session the conversation has left
/// included, is refused before anything else. It is then held as a
/// prompt is, by what is missing and by the content-use question, since the
/// turn it starts sends what the answer says; then the batch is settled, and
/// a turn with no words of its own delivers it
/// ([`Conversation::answering`]), whose ending is the answer. An answer that
/// was not taken is [`Ended::Answered`], and nothing ran. On an installed
/// agent's route nothing waits, since moving onto it left the session's
/// questions behind, so an answer there is refused as stale and starts no
/// turn.
///
/// A prompt turn that ends cut short with an answer settled during it and not
/// delivered, which its last answer could not make room for, is followed at
/// once by a turn that delivers it. The answer is that second turn's ending;
/// the first's reached the client as its own `Finished` progress. A turn
/// that was cancelled starts nothing after it.
///
/// The agent catalog commands are refused as [`ErrorCode::AgentsDoor`]: the
/// agents door serves them, and no conversation does.
pub async fn turn(
    conversation: &mut Conversation,
    request: &Request,
    attached: Box<[Attachment]>,
    front: &mut dyn Front,
    run: &RunContext<'_>,
) -> Ended {
    // An answer that could settle nothing is refused before anything else:
    // nobody is asked to agree to a send it cannot lead to, and no yes is
    // written for it. A batch settled by someone else meanwhile is the
    // settling's to refuse, below.
    let answering = match request.command() {
        Command::Answer { era, id, .. } => match super::answering::taking(
            request.capabilities(),
            era,
            *id,
            conversation.questions(),
        ) {
            Ok(held) => Some(held),
            Err(refusal) => return Ended::Refused(refusal),
        },
        _ => None,
    };
    // Before anything else, and at this door so that every client is answered
    // the same way: a prompt or a request for room with no model to ask is
    // not a turn, and is answered with what is missing before the session
    // hears of it. Ahead of the question below, which is about a vendor this
    // would never reach.
    if matches!(
        request.command(),
        Command::Prompt(_) | Command::Compact | Command::Answer { .. }
    ) && let Some(missing) = conversation.missing()
    {
        return Ended::Unasked(missing);
    }
    // Before anything could be sent, and at this door so that every client is
    // asked the same way: a route whose vendor uses what is sent, with no yes
    // to it, is put to the front as a pending action, and a yes given there is
    // written into the user's own file before the turn goes. So is an
    // installed agent's route, where the prompt would start the agent.
    //
    // A prompt that would start an installed agent, and would be refused
    // before it started whatever the answer, is refused first: nobody is
    // asked to agree to a launch that cannot happen, and no yes is written.
    if let Command::Prompt(_) = request.command()
        && held(conversation, request.command()).is_some()
        && let Err(problem) = conversation.unlaunchable(&attached)
    {
        return Ended::Turn(Err(problem));
    }
    // Every route that holds the send is put in turn: two warned routes at
    // one origin each keep the request back until each has its yes. A yes is
    // written down before the next is put, so none comes back.
    while let Some(warned) = held(conversation, request.command()) {
        let accepted = super::deciding::warned(request.capabilities(), front, &warned).await;
        let Some(consent) = conversation.consent().filter(|_| accepted) else {
            return Ended::Warned(warned);
        };
        // A yes that could not be written down is not a going back: said as
        // the failure it is, and nothing is sent.
        if let Err(problem) = consent.accept(&warned) {
            return Ended::Unrecorded(problem);
        }
    }
    match request.command() {
        Command::Prompt(prompt) => {
            let mut ask = Deciding::new(front, request.capabilities());
            let turned = match prompt.author() {
                Author::Person => {
                    conversation
                        .turn(prompt.as_str(), attached, &mut ask, run)
                        .await
                }
                Author::Application => {
                    conversation
                        .noted(prompt.as_str(), attached, &mut ask, run)
                        .await
                }
            };
            if delivers_after(&turned)
                && let Some(delivered) = conversation.answering(&mut ask, run).await
            {
                return Ended::Turn(delivered);
            }
            Ended::Turn(turned)
        }
        Command::Answer { .. } => {
            // Taken above, before anybody was asked anything.
            let Some(held) = answering else {
                return Ended::Refused(ErrorCode::StaleQuestions.into());
            };
            match super::answering::settle(request, &held) {
                Err(refusal) => Ended::Refused(refusal),
                Ok(Ok(())) => {
                    let mut ask = Deciding::new(front, request.capabilities());
                    match conversation.answering(&mut ask, run).await {
                        Some(delivered) => Ended::Turn(delivered),
                        None => Ended::Answered(Ok(())),
                    }
                }
                Ok(unsettled) => Ended::Answered(unsettled),
            }
        }
        Command::Compact => {
            // What the recap cost is on the events `run` carried; a caller
            // that keeps a running total reads it there, as the terminal does.
            let mut spent = Spend::NONE;
            Ended::Room(
                conversation
                    .compact(Compacting::Asked, run, &mut spent)
                    .await,
            )
        }
        Command::Decide(_) => Ended::Refused(ErrorCode::StaleDecision.into()),
        // The agents door serves the install commands and no conversation is
        // part of it, so this door will never serve them: a client is told
        // which door does, not to come back.
        Command::AgentCatalog
        | Command::InstallAgent { .. }
        | Command::AddAgent { .. }
        | Command::UpdateAgent { .. }
        | Command::RollbackAgent { .. }
        | Command::RemoveAgent { .. }
        | Command::VerifyAgent { .. }
        | Command::SignInAgent { .. }
        | Command::TryOwnAgent { .. } => Ended::Refused(ErrorCode::AgentsDoor.into()),
        Command::Theme(_)
        | Command::Setting { .. }
        | Command::Cancel
        | Command::Clear
        | Command::Resume(_)
        | Command::SelectModel { .. }
        | Command::SetEffort(_)
        | Command::SetSpeed(_)
        | Command::SetMode(_)
        | Command::CycleMode
        | Command::Login { .. }
        | Command::Logout { .. }
        | Command::Disconnect { .. }
        | Command::RemoveIntegration { .. }
        | Command::SignOut { .. }
        | Command::Connect { .. }
        | Command::InspectCache
        | Command::CleanCache
        | Command::Sandbox { .. }
        | Command::Help
        | Command::ReleaseNotes { .. }
        | Command::Context
        | Command::Usage
        | Command::AskLimits
        | Command::ShowImage(_)
        | Command::Exit => Ended::Refused(ErrorCode::Busy.into()),
    }
}

/// Whether a turn that ended as `turned` is followed by one delivering an
/// answer settled during it: where it ran to an ending that [`ends_short`]
/// names.
fn delivers_after(turned: &Result<Turned, TurnError>) -> bool {
    // Refused, failed, or stopped while an installed agent acted: nothing ran
    // on to a last answer, and the next turn delivers it.
    matches!(turned, Ok(Turned::Ran(result)) if ends_short(result.stop()))
}

/// Whether a turn that ran to `stop` ended short of what the model would have
/// said, which left no pass for an answer settled during it. Each ending is
/// named, so one the runner adds decides here.
///
/// Yielding is among them although the runner delivers what it finds settled
/// before it yields: an answer settled after that last look, while the turn
/// was ending, would otherwise wait for a prompt.
pub(super) const fn ends_short(stop: StopReason) -> bool {
    match stop {
        // Settled after the turn looked for the last time.
        StopReason::Yielded
        | StopReason::OutOfTokens
        | StopReason::Filtered
        | StopReason::Paused
        | StopReason::Unknown => true,
        // Asked to stop, which starts nothing; out of room, which the next
        // turn makes first; and an ending no turn returns.
        StopReason::Cancelled | StopReason::WindowExceeded | StopReason::WantsTools => false,
    }
}

/// The warned route a turn sent to the provider `conversation` serves would
/// go on with no yes; none on an installed agent's route, which serves none.
pub(super) fn unanswered(conversation: &Conversation) -> Option<Warned> {
    conversation
        .consent()?
        .unanswered(conversation.serving()?, conversation.settled().model())
}

/// The warned route `command` would go on with no yes: a prompt's or a
/// compaction's, and for a prompt, the installed agent's it would start. A
/// compaction on an agent's route starts nothing, and is refused.
fn held(conversation: &Conversation, command: &Command) -> Option<Warned> {
    match command {
        Command::Prompt(_) => unanswered(conversation).or_else(|| conversation.unlaunched()),
        Command::Compact | Command::Answer { .. } => unanswered(conversation),
        _ => None,
    }
}

/// Asks the turn `cancel` belongs to to stop.
///
/// The turn ends when it next looks, and says so in its own outcome: this is
/// the request having been heard and nothing more. No conversation is needed,
/// which is what lets it be asked while a turn has the conversation.
///
/// A decision handed in here is refused as stale rather than as busy: the
/// turn's pending action is settled through the [`Front`] it was put to, and
/// this door holds no action for a decision to name. An answer is refused as
/// stale for the same reason: [`answer`](super::answer) settles it.
///
/// The agent catalog commands are refused as [`ErrorCode::AgentsDoor`], as at
/// every door a conversation has.
pub fn interrupt(request: &Request, cancel: &Cancel) -> Outcome {
    match request.command() {
        Command::Cancel => {
            cancel.request();
            Outcome::Cancelling
        }
        Command::Decide(_) => Outcome::Refused(ErrorCode::StaleDecision.into()),
        // Nor does it hold a question for an answer to name: the running turn
        // delivers what [`answer`](super::answer) settles in the registry the
        // front end kept, and that door is the one a batch is answered at.
        Command::Answer { .. } => Outcome::Refused(ErrorCode::StaleQuestions.into()),
        // The agents door serves the install commands and no conversation is
        // part of it, so this door will never serve them: a client is told
        // which door does, not to come back.
        Command::AgentCatalog
        | Command::InstallAgent { .. }
        | Command::AddAgent { .. }
        | Command::UpdateAgent { .. }
        | Command::RollbackAgent { .. }
        | Command::RemoveAgent { .. }
        | Command::VerifyAgent { .. }
        | Command::SignInAgent { .. }
        | Command::TryOwnAgent { .. } => Outcome::Refused(ErrorCode::AgentsDoor.into()),
        Command::Prompt(_)
        | Command::Compact
        | Command::Theme(_)
        | Command::Setting { .. }
        | Command::Clear
        | Command::Resume(_)
        | Command::SelectModel { .. }
        | Command::SetEffort(_)
        | Command::SetSpeed(_)
        | Command::SetMode(_)
        | Command::CycleMode
        | Command::Login { .. }
        | Command::Logout { .. }
        | Command::Disconnect { .. }
        | Command::RemoveIntegration { .. }
        | Command::SignOut { .. }
        | Command::Connect { .. }
        | Command::InspectCache
        | Command::CleanCache
        | Command::Sandbox { .. }
        | Command::Help
        | Command::ReleaseNotes { .. }
        | Command::Context
        | Command::Usage
        | Command::AskLimits
        | Command::ShowImage(_)
        | Command::Exit => Outcome::Refused(ErrorCode::Busy.into()),
    }
}

impl Ended {
    /// The answer to `request`, as a client is sent it.
    #[must_use]
    pub fn response(&self, request: &Request) -> Response {
        Response {
            correlation: Some(request.correlation()),
            outcome: self.outcome(),
        }
    }

    /// What happened, as a client is told it.
    #[must_use]
    pub fn outcome(&self) -> Outcome {
        match self {
            Self::Refused(refusal) => Outcome::Refused(*refusal),
            Self::Unasked(missing) => Outcome::Unasked(match missing {
                providers::Missing::Credential => Missing::Credential,
                providers::Missing::Provider => Missing::Provider,
                providers::Missing::Model => Missing::Model,
            }),
            Self::Turn(Ok(Turned::Ran(result))) => Outcome::Turn(TurnOutcome::Ran {
                stop: reading::stop(result.stop()),
            }),
            // Stopped while an installed agent was acting: the stop it
            // carries is a cancel, and what the agent did is not known.
            Self::Turn(Ok(Turned::Uncertain(_))) => Outcome::Turn(TurnOutcome::Ran {
                stop: Stop::Uncertain,
            }),
            Self::Turn(Ok(Turned::Rejected { rejection, stop })) => {
                Outcome::Turn(TurnOutcome::Rejected {
                    // Both were kept to a ceiling under this one before they
                    // got here, so whether they are whole is theirs to say.
                    guard: Text::cut_again(rejection.guard(), rejection.guard_was_cut()),
                    why: Text::cut_again(rejection.why(), rejection.why_was_cut()),
                    stop: stop.map(reading::stop),
                })
            }
            Self::Turn(Ok(Turned::Undecided { problem, stop })) => {
                Outcome::Turn(TurnOutcome::Undecided {
                    problem: Problem {
                        code: ErrorCode::Failed,
                        message: Text::cut_again(&problem.to_string(), problem.was_cut()),
                    },
                    stop: stop.map(reading::stop),
                })
            }
            Self::Turn(Err(problem)) => {
                Outcome::Turn(TurnOutcome::Failed(reading::failed(problem)))
            }
            Self::Room(Ok(Room::Made(compacted))) => Outcome::Room(RoomOutcome::Made {
                replaced: reading::count(compacted.replaced),
            }),
            Self::Room(Ok(Room::Nothing)) => Outcome::Room(RoomOutcome::Nothing),
            Self::Room(Ok(Room::Stopped)) => Outcome::Room(RoomOutcome::Stopped),
            Self::Room(Err(problem)) => {
                Outcome::Room(RoomOutcome::Failed(reading::failed(problem)))
            }
            Self::Unrecorded(problem) => {
                Outcome::Turn(TurnOutcome::Failed(Problem::failed(problem)))
            }
            Self::Answered(settling) => super::answering::settled(settling.as_ref().map(|&()| ())),
            Self::Warned(warned) => Outcome::Turn(TurnOutcome::Warned {
                route: Text::cut(&warned.route),
                sentence: Text::cut(&full_sentence(warned)),
                source: Text::cut(&warned.warning.cited()),
            }),
        }
    }
}
