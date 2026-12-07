//! Argument parsing, and what the arguments and the files together decided.
//!
//! The command line is read here and resolved against the configuration. What
//! those answers choose is then built in two halves: the terminal, the renderer
//! and the terms every turn runs under are put together here, because they are
//! what a failure has to be reported through; the provider, the tools and the
//! session are put together by the application crate, in
//! [`crucible_app::startup`], which hands back the conversation the loop then
//! drives. Everything below is reached as a trait object, which is what leaves
//! every crate free of the others.
//!
//! Nothing above this file knows what an HTTP client is, and nothing below it
//! knows what the command line said.

mod agents;
mod auth;
mod browser;
mod choice;
mod client;
#[cfg(test)]
mod colour_rule;
mod completion;
mod converse;
mod counting;
mod draw;
mod ending;
mod failure;
#[cfg(test)]
mod fake;
mod freed;
mod gathering;
mod kept;
mod math_engine;
mod opening;
pub(super) mod panicked;
mod picture_cache;
mod pictures;
#[cfg(test)]
mod sample;
mod seen;
mod standing;
mod style;
mod update;

use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::io::{self, IsTerminal as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use clap_complete::Shell;
use crucible_app::AppError;
use crucible_app::content_use;
use crucible_app::providers::{
    Providers, Served, available, chosen, providers, re_serving, re_sourcing, unasked,
};
use crucible_app::services::{Services, Unfinished};
use crucible_app::startup::{self, Startup, assemble_sharing, served};
use crucible_app::subscription::Subscriptions;
use crucible_auth::Store;
use crucible_builtins::{Background, Ledger, Plan};
use crucible_config::{Home, Settings};
use crucible_models::Effort;
use crucible_runtime::Cancel;
use crucible_tools::Revealed;
use crucible_tui::{
    RawError, Renderer, ScreenError, SystemTerminal, TerminalError, Title, TitleError, Welcome,
    graphics,
};
use crucible_types::SessionId;
use crucible_workspace::Workspace;

use crate::cli::choice::Choice;
use crate::cli::converse::Terms;
use crate::cli::draw::Opening;
use crate::cli::failure::failing;
use crate::cli::style::Style;

/// How long the terminal is given to say what colour its background is.
///
/// **This is blocking I/O on the startup path, which `performance-budgets.md`
/// forbids outright.** It is written down here rather than argued away: the
/// rule is absolute and this is an exception to it. What makes the exception
/// defensible is that the cost is bounded by this constant rather than by the
/// terminal — eight milliseconds of a twenty-millisecond budget, worst case,
/// once per run — and `bench-first-frame` measures the whole path, so the
/// budget is the thing that decides whether it stays affordable rather than
/// this comment.
///
/// A terminal that implements the question answers in about a millisecond. One
/// that does not costs this much once and is never asked again, and what it
/// loses is the band behind the prompt rather than anything it needs. Terminals
/// where the answer would be slow are not asked at all — see `RELAYED` in
/// `crucible_tui::ground`, and the reason there is about a late reply becoming
/// a keystroke rather than about the wait.
///
/// The way out, when it is worth the machinery: ask on a thread and let the
/// answer land in `Terms::style` at the next prompt, which the loop already
/// re-reads per turn. That trades this exception for a second writer to the
/// terminal, which is its own rule.
const PATIENCE: std::time::Duration = std::time::Duration::from_millis(8);

/// The command-line surface.
///
/// Unstable for the whole 0.x line: flags may be renamed or removed in any
/// 0.x release without a deprecation period.
///
/// `long_about` is spelled out rather than left to this doc comment, which clap
/// would otherwise print: what a contributor needs to know about this struct is
/// not what a user needs to know about the program.
#[derive(Debug, Parser)]
#[command(
    name = "crucible",
    version,
    about = "The harness where agents are forged.",
    long_about = "The harness where agents are forged.

A coding agent that works in the terminal. Type a prompt; it reads, searches, \
edits and runs things in the current directory, and asks before anything that \
changes a file or starts a process.

--model takes a model name, optionally qualified by the provider serving it: \
claude-sonnet-5, or openai/gpt-5.6-terra. The provider is whichever holds a \
usable credential — a key in one of ANTHROPIC_API_KEY, DASHSCOPE_API_KEY, \
DEEPSEEK_API_KEY, GEMINI_API_KEY, META_API_KEY, MIMO_API_KEY, MINIMAX_API_KEY, \
MISTRAL_API_KEY, MOONSHOT_API_KEY, OPENAI_API_KEY, XAI_API_KEY and ZAI_API_KEY (a variable \
exported empty holds none, so it does not compete), \
or one stored by /login, whether an API key or an account login. Where more \
than one is usable, qualify the name or set provider for one of them. \
The key is read from that provider's variable, or from whichever one its \
apiKeyEnv names.

MoonshotAI issues a key against one of two consoles and refuses it at the \
other, and nothing in the key says which. crucible asks the coding console; a \
key from the open platform sets providers.moonshot.baseUrl to \
https://api.moonshot.ai/v1/chat/completions, the whole address requests are \
posted to.

A key in DASHSCOPE_API_KEY, MINIMAX_API_KEY or ZAI_API_KEY is sent to the \
vendor's international site. A key of its mainland China site is given \
through /login, or sets that provider's baseUrl.

--effort says how hard to think, as low, medium, high, xhigh or max, on every \
turn of the session. Left off, it is providers.<name>.effort, and where nothing \
says either, whatever the vendor's own default is for the model being asked. \
Not every model takes one, and a rung named for a model that does not is \
refused by its vendor rather than dropped.

Startup builds in no model. Left off, or given as a provider and a bare slash, \
the model comes from your configuration; where nothing says, crucible starts \
and asks rather than picking one, and /model writes your answer down, as \
/login writes its provider's default.

crucible keeps its own files in ~/.crucible (or the directory CRUCIBLE_CODE_HOME \
names), and reads config.json there, then .crucible/config.json and .crucible/config.local.json in the directory it was \
started in. Nearer wins; the command line is nearer than all of them.

Sessions are written one file per session, and --continue picks up the most \
recent one for this directory. --resume picks up the exact session an id \
names instead; a quitting session prints its own id on the way out, and \
/resume inside a session lists the rest. sessions list says which sessions \
were recorded for this directory, newest first, with when each started, how \
many messages it holds, its branch, its saved title and what ran it, and \
stops; --json writes it as one JSON document instead. It reads the session \
index and the opening lines of each log, so nothing anybody wrote in a \
session is shown, and no session is opened, resumed or written to.

extensions list says what is installed in ~/.crucible/extensions (or the \
extensions directory under CRUCIBLE_CODE_HOME), with what each \
manifest asks to be allowed to do and the digest crucible took over its bytes, \
and stops; --extensions is the same list. Nothing installed is run to produce \
that list, which is the point of being able to read it.

sandbox inspect prints the confinement a command in this directory would run \
under — which backend would enforce it, what that backend can and cannot hold, \
the reach and ceilings a command would get, and why it would be refused — and \
stops; --json writes it as one JSON document instead. Nothing is started to \
produce it, so what only starting the backend could tell is said to be \
unverified, and every path in it but the workspace root is a digest. --sandbox \
is the same report as text.

--with-mcp names a server written down under mcp.servers and hosts it for this \
run, and may be repeated. A configuration file is a list of servers you could \
run; nothing is started until a run names one. What a hosted server offers is \
called as mcp:<server>/<tool>, and it runs confined the way a command does. \
mcp list says which servers your home configuration writes down, and mcp get \
NAME how one would be started, with every variable's value and whatever in \
its arguments could be a secret left out, and stops. Neither starts a server, \
so neither says whether one would start.

completion SHELL writes a completion script for bash, zsh, fish, powershell \
or elvish, made from this command line as it is, and stops. It reads no \
configuration and opens no terminal.

agents search lists the coding agents the agent catalog offers and stops. \
agents install, add, update, rollback and remove each ask on this terminal \
before anything is downloaded or changed, and stop; with no terminal to ask \
on, nothing changes. agents verify checks an installed agent's files against \
what was installed, and agents sign-in signs a configured instance in. /login \
then runs an installed release for an agent it sets up.

update says whether a release later than this one is out and, where \
install.sh installed crucible, downloads it, checks it against the release's \
SHA256SUMS, makes it the active release and stops; a release that does not \
then run as itself is rolled back. update --check only says, and exits 3 when \
a later release is out; update --dry-run says what would be installed. Asking \
is what updates: updates.check does not stop it, and a build cargo made, a \
copy put in place by hand and a Windows install are refused with the way \
each is updated instead.

Flags, session files and config are unstable for the whole 0.x line.",
    args_conflicts_with_subcommands = true
)]
struct Cli {
    /// Carry on the most recent session for this directory.
    #[arg(short, long)]
    r#continue: bool,

    /// Pick up the exact session this id names, from the parting message or
    /// the /resume picker.
    #[arg(short, long, value_name = "SESSION_ID", conflicts_with = "continue")]
    resume: Option<String>,

    /// The model to ask, optionally as provider/model. Left off, it is
    /// whatever your configuration chose for the provider whose key is set.
    #[arg(short, long)]
    model: Option<String>,

    /// How hard to think: low, medium, high, xhigh or max. Left off, it is
    /// what your configuration chose for this provider, and where nothing
    /// says, the vendor's own default for the model.
    #[arg(short, long, value_name = "RUNG")]
    effort: Option<Effort>,

    /// Host an MCP server written down under mcp.servers, by name. Repeat it
    /// for each one. Nothing is hosted unless it is named here.
    #[arg(long = "with-mcp", value_name = "NAME")]
    with_mcp: Vec<String>,

    /// List what is installed in crucible's extensions directory and stop,
    /// without running any of it.
    #[arg(
        long,
        conflicts_with_all = ["continue", "resume", "model", "effort", "with_mcp"]
    )]
    extensions: bool,

    /// Print the confinement a command in this directory would run under and
    /// stop, without starting anything. The same as `sandbox inspect`.
    #[arg(
        long,
        conflicts_with_all = ["continue", "resume", "model", "effort", "with_mcp", "extensions"]
    )]
    sandbox: bool,

    /// Explicit one-time operating-system maintenance commands.
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Inspect confinement here, or provision or remove native sandbox
    /// support.
    Sandbox {
        #[command(subcommand)]
        action: SandboxAction,
    },
    /// Parse and validate the effective configuration, and stop.
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
    /// Check whether this machine is ready to run a conversation, offline,
    /// and stop.
    Doctor {
        /// Print one JSON document to stdout instead of the human report.
        #[arg(long)]
        json: bool,
    },
    /// Say, store or remove the credentials crucible signs providers in
    /// with, offline but for a sign-in.
    Auth {
        #[command(subcommand)]
        action: AuthAction,
    },
    /// Say which MCP servers your configuration writes down, without
    /// starting any of them, and stop.
    Mcp {
        #[command(subcommand)]
        action: McpAction,
    },
    /// Say what is installed in crucible's extensions directory, without
    /// running any of it, and stop.
    Extensions {
        #[command(subcommand)]
        action: ExtensionsAction,
    },
    /// Say which sessions were recorded for this directory, without opening
    /// any of them, and stop.
    Sessions {
        #[command(subcommand)]
        action: SessionsAction,
    },
    /// Say whether a later release is out, or install it in place of this
    /// one where install.sh installed it, and stop.
    Update {
        /// Only say whether a later release is out; exit 3 if one is.
        #[arg(long, conflicts_with = "dry_run")]
        check: bool,
        /// Say what an update would install, and change nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// Search, install, update, remove or sign in the coding agents the agent
    /// catalog offers, and stop.
    Agents {
        #[command(subcommand)]
        action: AgentsAction,
    },
    /// Write a completion script for a shell to standard output, and stop.
    Completion {
        /// The shell to write the script for.
        shell: Shell,
    },
}

#[derive(Debug, Subcommand)]
enum AgentsAction {
    /// List the agents the agent catalog offers, with the versions it offers
    /// and those installed, and stop.
    Search {
        /// Keep only the agents whose name holds this, ignoring case.
        text: Option<String>,
    },
    /// Download the release of an agent the agent catalog offers, check it is that
    /// release and put it where crucible runs it from, and stop.
    Install {
        /// The agent, as the agent catalog names it.
        agent: String,
        /// The release, where not the newest the catalog offers this platform.
        version: Option<String>,
    },
    /// Install an agent's release as `install` does, write one more instance of
    /// it into your configuration, and stop.
    Add {
        /// The agent, as the agent catalog names it.
        agent: String,
        /// The release, where not the newest the catalog offers this platform.
        version: Option<String>,
    },
    /// Move an installed agent to the release the agent catalog now offers for
    /// it, and stop.
    Update {
        /// The agent, as the agent catalog names it.
        agent: String,
    },
    /// Move an installed agent back to the release it was on before, and stop.
    Rollback {
        /// The agent, as the agent catalog names it.
        agent: String,
    },
    /// Remove an installed agent's program from this host, and stop.
    Remove {
        /// The agent, as the agent catalog names it.
        agent: String,
    },
    /// Check an installed agent's files against what was recorded when it was
    /// installed, and stop.
    Verify {
        /// The agent, as the agent catalog names it.
        agent: String,
    },
    /// Sign a configured instance of an agent in, and stop.
    SignIn {
        /// The instance, as externalAgents names it.
        instance: String,
        /// The sign-in method, where its agent offers more than one.
        #[arg(long)]
        method: Option<String>,
    },
    /// Find your own program of an agent, say what it is run with, and on a
    /// yes write an instance that runs it as found; nothing is started.
    Try {
        /// The agent, as the agent catalog names it, or antigravity.
        agent: String,
    },
    /// Unpack a download the agent catalog describes, or a package tree its
    /// lock describes, by the rules an install holds it to, write the file
    /// list it unpacked to as JSON, and stop.
    ///
    /// The catalog's intake runs it, so `--help` leaves it out.
    #[command(hide = true)]
    UnpackCheck {
        /// One artifact as the catalog spells it, with no file list; or a
        /// package tree's lock, where the download is a directory.
        entry: PathBuf,
        /// The download; or, for a lock, the directory holding each of its
        /// tarballs under the SHA-512 it is pinned by.
        artifact: PathBuf,
        /// The directory to unpack into, which must not exist.
        out: PathBuf,
    },
    /// Start an agent the agent catalog describes from where its release was
    /// unpacked, in a sandbox with no network, ask it to initialize, write
    /// what it said as JSON, and stop.
    ///
    /// The catalog's intake runs it, so `--help` leaves it out.
    #[command(hide = true)]
    Probe {
        /// The directory the release was unpacked into.
        root: PathBuf,
        /// One entry as the catalog spells it.
        entry: PathBuf,
        /// Start the agent without the sandbox where this machine's cannot close
        /// the network, and say so in the output; for a disposable machine only.
        #[arg(long)]
        unconfined: bool,
    },
}

#[derive(Debug, Subcommand)]
enum SessionsAction {
    /// List the sessions recorded for this directory, newest first, and stop.
    List {
        /// Print one JSON document to stdout instead of the human list.
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Subcommand)]
enum ExtensionsAction {
    /// List every installed extension and stop. The same as `--extensions`.
    List,
}

#[derive(Debug, Subcommand)]
enum McpAction {
    /// List every server written down under mcp.servers, and stop.
    List,
    /// Say how one server would be started, with secrets left out, and stop.
    Get {
        /// The server's name under mcp.servers.
        name: String,
    },
}

#[derive(Debug, Subcommand)]
enum AuthAction {
    /// Say which credential a launch would sign each provider in with,
    /// without sending or renewing anything, and stop.
    Status {
        /// A provider, or a /login row's stored name such as
        /// moonshot@kimi.ai. Left off, every provider.
        provider: Option<String>,
        /// Print one JSON document to stdout instead of the human report.
        #[arg(long)]
        json: bool,
    },
    /// Store a key for a provider, or sign in to its account, the way /login
    /// does.
    Login {
        /// A provider, or a /login row's stored name such as
        /// moonshot@kimi.ai.
        provider: String,
        /// Read the key from standard input rather than a hidden prompt.
        /// A key is never an argument.
        #[arg(long)]
        api_key_stdin: bool,
    },
    /// Take the credentials crucible stored for a provider out of its login
    /// store, the way /logout does.
    Logout {
        /// A provider, or a /login row's stored name.
        provider: String,
    },
}

#[derive(Debug, Subcommand)]
enum ConfigAction {
    /// Parse and validate the effective configuration, and stop.
    Check {
        /// Print one JSON document to stdout instead of the human report.
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Subcommand)]
enum SandboxAction {
    /// Print the confinement a command in this directory would run under, and
    /// stop, without starting anything.
    Inspect {
        /// Print one JSON document to stdout instead of the human report.
        #[arg(long)]
        json: bool,
    },
    #[command(flatten)]
    Maintenance(SandboxMaintenance),
}

#[derive(Debug, Subcommand)]
enum SandboxMaintenance {
    /// Provision or repair the native Windows sandbox. Run once from an
    /// Administrator PowerShell; ordinary Crucible runs stay unelevated.
    Setup {
        /// User account to provision. Left off, it is the elevated process
        /// owner.
        #[arg(long, value_name = "ACCOUNT")]
        owner: Option<OsString>,
    },
    /// Remove the native Windows account, network policy, and setup record.
    Uninstall {
        /// User account whose setup is removed. Left off, it is the elevated
        /// process owner.
        #[arg(long, value_name = "ACCOUNT")]
        owner: Option<OsString>,
    },
}

/// Why crucible could not run, or could not carry on.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Fatal {
    /// The directory crucible was started in could not be read.
    #[error("the directory crucible was started in could not be read: {0}")]
    Here(io::Error),

    /// The run could not be assembled, or a session could not carry on: the
    /// application's own sentence, said as it wrote it.
    #[error(transparent)]
    App(#[from] AppError),

    /// Native sandbox provisioning or removal could not complete.
    #[error("Windows sandbox maintenance failed: {0}")]
    SandboxMaintenance(io::Error),

    /// A sandbox inspection was made, and the document it would be written as
    /// could not carry it.
    #[error(transparent)]
    Inspection(crucible_app::sandbox::Unwritten),

    /// A sessions list was made, and the document it would be written as
    /// could not carry it.
    #[error(transparent)]
    Sessions(crucible_app::sessions::Unwritten),

    /// The terminal could not be drawn on.
    #[error(transparent)]
    Terminal(#[from] TerminalError),

    /// The terminal would not take a title.
    #[error(transparent)]
    Title(#[from] TitleError),

    /// The terminal would not hand over the keys as they are pressed.
    #[error(transparent)]
    Raw(#[from] RawError),

    /// The terminal would not hand over a screen to draw on.
    #[error(transparent)]
    Screen(#[from] ScreenError),

    /// The command line put nothing before the slash.
    #[error("--model needs a provider before the slash, as in --model openai/gpt-5.6-terra")]
    Providerless,

    /// A prompt arrived that could not be answered, on a run with no terminal
    /// to fix it from.
    ///
    /// Interactively this is a warning and the session carries on, because
    /// `/model` is a key away. Down a pipe there is nobody to type it, so the
    /// prompt is unanswerable and a run that returned nothing must say so in
    /// the one place a script reads: the exit code. Ending with `Ok` there is
    /// the "it does nothing" report, arriving as success.
    #[error("{0} No turn was taken.")]
    Unanswerable(&'static str),

    /// A send on a route whose vendor uses what is sent, with no yes to it and
    /// no terminal to ask on. Ended the way an unanswerable prompt is, for
    /// the same reason: a run that sent nothing must say so where a script
    /// reads.
    #[error("{0}")]
    Unanswered(Box<str>),

    /// Standard input could not be read.
    #[error("could not read what you typed: {0}")]
    Input(io::Error),

    /// A redirected input line would exceed the retained prompt ceiling.
    #[error("what you typed is longer than 1 MiB; no prompt was accepted")]
    InputTooLong,

    /// The task running the turn ended without returning it.
    #[error("the turn ended unexpectedly")]
    Lost,

    /// The process was told to stop from outside while a turn ran, and the
    /// turn has been ended and written down, or while the keyboard was waited
    /// on between turns.
    ///
    /// Carried as an error because it leaves by the way a failed terminal
    /// does, and never printed as one: [`start`] obeys the signal instead,
    /// once everything this run held has been given back.
    #[error("the session was ended from outside")]
    Ended(ending::Told),
}

/// Says a failure the command line met on its own way in the application's
/// words, so one failure has one sentence whichever side of the boundary
/// reached it first.
macro_rules! through_the_application {
    ($($problem:ty),+ $(,)?) => {$(
        impl From<$problem> for Fatal {
            fn from(problem: $problem) -> Self {
                Self::App(problem.into())
            }
        }
    )+};
}

through_the_application!(
    crucible_workspace::PathError,
    crucible_config::ConfigError,
    crucible_registry::RegistryError,
    crucible_session::SessionError,
    crucible_app::providers::ArmError,
);

/// Reads the command line and does what it says.
pub(crate) fn start() -> ExitCode {
    freed::handed_back();
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(refused) => return unparsed(&refused),
    };

    let done = match (&cli.command, cli.extensions, cli.sandbox) {
        (Some(Command::Sandbox { action }), _, _) => match action {
            SandboxAction::Inspect { json } => inspected(*json),
            SandboxAction::Maintenance(action) => maintain_sandbox(action),
        },
        (Some(Command::Config { action }), _, _) => match action {
            ConfigAction::Check { json } => checked(*json),
        },
        (Some(Command::Doctor { json }), _, _) => return diagnosed(*json),
        (Some(Command::Auth { action }), _, _) => {
            return match action {
                AuthAction::Status { provider, json } => auth::status(provider.as_deref(), *json),
                AuthAction::Login {
                    provider,
                    api_key_stdin,
                } => auth::login(provider, *api_key_stdin),
                AuthAction::Logout { provider } => auth::logout(provider),
            };
        }
        (Some(Command::Completion { shell }), _, _) => return completion::completed(*shell),
        (Some(Command::Update { check, dry_run }), _, _) => {
            return update::updated(*check, *dry_run);
        }
        (Some(Command::Agents { action }), _, _) => return agents::acted(action),
        (Some(Command::Mcp { action }), _, _) => declared(action),
        (
            Some(Command::Sessions {
                action: SessionsAction::List { json },
            }),
            _,
            _,
        ) => recalled(*json),
        (
            Some(Command::Extensions {
                action: ExtensionsAction::List,
            }),
            _,
            _,
        )
        | (None, true, _) => listed(),
        (None, _, true) => inspected(false),
        (None, _, _) => run(&cli),
    };

    match done {
        Ok(()) => ExitCode::SUCCESS,
        // Every guard `run` held has been dropped by now — the screen, the
        // keys, the title, the log's writer — which is the whole reason the
        // signal was kept waiting, so this is where it is obeyed.
        Err(Fatal::Ended(told)) => told.obeyed(),
        Err(problem) => fail(&problem),
    }
}

/// Says why the command line did not parse, and exits as the parser would.
///
/// The parser's own sentence quotes the word it did not expect, and on an
/// `auth` command line that word may be a key somebody typed where it is not
/// taken. There the sentence is replaced by one that quotes nothing, unless it
/// is help, a version, or a missing argument, none of which repeats a word.
fn unparsed(refused: &clap::Error) -> ExitCode {
    use clap::error::ErrorKind;

    let code = u8::try_from(refused.exit_code()).unwrap_or(2);
    let quotes_nothing = matches!(
        refused.kind(),
        ErrorKind::DisplayHelp
            | ErrorKind::DisplayVersion
            | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
            | ErrorKind::MissingRequiredArgument
            | ErrorKind::MissingSubcommand
    );
    if quotes_nothing || !std::env::args_os().skip(1).any(|word| word == "auth") {
        let _ = refused.print();
        return ExitCode::from(code);
    }
    let _ = io::stderr().write_all(
        b"error: crucible auth was given a word it does not take, which is not repeated here \
          in case it was a key\n\n\
          A key is never an argument: pipe it to `crucible auth login PROVIDER --api-key-stdin`, \
          or leave the flag off in a terminal to be asked for it.\n\n\
          For more information, try 'crucible auth --help'.\n",
    );
    ExitCode::from(code)
}

#[cfg(target_os = "windows")]
fn maintain_sandbox(action: &SandboxMaintenance) -> Result<(), Fatal> {
    let result = match action {
        SandboxMaintenance::Setup { owner } => {
            crucible_sandbox_broker::setup_windows_sandbox(owner.as_deref())
        }
        SandboxMaintenance::Uninstall { owner } => {
            crucible_sandbox_broker::uninstall_windows_sandbox(owner.as_deref())
        }
    };
    let message = result.map_err(Fatal::SandboxMaintenance)?;
    let _ = writeln!(io::stdout().lock(), "{message}");
    Ok(())
}

#[cfg(not(target_os = "windows"))]
fn maintain_sandbox(_action: &SandboxMaintenance) -> Result<(), Fatal> {
    Err(Fatal::SandboxMaintenance(io::Error::new(
        io::ErrorKind::Unsupported,
        "the native Windows sandbox is available only on Windows",
    )))
}

/// Writes whether the effective configuration holds, and stops.
///
/// Answered here rather than inside [`run`] so that it is answered before
/// anything is built: the command exists so somebody can ask whether their
/// files parse before a session is started on them, and a check that had
/// opened a credential, started a session or launched a provider, an
/// extension or a server on the way would be a poor thing to reach for when
/// one of those is the suspect. The three files are read the way a startup
/// would read them and resolved the way it would resolve them; nothing else
/// is opened, written, launched or dialled.
///
/// A write that fails is dropped for the reason [`listed`] drops one. Where
/// the files do not hold, the first refusal leaves as the process's failure;
/// a command line that does not parse never reaches here, and the parser
/// answers those with its own usage exit. The report quotes what the files
/// said, keys a checkout chose among it, and is written by
/// [`crucible_config::CheckReport`] with what a terminal would act on shown
/// as its escape, so it is written here as it stands.
///
/// Where no file could be read at all, because the directory crucible was
/// started in could not be read or is not one it can work in, or its home
/// could not be found, the text report is not written and the failure is said
/// on standard error alone; `json` still writes one document, a failed one
/// naming the step that stopped and no path, as [`recalled`] does, so a
/// script reading standard output never finds it empty.
fn checked(json: bool) -> Result<(), Fatal> {
    use crucible_config::Unchecked;

    let reached = std::env::current_dir()
        .map_err(|why| (Unchecked::Here, Fatal::Here(why)))
        .and_then(|here| {
            Workspace::open(here).map_err(|why| (Unchecked::Workspace, Fatal::from(why)))
        })
        .and_then(|workspace| {
            Home::find(&|name| std::env::var_os(name))
                .map(|home| (workspace, home))
                .map_err(|why| (Unchecked::Home, Fatal::from(why)))
        });
    let (workspace, home) = match reached {
        Ok(reached) => reached,
        Err((step, why)) => {
            if json {
                let _ = io::stdout().write_all(step.json().as_bytes());
            }
            return Err(why);
        }
    };
    let report = crucible_config::check(&home, workspace.root());

    let said = if json { report.json() } else { report.human() };
    let _ = io::stdout().write_all(said.as_bytes());

    report.into_result()?;
    Ok(())
}

/// Writes whether this machine is ready to run a conversation, and exits with
/// what the report says: 0 healthy, 1 for warnings alone, 2 for a failure.
///
/// Answered here rather than inside [`run`] for the reason [`checked`] is, and
/// further than it: a configuration that does not parse, a missing home or a
/// directory that cannot be read is a check the report fails, not a failure of
/// the run, so the report always comes and standard error stays empty.
/// [`crucible_app::doctor`] owns what is looked at and promises that nothing
/// is written, launched, refreshed or dialled while it is.
///
/// A write that fails is dropped for the reason [`listed`] drops one. A
/// report that could not be written as a document is said where a failure is
/// said, and exits as a failure.
fn diagnosed(json: bool) -> ExitCode {
    let here = std::env::current_dir().ok();
    let home = Home::find(&|name| std::env::var_os(name));
    let report = crucible_app::doctor::examine(crucible_app::doctor::Host {
        here: here.as_deref(),
        home: home.as_ref(),
        from: &|name| std::env::var(name).ok(),
        running: env!("CARGO_PKG_VERSION"),
    });
    let written = if json {
        report.encode()
    } else {
        Ok(crucible_app::doctor::human(&report).into_bytes())
    };
    match written {
        Ok(bytes) => {
            let _ = io::stdout().write_all(&bytes);
            ExitCode::from(report.exit())
        }
        Err(refused) => {
            let line = format!("crucible: the doctor's report could not be written: {refused}\n");
            let _ = io::stderr().write_all(line.as_bytes());
            ExitCode::from(2)
        }
    }
}

/// Writes what is installed to standard output, and stops.
///
/// Answered here rather than inside [`run`] so that it is answered before
/// anything is built: `extensions list`, and `--extensions` before it, exist so
/// somebody can read what crucible found *before* deciding whether any of it
/// should ever run, and a listing that had opened a workspace, read a
/// credential or started a session on the way would be a poor thing to reach
/// for when an extension is the suspect.
///
/// A write that fails is dropped the way [`fail`] drops one. Standard output
/// closing early is a `head` on the other end of a pipe, and there is nothing
/// left of this run to report it to.
fn listed() -> Result<(), Fatal> {
    let home = Home::find(&|name| std::env::var_os(name))?;
    let found = crucible_app::extensions::installed(&home, env!("CARGO_PKG_VERSION"))?;

    let _ = io::stdout().write_all(found.as_bytes());
    Ok(())
}

/// Writes the MCP servers the home configuration declares, or the one asked
/// for, and stops.
fn declared(action: &McpAction) -> Result<(), Fatal> {
    let home = Home::find(&|name| std::env::var_os(name))?;
    let said = match action {
        McpAction::List => crucible_app::mcp::list(&home)?,
        McpAction::Get { name } => crucible_app::mcp::get(&home, name)?,
    };
    let _ = io::stdout().write_all(said.as_bytes());
    Ok(())
}

/// Writes the sessions recorded for this directory, and stops.
///
/// What is read, and why nothing a session recorded can reach the list, is
/// [`crucible_app::sessions::list`]'s to say. Answered here rather than inside
/// [`run`] for the reason [`listed`] gives: no session is started, resumed or
/// appended to on the way.
///
/// A list that was made is written and the run succeeds, an incomplete one
/// included, since what kept it from being whole is part of it. Where none
/// could be made, `json` still writes one document, a failed one naming the
/// step that stopped and no path, and the run ends with the whole error on
/// standard error, as [`inspected`] does. The text escapes every word read
/// from a file itself, so it is written as it stands.
fn recalled(json: bool) -> Result<(), Fatal> {
    use crucible_app::sessions::{Unmade, failure};

    let listed = std::env::current_dir().map(|here| {
        Home::find(&|name| std::env::var_os(name))
            .map_err(AppError::from)
            .and_then(|home| crucible_app::sessions::list(&here, &home))
    });
    if !json {
        let listed = listed.map_err(Fatal::Here)??;
        let now = std::time::SystemTime::now();
        let said = listed.human(&|started| draw::when::ago(started, now));
        let _ = io::stdout().write_all(said.as_bytes());
        return Ok(());
    }

    let (written, ended) = match listed {
        Err(why) => (failure(Unmade::Here), Err(Fatal::Here(why))),
        Ok(Err(why)) => (failure(Unmade::Listing(&why)), Err(Fatal::App(why))),
        Ok(Ok(listed)) => match listed.json() {
            Ok(written) => (Ok(written), Ok(())),
            Err(unwritten) => (
                failure(Unmade::Unwritten(&unwritten)),
                Err(Fatal::Sessions(unwritten)),
            ),
        },
    };
    match written {
        Ok(written) => {
            let _ = io::stdout().write_all(&written);
            ended
        }
        // Only a failure's own document is left, and it is one sentence cut to
        // its bound, which is always written; this is the refusal said anyway.
        Err(unwritten) => ended.and(Err(Fatal::Sessions(unwritten))),
    }
}

/// Writes the confinement a command here would run under, and stops.
///
/// What the report is made of, why a backend's refusal is an answer rather
/// than a failure, and why nothing is started to make it, is
/// [`crucible_app::sandbox::inspection`]'s to say. Answered here rather than
/// inside [`run`], before anything is built, for the reason [`checked`] gives.
///
/// A report that was made is written and the run succeeds, whatever it says:
/// "no command could be run here" is the answer that was asked for. Where no
/// report could be made, `json` still writes one document, a failed one naming
/// the step that stopped, so a script reading standard output never finds it
/// empty; the run then ends with the whole error, file and all, on standard
/// error. A write that fails is dropped for the reason [`listed`] drops one.
/// The text names the directory asked about, which a checkout chose, and
/// [`crucible_app::sandbox::Observed::human`] writes it with every character
/// [`crucible_types::shown::escaped`] escapes as its escape, a line break among
/// them, so the report keeps only lines of its own; it is then written
/// [`visible`] as well, for any other word in it a terminal would act on.
fn inspected(json: bool) -> Result<(), Fatal> {
    use crucible_app::sandbox::{Unmade, failure};

    let observed = std::env::current_dir().map(|here| {
        Home::find(&|name| std::env::var_os(name))
            .map_err(AppError::from)
            .and_then(|home| crucible_app::sandbox::inspection(&here, &home))
    });
    if !json {
        let observed = observed.map_err(Fatal::Here)??;
        let _ = io::stdout().write_all(visible(&observed.human()).as_bytes());
        return Ok(());
    }

    let (written, ended) = match observed {
        Err(why) => (failure(Unmade::Here), Err(Fatal::Here(why))),
        Ok(Err(why)) => (failure(Unmade::Inspecting(&why)), Err(Fatal::App(why))),
        Ok(Ok(observed)) => match observed.json() {
            Ok(written) => (Ok(written), Ok(())),
            Err(unwritten) => (
                failure(Unmade::Unwritten(&unwritten)),
                Err(Fatal::Inspection(unwritten)),
            ),
        },
    };
    match written {
        Ok(written) => {
            let _ = io::stdout().write_all(&written);
            ended
        }
        // Only a failure's own document is left, and it is one sentence cut to
        // its bound, which is always written; this is the refusal said anyway.
        Err(unwritten) => ended.and(Err(Fatal::Inspection(unwritten))),
    }
}

/// What the terminal says its background is, where the answer would be used.
///
/// Asked only where a run is going to write colour at all. Colour off is not a
/// slower answer, it is no question: `Palette::resolve` takes `Depth::Off`, the
/// band resolves to nothing, and the reply is discarded — so asking first and
/// discarding after spends the patience out of a twenty-millisecond budget on a
/// value nobody reads. `NO_COLOR` and a redirected run are both that case, and
/// so is the startup probe, which runs with `NO_COLOR` against a pty nothing
/// answers on and would otherwise have paid the whole wait twenty times over.
fn asked(
    settings: &crucible_config::Settings,
    terminal: bool,
    from: &dyn Fn(&str) -> Option<String>,
) -> Option<(u8, u8, u8)> {
    style::writes_colour(settings.color(), terminal, from)
        .then(|| crucible_tui::asked(PATIENCE, from))
        .flatten()
}

/// What the `output` block said, gathered out of the settled layers.
///
/// Its own function because it is the one value in `run` that is only a list:
/// eight answers read out of one block, none of them decided here.
fn drawn(settings: &crucible_config::Settings) -> style::Output {
    style::Output {
        color: settings.color(),
        glyphs: settings.glyphs(),
        detail: settings.tool_detail(),
        theme: settings.theme(),
        syntax: settings.syntax_theme().map(str::to_owned),
        colours: settings.transcript_colours(),
        math: settings.math(),
        diagrams: settings.diagrams(),
    }
}

/// Which press the `input` block said sends a prompt.
///
/// The translation from what a document may say to what the editor understands,
/// and the only place the two spellings meet. Nothing said is Return sending,
/// which is what almost every terminal makes possible and every reader expects.
pub(crate) fn sends(said: Option<crucible_config::Sending>) -> crucible_tui::Sending {
    match said {
        Some(crucible_config::Sending::AltEnter) => crucible_tui::Sending::AltEnter,
        Some(crucible_config::Sending::Enter) | None => crucible_tui::Sending::Enter,
    }
}

/// Runs a session on the application's services, then shuts them down.
///
/// The session is [`running`], handed the registry of commands left running
/// by [`leaving_first`], which is what orders that registry's end before the
/// services'. A shutdown that ran out of time is a failed cleanup, said
/// whether or not the session failed first; where it did, the session's
/// failure is still the one the run ends with.
fn run(cli: &Cli) -> Result<(), Fatal> {
    let (ran, stopped) = leaving_first(Background::new, |services, leaving| {
        running(cli, services, leaving)
    });
    match (ran, stopped) {
        (ran, Ok(())) => ran,
        (Ok(()), Err(unstopped)) => Err(AppError::from(unstopped).into()),
        (Err(first), Err(unstopped)) => {
            let _ = fail(&AppError::from(unstopped).into());
            Err(first)
        }
    }
}

/// Runs `session` on the application's services with the registry of commands
/// left running that `registry` makes, then shuts the services down.
///
/// The registry is what ends every command left running, and it ends them by
/// being dropped. It is made here, inside the services' lifetime, and lent
/// rather than given, so this function holds it until the session has returned
/// and drops it before the services are shut down: a command it ends by
/// handing work to the runtime finds the runtime still running. What this
/// orders is the registry's own end. A clone the session kept past its return,
/// on a thread it left running, would outlive the shutdown, and this cannot
/// see one.
fn leaving_first<L, T>(
    registry: impl FnOnce() -> L,
    session: impl FnOnce(&Services, &L) -> T,
) -> (T, Result<(), Unfinished>) {
    crucible_app::services::serving(|services| {
        let leaving = registry();
        session(services, &leaving)
    })
}

/// Settles what pictures are drawn with, before raw mode and the first frame,
/// so what the terminal answers while the exchange waits, a first cursor
/// position too late to decide anything included, is read before any key is;
/// what it says later than every wait is left to the key reader, as
/// `crucible_tui::graphics` says. Only a terminal on both sides is asked, and
/// only where the configuration and the support table allow; what the input
/// was is kept, so `/settings` draws by the same rule.
fn settle_pictures<T: crucible_tui::Terminal>(
    terms: &converse::Terms,
    renderer: &mut Renderer<T>,
    settings: &Settings,
    from: &dyn Fn(&str) -> Option<String>,
) {
    terms
        .style
        .set(terms.style().reading_from(io::stdin().is_terminal()));
    let picturing_on = picturing(
        settings.images(),
        settings,
        renderer.is_terminal() && terms.style().input_terminal(),
        graphics::Passthrough::Unknown,
    );
    let platform = terms.style().platform();
    let passthrough = graphics::passthrough(from, platform, picturing_on);
    terms.style.set(terms.style().passing(passthrough));
    renderer.passes_through(passthrough);
    renderer.images(graphics::confirm(
        graphics::select(
            from,
            platform,
            graphics::Setting {
                passthrough,
                ..picturing_on
            },
        ),
        graphics::Deadline::STARTUP,
    ));
}

/// Builds everything, then hands over to the loop.
fn running(cli: &Cli, services: &Services, leaving: &Background) -> Result<(), Fatal> {
    let here = std::env::current_dir().map_err(Fatal::Here)?;
    let workspace = Workspace::open(here)?;
    let cancel = Cancel::new();

    // Made here rather than beside the tools that share it, because a third
    // thing holds one: `/clear` and `/resume` empty it when they leave the
    // session those files were read in.
    let ledger = Ledger::new();
    let revealed = Revealed::new();

    // And beside it for the same reason again: the tool that writes the plan is
    // one holder, the panel above the box is a second, and `/clear` is the
    // third.
    let plan = Plan::new();

    // The other end of the panel a model's questions stand in. One value shared
    // rather than copied, so a question put on the worker thread is one the
    // thread that draws meets on its next frame — the same bargain the plan and
    // the read record are made under.
    let putting = seen::Putting::new();
    let from = |name: &str| std::env::var(name).ok();

    // Where crucible keeps its own files, read from the environment here and
    // handed down as a path — no crate below this one asks where anything is.
    // Then the files themselves, once, before anything that could want them.
    let home = Home::find(&|name| std::env::var_os(name))?;
    startup::protected(&home)?;
    let settings = Settings::read(&home, workspace.root())?;

    // What was logged in with, read once and from the same directory. A store
    // that cannot be read comes back empty with a sentence rather than as an
    // error, and the sentence is drawn under the welcome: a file that is only
    // ever an alternative to an exported variable must not be what ends a run
    // that never needed it.
    //
    // A second credential for one provider, which only 0.43.3 writing after a
    // roll back leaves, is taken out after that read and said in the same
    // place.
    //
    // What the user's own file says yes to is read first: a credential taken
    // out, here or later, takes its route's yes with it, before the store is
    // written, and a yes this run took out must not come back.
    //
    // A credential that moves a provider's row in force, stored, taken out or
    // replaced, takes that provider's speed out of the same file first: what
    // fast costs was shown for the credential it was chosen under.
    let rows = crucible_app::providers::Rows::production();
    services.consent().keeps_in(crucible_config::user(&home));
    services
        .consent()
        .recorded(settings.content_accepted().into_iter().map(str::to_owned));
    let store = credential_store(&home, services.consent(), &rows, &settings);
    let (keys, trouble) = stored(&store, &rows, style::glyph_set(settings.glyphs()));
    let subscriptions = Subscriptions::production(services.renewals());

    // Widened after the files are read because the root is what found them:
    // `.crucible/config.json` is looked for in the directory crucible was
    // started in, so the workspace has to exist before it can be told what else
    // to reach. Once, here, and never again — nothing in a turn may widen it.
    let workspace = workspace.reaching(settings.extra_directories())?;

    // Flags, configuration and the usable credential set are read into one
    // answer before anything is drawn. Neither provider nor model is guessed:
    // a provider chosen without a credential is one whose refusal arrives after
    // the first prompt, and a model chosen without being asked for is one
    // vendor's name sent to whichever vendor the credential belongs to.
    let providers = providers()?;
    // What a provider is served on is read again, from the store as it is
    // then, once a credential taken out may have moved it: another may still
    // serve it, and the write that took it out may have failed. It and the
    // two the session is set up again through read the installed agents and
    // access the account writes during the run left out of one record, so none
    // takes a provider for an agent's once it reaches the provider directly,
    // or misses a route a connect wrote.
    let rewritten = crucible_app::access::Rewritten::new();
    services
        .consent()
        .resolves(crucible_app::providers::resolving(
            (settings.clone(), rewritten.clone()),
            subscriptions.clone(),
            &providers.snapshot(),
            std::sync::Arc::new(|name: &str| std::env::var(name).ok()),
            Store::in_home(home.path()).naming(rows.names()),
        ));
    let launch = launch(
        cli,
        &providers.snapshot(),
        startup::ProviderAuth {
            settings: &settings,
            from: &from,
            stored: &keys,
            subscriptions: &subscriptions,
        },
    )?;

    // Set before the session is started, because a session writes a file and
    // this does not: a failure here leaves the disk as it found it. The guard
    // restores the title on the way out of this function however it is left, so
    // a failure between here and the loop does not leave a tab named after a
    // process that is gone. A redirected run holds nothing, which is the guard
    // saying there was no tab to name.
    //
    // Reentrant on this thread, which is the only one that writes here: the
    // renderer holds the lock for its whole life, and the title borrows the
    // same handle to set a tab name and hand it back on the way out.
    let held = Title::set()?;

    // Where it draws is read here, once: a session cannot move between a
    // screen of its own and the terminal's buffer without leaving half of
    // itself in a scrollback the other does not keep.
    // What the session's check finds of math pictures, shared by the task
    // that makes them, the pictures kept under the toolchain it names, and
    // `/settings`.
    let math = math_engine::Outcome::default();
    let (mut renderer, kept) = screen(&settings, &home, &math);
    watch_size(&mut renderer);

    // The mode the files named, or the one that asks. `None` is "no layer
    // said", which is a different thing from a layer that said `ask` — but the
    // answer is the same, and the distinction is the command line's to use.
    // This is where a session starts and not what it stays at: the engine below
    // takes it, and from then on the engine is the only thing that holds it, so
    // the mode on screen cannot drift from the mode in force.
    let mode = settings.mode().unwrap_or_default();

    // Settled once, here, from the files and the terminal together. Nothing on
    // the render path may ask either of them again.
    let terms = Terms {
        style: Cell::new(Style::resolve(
            drawn(&settings),
            renderer.is_terminal(),
            // What the terminal says its own background is. Asked once, here,
            // because a palette is settled once and this is what it is settled
            // from — and asked with a short patience because this is the
            // startup path: an answer that arrives after the budget is worth
            // less than the budget is. A terminal that will not say leaves the
            // variable it set at launch, which says which way its ground goes
            // and not what colour it is; that is enough to pick a table and not
            // enough to blend a band off.
            asked(&settings, renderer.is_terminal(), &from),
            crucible_tui::ground::seeded(&from),
            &from,
        )),
        // What the files named, so `/theme` opens with each mark on the row
        // already in force rather than on the first one. `None` here would make
        // a reader who configured a theme look at a panel that says they have
        // not chosen.
        chosen: Cell::new(settings.theme()),
        // Which press sends. Asked rather than worked out: a terminal that
        // keeps Shift and Return for itself reports nothing this program could
        // have read, and the reader is the one who can see that happening.
        sending: Cell::new(sends(settings.sending())),
        // How long a running call waits before it stands over the working row.
        pinning: Cell::new(settings.pin_after()),
        commands: converse::command::builtins(&settings.sandbox().enablement())?,
        providers,
        math: math.clone(),
        reading: RefCell::new(settings.syntax_theme().map(str::to_owned)),
        settled: RefCell::default(),
        cancel: cancel.clone(),
        // The runtime the conversation was assembled on, which its turns run
        // on too.
        runtime: services.runtime().handle().map_err(AppError::from)?,
        // Installed here, on the way into a session, and not where the
        // command line is read: a run that prints help, a version or a listing
        // has nothing a signal could interrupt half-written.
        ending: ending::Ending::listening(renderer.is_terminal()),
        steer: crucible_runtime::Steer::new(),
        aside: crucible_runtime::Aside::new(),
        ledger: ledger.clone(),
        revealed: revealed.clone(),
        plan: plan.clone(),
        putting: putting.clone(),
        client: client::Client::new(),
        leaving: leaving.clone(),

        // Nothing is picked mid-turn at startup: the slot is empty until a
        // `/model` over a running turn fills it.
        pending_model: Cell::new(None),
        // And no mode is stepped to mid-turn: the slot is empty until a
        // shift+tab over a running turn fills it.
        pending_mode: Cell::new(None),
        pending_speed: Cell::new(None),
        settings: settings.clone(),
        choosing: crucible_config::user(&home),

        // What `/login` sets a session up with, answered the way this launch
        // answered it for itself — so a credential given at the prompt leaves
        // the session asking what the next run here would ask, rather than what
        // a second reading of the same files happened to say.
        serving: re_serving(
            (settings.clone(), rewritten.clone()),
            subscriptions.clone(),
            Box::new(|name| std::env::var(name).ok()),
            services.http().clone(),
            services.consent().clone(),
        ),
        // And the web sources a switch builds again, through the same files,
        // logins and environment, so a search names the model asked now.
        sourcing: re_sourcing(
            (settings.clone(), rewritten.clone()),
            subscriptions.clone(),
            Box::new(|name| std::env::var(name).ok()),
            services.http().clone(),
            services.consent().clone(),
        ),
        rewritten,
        environment: Box::new(|name| std::env::var(name).ok()),

        // The two `/resume` reads a directory of logs with. Both are settled
        // here for the same reason everything else in `Terms` is: the session
        // being picked up is one of this directory's, and which directory that
        // is was decided before the first prompt.
        // The same directory the keys above were read from.
        logins: store,
        // The account logins `/login` can start, the same registry the launch
        // resolved stored subscriptions through.
        subscriptions: subscriptions.clone(),
        consent: services.consent().clone(),
        sessions: home.sessions().to_owned(),
        workspace: workspace.clone(),
    };

    // After the background question, so the two exchanges never interleave on
    // the wire, and before raw mode and the first frame.
    settle_pictures(&terms, &mut renderer, &settings, &from);

    // Said once, now that the style is settled. It is what decides whether the
    // markers in the model's markdown are read or left where they are.
    renderer.wears(terms.style().palette());

    // And beside it, for the marker the reader above drops rather than reads:
    // a bullet and a quote bar are drawn out of the same set as every border
    // and mark on screen, so a font missing one is missing all of them.
    renderer.draws(terms.style().glyphs());

    // And which repository a number in the answer is counted against, so `#487`
    // is somewhere the reader can go rather than four characters to carry to a
    // browser by hand. Read here for the reason the branch is: it comes out of
    // a file in the checkout, the checkout does not change while the session
    // runs, and a session with no forge behind it simply draws what it drew
    // before.
    renderer.counts(counting::forge(workspace.root()));

    // And the checkout a link to a path is read against, so `src/main.rs:12` in
    // the answer opens the file rather than asking a terminal to open a word.
    // Read here for the reason the forge is, and beside it the one fact about
    // the terminal that decides how the line is spelled.
    renderer.reads_paths(Some(opening::files(
        workspace.root(),
        from("TERMINAL_EMULATOR").as_deref(),
    )));

    // And how far one notch of the wheel moves the transcript. Read here rather
    // than where the wheel is answered, because it is answered on the render
    // path and the render path opens no file — and because a wheel is hardware
    // whose notch means whatever its owner's system has been told it means,
    // which is a thing only its owner can say.
    renderer.rolls(settings.scroll_speed(&from)?.rows());

    // And whether the transcript keeps its last column for the scroll rail.
    // Read before anything is written into the transcript, so the first line
    // is already folded at the width it will stay at.
    renderer.rails(settings.scroll_rail());

    // What was worked on here before. This is on the startup path, which is
    // budgeted at twenty milliseconds, so it is bounded at both ends: the
    // component says how many rows it can use, and the scan reads names to
    // put a directory in time order and opens only the newest few files it
    // finds there. A directory nobody has worked in costs one read and draws
    // the heading with nothing under it.
    let sessions = crucible_session::recent(
        home.sessions(),
        crucible_session::Roots::These(&[workspace.root()]),
        crucible_session::Reach::FirstFrame,
        Welcome::WANTED,
    );

    // Off the disk, so no socket is opened on the path the first frame is
    // measured on. Nothing said is asking: a release check is the sort of thing
    // somebody turns off, and one that has to be turned *on* is one nobody has.
    let asking = settings.updates().unwrap_or_default().wanted();
    let update = asking
        .then(|| {
            services
                .release()
                .cached(home.path(), env!("CARGO_PKG_VERSION"))
        })
        .flatten();

    let opening = draw::opening(
        &mut renderer,
        &Opening {
            model: launch.model.as_deref(),
            unasked: launch.unasked,
            trouble: trouble.as_deref(),
            workspace: &workspace,
            sessions: &sessions,
            update: update.as_ref(),
        },
    )?;

    // What asking again costs is put off until the frame is on the screen: a
    // question asked before it opens a socket, and leaves a proxy's copy of the
    // request, ahead of the opening the reader is waiting for.
    //
    // Built here and armed there, because this is the last point at which the
    // services can be reached: they move into the run below, and what the
    // conversation is handed is the closure rather than the owner.
    let arming = arm(
        asking,
        services,
        home.path(),
        crucible_app::catalog_fetch::Source::published(&from),
    )?;

    // The generation the launch above read its provider out of, taken once so
    // the arm that was resolved and the model record its limits come from are
    // the same generation. A registration committed after this point is for the
    // next reader to see, not for a runner already built.
    let catalogue = terms.providers.snapshot();
    // Settled by the same rule that decides whether keys are read as they are
    // pressed: a screen with its input from a pipe has nobody to answer on it.
    let keyed = crucible_tui::keyed();
    let (conversation, sandbox) = assemble_sharing(&Startup {
        questions: dock_questions(keyed),
        services,
        leaving,
        providers: &catalogue,
        provider: launch.serving,
        unasked: launch.unasked,
        model: launch.model.as_deref(),
        effort: launch.effort,
        resuming: resuming(cli)?,
        mode,
        settings: &settings,
        sessions: home.sessions(),
        state: &crucible_app::catalog_fetch::state_in(home.path()),
        workspace: &workspace,
        ledger: &ledger,
        revealed: &revealed,
        plan: &plan,
        asking: std::sync::Arc::new(putting.clone()),
        hosting: &cli.with_mcp,
        terminal: keyed,
        from: &from,
        stored: &keys,
        subscriptions: &subscriptions,
    })?;
    let conversation = conversation.remembering_caches_in(home.path());
    // Display formulas are made into pictures on the sandbox service the
    // conversation's commands run on, by a task on its runtime, and handed
    // back to the renderer as it rests; one a session put back is read from
    // the picture cache by the same task, and never made.
    renderer.makes_formulas(Box::new(math_engine::MathEngine::reading(
        &terms.runtime,
        math_engine::checking(sandbox),
        math,
        pictures::kept_formulas(kept),
    )));
    let outcome = converse::converse(
        conversation,
        &mut renderer,
        &terms,
        converse::First {
            card: &opening,
            arming,
        },
        &mut io::stdin().lock(),
    );

    drop(held);

    // After every guard the loop was holding has been given back, the screen
    // among them. What this writes goes to the reader's own scrollback rather
    // than to the one the session ran on, which is the only reason it says
    // anything worth keeping.
    draw::parting(&mut renderer, &outcome?, terms.style())?;

    Ok(())
}

/// Where the model's questions asked without waiting are held for the dock
/// over the box, which reads them back through the conversation.
///
/// Nothing unless the session is a terminal at both ends: with no keys there
/// is no dock to answer from, and a run given no registry and nobody at the
/// keys is not offered the tool for asking at all.
fn dock_questions(keyed: bool) -> Option<crucible_app::client::Questions> {
    keyed.then(crucible_app::client::Questions::new)
}

/// What is asked again once the first frame is on the screen, or nothing where
/// nothing is asking.
///
/// The release check and the catalog fetch beside it are armed together, so
/// neither is armed where the other is not: a setting that stops one stops the
/// other, and a closure that is never returned is a socket never opened. The
/// owners the closure holds are the ones the shutdown joins them through,
/// because a clone shares the one task slot, the one client and the one
/// cancellation.
///
/// # Errors
///
/// [`AppError`] where the runtime they would run on could not be started.
fn arm(
    asking: bool,
    services: &Services,
    home: &Path,
    catalog: crucible_app::catalog_fetch::Source,
) -> Result<Option<Box<dyn FnOnce()>>, AppError> {
    if !asking {
        return Ok(None);
    }
    let runtime = services.runtime().handle().map_err(AppError::from)?;
    let release = services.release().clone();
    let release_home = home.to_owned();
    let fetching = services.catalog().clone();
    let state = crucible_app::catalog_fetch::state_in(home);
    Ok(Some(Box::new(move || {
        release.runs_on(runtime.clone());
        release.refresh(&release_home);
        fetching.runs_on(runtime);
        fetching.refresh(&state, catalog);
    })))
}

/// What the launch resolved, before anything was drawn.
struct Launch {
    serving: Option<Served>,
    model: Option<Box<str>>,
    effort: Option<Effort>,
    unasked: &'static str,
}

/// Reads the flags, the files and the usable credential set into one answer.
fn launch(
    cli: &Cli,
    providers: &Providers,
    auth: startup::ProviderAuth<'_>,
) -> Result<Launch, Fatal> {
    let choice = match cli.model.as_deref() {
        Some(named) => Choice::parse(named).ok_or(Fatal::Providerless)?,
        None => Choice::default(),
    };
    let serving = match &choice.provider {
        Some(named) => Some(served(providers, named)?),
        None => chosen(providers, auth)?,
    };
    Ok(Launch {
        model: wanted(&choice, auth.settings, serving),
        effort: thinking(cli.effort, auth.settings, serving),
        unasked: unasked(
            serving.map(|one| one.name),
            available(providers, auth).next().is_some(),
        ),
        serving,
    })
}

/// Which model to ask for, once the command line and the files have both spoken.
///
/// The flag, then the configuration for the provider this is going to, then
/// nothing. `--model openai/` naming a provider and no model is what makes the
/// middle rung reachable: without it every way of choosing a provider names a
/// model in the same breath, and `providers.openai.model` could never be the
/// answer to anything.
///
/// There is no bottom rung, and that is the point. A name written into this
/// build would be asked for on behalf of somebody who never chose it, and it
/// would be asked of whichever provider the key belongs to. The default a
/// login takes reaches here as the configuration's: the login names the
/// provider it is for, and writes the model down.
///
/// A key written into a file and left empty is a file that said nothing, not a
/// request for a model called nothing. Sent as it stands it would reach a
/// vendor as a name with no characters in it.
fn wanted(choice: &Choice, settings: &Settings, serving: Option<Served>) -> Option<Box<str>> {
    if let Some(named) = choice.model.clone() {
        return Some(named);
    }

    let configured = settings.model(serving?.name)?.trim();

    (!configured.is_empty()).then(|| configured.into())
}

/// How hard to think, once the command line and the files have both spoken.
///
/// The flag, then `providers.<name>.effort` for the provider this run is going
/// to, then nothing — the rungs `--model` is resolved down, and the bottom one
/// is missing for the same reason. A run nobody said anything to about effort
/// is one the vendor's own default applies to, and that default is per model:
/// answering `high` here on everybody's behalf would send the field to a model
/// that does not take it, and turn a session nobody configured into a refusal.
///
/// A provider with no key set is a run with no provider, and a file that chose
/// a rung for one it is not going to is a file that said nothing about this
/// run — the same reading `--model openai/` gets.
fn thinking(asked: Option<Effort>, settings: &Settings, serving: Option<Served>) -> Option<Effort> {
    asked.or_else(|| settings.effort(serving?.name))
}

/// Has the renderer ask the window its size only after the operating system
/// says it changed.
///
/// On Unix that word is `SIGWINCH`, whose handler raises a flag and does
/// nothing else, and a frame lowers the flag when it asks. A platform that
/// sends no such signal, or a handler that could not be installed, leaves the
/// renderer as it was: the native region asks on every frame, and the full
/// screen learns of a resize from the press that reports it.
#[cfg(unix)]
fn watch_size<T: crucible_tui::Terminal>(renderer: &mut Renderer<T>) {
    let resizes = crucible_tui::ResizeFlag::default();
    if signal_hook::flag::register(signal_hook::consts::SIGWINCH, resizes.raised_by()).is_ok() {
        renderer.watches_size(resizes);
    }
}

/// Nothing to watch where no signal says a window changed size.
#[cfg(not(unix))]
fn watch_size<T: crucible_tui::Terminal>(_renderer: &mut Renderer<T>) {}

/// The renderer a session is read on, drawing where `output.screen` names.
///
/// It is handed the drawers a fence of an answer is drawn by, since a renderer
/// names none of them, what draws a diagram's picture to pixels for a terminal
/// that confirmed it can show one, and how `output.math` asks math to be drawn
/// and `output.diagrams` a diagram, which `/settings` changes at once.
/// Answers the picture cache too, from which a formula a session put back is
/// read under the toolchain `math` names.
fn screen(
    settings: &Settings,
    home: &Home,
    math: &math_engine::Outcome,
) -> (Renderer<SystemTerminal>, picture_cache::Cache) {
    let cache = picture_cache::Cache::open(home.path());
    let renderer = furnished(
        SystemTerminal::stdout(),
        settings,
        kept_pictures(cache.clone(), math),
    );
    (renderer, cache)
}

/// A session's renderer on `terminal`, furnished as [`screen`] says, its
/// pictures drawn by `pictures`.
fn furnished<T: crucible_tui::Terminal>(
    terminal: T,
    settings: &Settings,
    pictures: Box<dyn crucible_tui::graphics::Pictures>,
) -> Renderer<T> {
    let mut renderer = Renderer::drawing(terminal, drawn_on(settings.screen()));
    renderer.drawers(draw::drawers());
    renderer.pictures(pictures);
    renderer.math(math_drawn(settings.math()));
    renderer.diagrams(diagrams_drawn(settings.diagrams()));
    renderer
}

/// The session's pictures, each new one handed to the one thread that writes
/// `cache`, which trims it before its first write, and read back from that
/// cache while a session put back is drawn, a formula's under the toolchain
/// `math` names. A thread that cannot be started leaves the cache out, since
/// nothing is drawn from it that could not be drawn again.
fn kept_pictures(
    cache: picture_cache::Cache,
    math: &math_engine::Outcome,
) -> Box<dyn crucible_tui::graphics::Pictures> {
    let (queue, writer) = picture_cache::writing(cache.clone());
    let started = std::thread::Builder::new()
        .name("picture-cache".to_owned())
        .spawn(move || writer.run());
    match started {
        Ok(_) => Box::new(pictures::Caching::new(cache, queue, math.clone())),
        Err(_) => Box::new(pictures::Raster),
    }
}

/// Where the renderer draws, for the screen the configuration names.
///
/// Written out case by case so a third screen in the configuration is a
/// decision here rather than a default.
pub(crate) fn drawn_on(screen: crucible_config::ScreenMode) -> crucible_tui::ScreenMode {
    match screen {
        crucible_config::ScreenMode::Fullscreen => crucible_tui::ScreenMode::Fullscreen,
        crucible_config::ScreenMode::Native => crucible_tui::ScreenMode::Native,
    }
}

/// What `output.math` asks math in an answer to be drawn as, written out case
/// by case so a way added to the configuration is a decision here. An image
/// is asked for as one; the renderer draws text until one can be shown.
pub(crate) const fn math_drawn(math: crucible_config::MathDrawing) -> crucible_tui::drawing::Mode {
    use crucible_config::MathDrawing;
    use crucible_tui::drawing::Mode;
    match math {
        MathDrawing::Written => Mode::Written,
        MathDrawing::Text => Mode::Text,
        MathDrawing::Image => Mode::Image,
    }
}

/// What `output.diagrams` asks a diagram in an answer to be drawn as, written
/// out case by case for the reason [`math_drawn`] is.
pub(crate) const fn diagrams_drawn(
    diagrams: crucible_config::DiagramDrawing,
) -> crucible_tui::drawing::Mode {
    use crucible_config::DiagramDrawing;
    use crucible_tui::drawing::Mode;
    match diagrams {
        DiagramDrawing::Written => Mode::Written,
        DiagramDrawing::Text => Mode::Text,
        DiagramDrawing::Image => Mode::Image,
    }
}

/// What `output.images` asks pictures to be drawn with, written out case by
/// case so a protocol added to the configuration is a decision here.
pub(crate) const fn pictures_wanted(images: crucible_config::ImageOutput) -> graphics::Wanted {
    use crucible_config::ImageOutput;
    match images {
        ImageOutput::Auto => graphics::Wanted::Auto,
        ImageOutput::Kitty => graphics::Wanted::Forced(graphics::Protocol::Kitty),
        ImageOutput::Iterm2 => graphics::Wanted::Forced(graphics::Protocol::Iterm2),
        ImageOutput::Sixel => graphics::Wanted::Forced(graphics::Protocol::Sixel),
        ImageOutput::Off => graphics::Wanted::Off,
    }
}

/// What a session reading `settings` would draw pictures with, asking for
/// `images`: on a terminal or not, and with what tmux said.
pub(crate) fn picturing(
    images: crucible_config::ImageOutput,
    settings: &Settings,
    terminal: bool,
    passthrough: graphics::Passthrough,
) -> graphics::Setting {
    graphics::Setting {
        images: pictures_wanted(images),
        screen: drawn_on(settings.screen()),
        colour: settings.color() != Some(crucible_config::Color::Never),
        terminal,
        passthrough,
    }
}

/// Which earlier session the command line asked for, parsed at the boundary.
///
/// An identifier that does not parse names no session anywhere, so it gets the
/// same sentence an unknown one does rather than a parser's complaint: either
/// way, nothing recorded here answers to it.
fn resuming(cli: &Cli) -> Result<startup::Resuming, Fatal> {
    use std::str::FromStr as _;

    match &cli.resume {
        Some(text) => SessionId::from_str(text)
            .map(startup::Resuming::Exact)
            .map_err(|_| AppError::NoSession(text.as_str().into()).into()),
        None if cli.r#continue => Ok(startup::Resuming::Newest),
        None => Ok(startup::Resuming::No),
    }
}

/// Writes a fatal error where the user will see it.
///
/// Straight to standard error rather than through the renderer: the renderer is
/// one of the things that can fail here, and by this point there is no live
/// region left to protect. It is written as [`failing`] says it.
fn fail(problem: &Fatal) -> ExitCode {
    let _ = io::stderr().write_all(failing(&problem.to_string()).as_bytes());
    ExitCode::FAILURE
}

/// `text` as it may reach a terminal outside the renderer: every control
/// character but a line break, the line and paragraph separators, and every
/// Unicode format character but the zero-width joiner and non-joiner, written
/// as its escape, `\u{1b}` for ESC, `\u{2028}` for a line separator and
/// `\u{202e}` for a right-to-left override.
///
/// A terminal acts on ESC, BEL and the C1 controls rather than drawing them,
/// so a name that carries one could retitle the window or clear the screen
/// instead of being read; an override reorders what is drawn after it, and
/// some terminals and viewers end a line at either separator. Escaped, it is
/// still the name, and the person who sees it can tell which directory or key
/// it was; [`crucible_types::shown`] owns the escape. A line break is kept
/// because the reports and prompts written this way run over lines of their
/// own, so a break in a value one quotes is the quoting owner's to escape, as
/// the configuration check and `auth status` reports and the sign-in prompt
/// do. A failure [`fail`] reports is one line, and is written [`failing`]
/// instead.
fn visible(text: &str) -> String {
    text.split('\n')
        .map(crucible_types::shown::escaped)
        .collect::<Vec<_>>()
        .join("\n")
}

/// What a start reads its credentials from `home` as, and the one sentence
/// to say about the store under the welcome, where there is one.
///
/// The store is told the names `rows` write credentials under, so a
/// credential given on a row the bare provider name does not stand for is
/// found; and a second credential for one provider is taken out.
fn stored(
    store: &Store,
    rows: &crucible_app::providers::Rows,
    glyphs: crucible_tui::Glyphs,
) -> (crucible_auth::StoredCredentials, Option<String>) {
    // Read first: that read tightens a store left readable by others and says
    // so, and the settle after it finds the file private.
    let keys = store.read();
    let read = keys.trouble().map(str::to_owned);
    let settled = startup::settle(store, rows, glyphs.dot());
    // A credential taken out is no longer one to serve.
    let keys = if settled.is_some() {
        store.read()
    } else {
        keys
    };
    let trouble = match (settled, read) {
        (Some(settled), Some(read)) => Some(format!("{settled}; {read}")),
        (settled, read) => settled.or(read),
    };
    (keys, trouble)
}

/// The credential store a run writes through: a write that takes a credential
/// out takes its route's yes out of the user's own file first, and a write that
/// moves the credential a provider holds takes that provider's speed out of it.
fn credential_store(
    home: &Home,
    consent: &crucible_app::content_use::Consent,
    rows: &crucible_app::providers::Rows,
    settings: &Settings,
) -> Store {
    Store::in_home(home.path())
        .naming(rows.names())
        .letting_go(content_use::letting_go(
            consent,
            crucible_config::user(home),
            rows.clone(),
            settings,
        ))
        .moving(crucible_app::speed::moving(crucible_config::user(home)))
}

#[cfg(test)]
mod tests;
