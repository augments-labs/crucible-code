//! What a turn can reach while it runs.
//!
//! A turn is a task on the application's runtime, and whoever waits for one
//! does so from outside it. Two things must then never happen inside the
//! turn, and neither is something the compiler refuses:
//!
//! - **A `block_on`.** Tokio refuses one inside a task by panicking, so one
//!   reached from inside a turn would end it on a panic rather than on its
//!   own ending.
//! - **A future polled by hand.** A poll written out with a waker of its own
//!   either holds the worker the turn runs on until it is answered, or gives
//!   up on a step that was not ready at once. Every caller awaits what it is
//!   handed instead.
//!
//! Both are kept out by what the shipped sources say, and these read them:
//! every Rust file shipped under `crates/` and under the command line's own
//! `src/`, which a terminal turn reaches too, through the permission prompt and
//! the event relay. A file under a directory named `tests`, or named `tests.rs`
//! or ending in `_tests.rs`, is not shipped, and neither is a file listed in
//! [`TEST_ONLY`]. Every line of a shipped file is read, its own `#[cfg(test)]`
//! module included: a `block_on` or a hand poll such a module holds is allowed
//! by its exact line and how many times the file may hold it, in
//! [`BLOCK_ON_ALLOWED`] and [`BY_HAND_ALLOWED`], rather than told apart from
//! shipped code by a reading of the source, which can only err by hiding one.
//!
//! What is looked for is the name itself: a `block_on` is a method or a
//! function named that, and a hand poll is seen by the waker or the context it
//! builds. On stable Rust a poll made outside an async context needs a
//! `Context`, and `Context::from_waker` is the only stable way to build one, so
//! that spelling is looked for, and so are the waker constructions
//! `Waker::noop`, `noop_waker`, `Waker::from` and `RawWaker`. `Context` reached
//! through an alias, and a context an enclosing `poll` hands in, build nothing
//! this can see. A glob import from Tokio, from `futures` or from
//! `crucible_runtime` is refused outright as well, since it is the one spelling
//! that brings a `block_on` in without writing it where it is imported.

#![allow(clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};

/// The files under a shipped `src/` that only a test build compiles: the
/// command line's test doubles and sample data, each declared `#[cfg(test)]`
/// where it is named.
const TEST_ONLY: &[&str] = &["src/cli/fake.rs", "src/cli/sample.rs"];

/// The workspace this crate is a member of.
fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// Every shipped Rust file under `crates/` and under the root `src/`, as a
/// path relative to the workspace with `/` between its parts, beside its
/// text.
fn shipped() -> Vec<(String, String)> {
    let root = workspace();
    let mut found = Vec::new();
    let mut pending = vec![root.join("crates"), root.join("src")];
    while let Some(directory) = pending.pop() {
        let mut entries: Vec<PathBuf> = fs::read_dir(&directory)
            .unwrap_or_else(|problem| panic!("{} unreadable: {problem}", directory.display()))
            .map(|entry| entry.expect("a directory entry").path())
            .collect();
        entries.sort();
        for path in entries {
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or_default()
                .to_owned();
            if path.is_dir() {
                if name != "tests" && name != "target" {
                    pending.push(path);
                }
            } else if path.extension().is_some_and(|extension| extension == "rs")
                && name != "tests.rs"
                && !name.ends_with("_tests.rs")
                && path.strip_prefix(&root).is_ok_and(|relative| {
                    relative.components().any(|part| part.as_os_str() == "src")
                })
            {
                let relative = path
                    .strip_prefix(&root)
                    .expect("a path under the workspace")
                    .components()
                    .map(|part| part.as_os_str().to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join("/");
                let text = fs::read_to_string(&path)
                    .unwrap_or_else(|problem| panic!("{relative} unreadable: {problem}"));
                if !TEST_ONLY.contains(&relative.as_str()) {
                    found.push((relative, text));
                }
            }
        }
    }
    assert!(
        found.len() > 100,
        "only {} shipped files were found, so the walk missed the tree",
        found.len()
    );
    for reached in ["src/cli/seen.rs", "crates/crucible-runner/src/runner.rs"] {
        assert!(
            found.iter().any(|(path, _)| path == reached),
            "{reached} was not walked, so the walk missed a file a turn reaches"
        );
    }
    for skipped in TEST_ONLY {
        assert!(
            root.join(skipped).is_file(),
            "{skipped} is listed as test-only and is gone, so the list is stale"
        );
        assert!(
            declared_for_tests(&root, skipped),
            "{skipped} is listed as test-only, and the `mod` that brings it in is not under \
             `#[cfg(test)]`, so it ships and has to be walked"
        );
    }
    found
}

/// Whether the file at `path`, `src/…/name.rs`, is brought in by a `mod name;`
/// in its parent module's file whose line above is `#[cfg(test)]`, so only a
/// test build compiles it.
fn declared_for_tests(root: &Path, path: &str) -> bool {
    let file = Path::new(path);
    let (Some(name), Some(directory)) = (
        file.file_stem().and_then(|stem| stem.to_str()),
        file.parent(),
    ) else {
        return false;
    };
    let parents = [
        directory.with_extension("rs"),
        directory.join("mod.rs"),
        directory.join("main.rs"),
        directory.join("lib.rs"),
    ];
    let declaration = ["mod ", name, ";"].concat();
    parents.iter().any(|parent| {
        let Ok(text) = fs::read_to_string(root.join(parent)) else {
            return false;
        };
        let lines: Vec<&str> = text.lines().map(str::trim).collect();
        lines.iter().enumerate().any(|(at, line)| {
            line.strip_prefix("pub(crate) ").unwrap_or(line) == declaration
                && at
                    .checked_sub(1)
                    .and_then(|above| lines.get(above))
                    .is_some_and(|above| *above == "#[cfg(test)]")
        })
    })
}

/// The lines of `text` that are code, a line whose first characters are `//`
/// left out.
fn code(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.starts_with("//"))
}

/// Whether `line` names `word` as a whole identifier.
fn names(line: &str, word: &str) -> bool {
    let identifier = |c: char| c.is_ascii_alphanumeric() || c == '_';
    line.match_indices(word).any(|(at, _)| {
        !line[..at].chars().next_back().is_some_and(identifier)
            && !line[at + word.len()..]
                .chars()
                .next()
                .is_some_and(identifier)
    })
}

#[test]
fn nothing_shipped_glob_imports_what_a_turn_could_wait_through() {
    let mut found: Vec<(String, String)> = Vec::new();
    for (path, text) in shipped() {
        // A `use` read whole, however many lines it spans, up to its `;`.
        let mut statement = String::new();
        for line in code(&text) {
            if statement.is_empty() && !line.split_whitespace().take(2).any(|word| word == "use") {
                continue;
            }
            statement.push_str(line);
            if !line.ends_with(';') {
                continue;
            }
            let from = ["tokio", "futures", "crucible_runtime"]
                .iter()
                .any(|root| names(&statement, root));
            if from && statement.contains('*') {
                found.push((path.clone(), std::mem::take(&mut statement)));
            }
            statement.clear();
        }
    }
    assert!(
        found.is_empty(),
        "a shipped file glob-imports from Tokio, `futures` or `crucible_runtime`, which could \
         bring a `block_on` in unnamed: {found:#?}"
    );
}

/// Every line mentioning `block_on` a shipped file may hold, trimmed, with how
/// many times that file may hold it, and none of them is reached by a turn: the
/// runtime owner's documentation of why it is built multi-thread; the seven
/// waits made from outside every turn, which are startup writing what a session
/// picked up owes before any turn exists, the drawing thread answering a
/// command, polling an account operation between the questions it stops on,
/// taking back what a plan answered, asking the backend the sandbox panel shows
/// and joining a turn that has ended, and the agents door `/login` carries a
/// move out at, waited for on a thread the drawing thread spawns and joins; the
/// two waits of `crucible update`, a command that runs before any conversation
/// exists and starts none; the one of the `crucible agents` subcommands that
/// ask the agents door, the one in `installing`'s download, which no command
/// reaches now, and the one of `crucible agents probe`, which are such commands
/// too; the runner's test
/// helper that drives a turn to its end on a runtime of the test's own; the two
/// performance probes waiting, on their own main thread, for each call they
/// time on a runtime of the probe's own, and the TeX probe waiting there for
/// the math check and each formula it times; the math engine's run thread,
/// one of the engine's own that no turn and no runtime worker runs on, driving
/// a run's sandbox futures, with the module documentation that says so; and
/// the lines inside the `#[cfg(test)]
/// mod tests` of the sandbox's redaction and of the worker-task check, which
/// only a test build compiles. The count makes the same line written once more
/// in that file, wherever, one too many.
const BLOCK_ON_ALLOWED: &[(&str, &str, usize)] = &[
    (
        "crates/crucible-app/src/runtime.rs",
        "//! `Handle::block_on`.",
        1,
    ),
    (
        "crates/crucible-app/src/runtime.rs",
        "//! `Runtime::block_on` can drive the IO and timer drivers and",
        1,
    ),
    (
        "crates/crucible-app/src/runtime.rs",
        "//! `Handle::block_on` cannot, so anything relying on IO or timers does not work",
        1,
    ),
    (
        "crates/crucible-app/src/runtime.rs",
        "//! unless another thread is inside `Runtime::block_on` on the same runtime. A",
        1,
    ),
    (
        "crates/crucible-app/src/runtime.rs",
        "//! `Runtime::block_on`, and leave every future a caller waits on unwoken by the",
        1,
    ),
    // Startup, on a thread of its own before the conversation is handed out.
    (
        "crates/crucible-app/src/startup.rs",
        "runtime.block_on(conversation.clearings_recorded());",
        1,
    ),
    // The drawing thread, answering a command, taking back what a plan asked
    // between turns answered (waited for only where no key is read; a reader
    // of keys takes it once it has come, or gives it up at a key), asking the
    // backend the sandbox panel shows, and joining a turn that ended; an
    // account operation, polled between the questions it stops on, each
    // drawn and answered here while it waits; and the agents door `/login`
    // carries a move out at, run on a thread the drawing thread spawns and
    // joins while it stands the panel over the door.
    (
        "src/cli/client.rs",
        "let performed = self.runtime.block_on(perform(conversation, request, &desk));",
        1,
    ),
    (
        "src/cli/client.rs",
        "let step = self.runtime.block_on(std::future::poll_fn(|context| {",
        1,
    ),
    (
        "src/cli/client.rs",
        "let performed = match self.runtime.block_on(&mut out.answer) {",
        1,
    ),
    (
        "src/cli/client.rs",
        "runtime.block_on(door::run(request, &lent, front, watching))",
        1,
    ),
    (
        "src/cli/converse/command/sandbox.rs",
        "let status = match terms.runtime.block_on(LocalSandbox::new().probe()) {",
        1,
    ),
    (
        "src/cli/converse.rs",
        "let (conversation, did) = terms.runtime.block_on(working).map_err(|_| Fatal::Lost)?;",
        1,
    ),
    // `crucible update`, which a command line reaches before any conversation
    // exists and which starts none: asking which release is newest, and
    // downloading its checksums and its archive.
    (
        "crates/crucible-update/src/command.rs",
        ".block_on(asked_at(http, &source.latest(), &Cancel::new()))",
        1,
    ),
    (
        "crates/crucible-update/src/command/apply.rs",
        "runtime.block_on(download(http, source, url, into, ceiling))?;",
        1,
    ),
    // The `crucible agents` subcommands that ask the agents door, which a
    // command line reaches before any conversation exists and which start
    // none: waiting for the door to carry the one command out, and, for
    // `crucible agents try`, to find the program it is asked to try. The
    // site waits for a future `Desk::waited` is handed, and its two callers
    // hand it only `crucible_app::client::agents` door calls: `Desk::asked`
    // `door::run`, and `Desk::tried` `door::own_program` then `door::run`.
    (
        "src/cli/agents.rs",
        "self.runtime.block_on(work(&mut front, watching))",
        1,
    ),
    // `installing`'s download of a release, which `crucible agents install`
    // reached before it asked the agents door, and which no command reaches
    // now.
    (
        "crates/crucible-app/src/installing.rs",
        ".block_on(async { timeout(DOWNLOAD_LIFETIME, fetched(http, pin, file, progress)).await });",
        1,
    ),
    // `crucible agents probe`, a command of the same kind: it starts an agent's
    // program once and waits for its answer to `initialize`.
    (
        "crates/crucible-app/src/probing.rs",
        "runtime.block_on(initialized(",
        1,
    ),
    ("crates/crucible-runner/src/fake.rs", ".block_on(self)", 1),
    // The probes' `Driver::answer`, which their `main` reaches and no turn
    // does: a probe is a program of its own, not a part of crucible.
    ("src/bin/bench-grep.rs", "self.runtime.block_on(future)", 1),
    ("src/bin/bench-tools.rs", "self.runtime.block_on(future)", 1),
    // The TeX probe's `main`, the same: it waits for the math check and for
    // each formula it times, on a runtime of the probe's own.
    (
        "src/bin/bench-tex-slab.rs",
        ".block_on(available(service, COMMAND_TIME))",
        1,
    ),
    ("src/bin/bench-tex-slab.rs", ".block_on(task)", 1),
    // The math engine's run thread, which `math::spawned` starts with
    // `std::thread::Builder` for each run and joins or leaves late: it is
    // never a runtime worker or blocking thread and no turn runs on it, so
    // `Handle::block_on` there parks only that thread. The documentation line
    // is the module's own account of it.
    (
        "crates/crucible-app/src/math.rs",
        "//! runtime handle's `block_on`; neither a runtime worker nor a blocking thread",
        1,
    ),
    (
        "crates/crucible-app/src/math.rs",
        "handle.block_on(async move {",
        1,
    ),
    // Inside `crates/crucible-sandbox-local/src/redaction.rs`'s
    // `#[cfg(test)] mod tests`: the test helper that reads a protected output
    // to its end on a runtime of its own.
    (
        "crates/crucible-sandbox-local/src/redaction.rs",
        "runtime().block_on(async {",
        1,
    ),
    // Inside `crates/crucible-runtime/src/worker.rs`'s `#[cfg(test)] mod
    // tests`: the test that drives the check on the thread that merely
    // entered a runtime without being spawned onto it, and the two tests
    // (current-thread and multi-thread) that drive it on a spawned task,
    // whose bodies are the same line.
    (
        "crates/crucible-runtime/src/worker.rs",
        "let seen = runtime.block_on(async { not_worker() });",
        1,
    ),
    (
        "crates/crucible-runtime/src/worker.rs",
        "let seen = runtime.block_on(async { tokio::spawn(async { not_worker() }).await.unwrap() });",
        2,
    ),
];

/// The lines of the shipped files that `matches`, trimmed, held against
/// `allowed`: none may be there that the list does not name, none the list
/// names may be gone, and each must be there exactly as many times as the list
/// allows. `what` says what was looked for.
fn held_to(allowed: &[(&str, &str, usize)], what: &str, matches: impl Fn(&str) -> bool) {
    let mut found: Vec<(String, String)> = Vec::new();
    for (path, text) in shipped() {
        for line in text.lines() {
            if matches(line) {
                found.push((path.clone(), line.trim().to_owned()));
            }
        }
    }

    let unexpected: Vec<&(String, String)> = found
        .iter()
        .filter(|(path, line)| {
            !allowed
                .iter()
                .any(|(allowed, said, _)| allowed == path && said == line)
        })
        .collect();
    assert!(
        unexpected.is_empty(),
        "a shipped file names {what} where nothing may: {unexpected:#?}"
    );
    let counted = |allowed: &str, said: &str| {
        found
            .iter()
            .filter(|(path, line)| path == allowed && line == said)
            .count()
    };
    let stale: Vec<&(&str, &str, usize)> = allowed
        .iter()
        .filter(|(allowed, said, _)| counted(allowed, said) == 0)
        .collect();
    assert!(
        stale.is_empty(),
        "an allowed mention of {what} is no longer there, so the list is stale: {stale:#?}"
    );
    let multiplied: Vec<(&str, &str, usize, usize)> = allowed
        .iter()
        .filter_map(|(allowed, said, times)| {
            let now = counted(allowed, said);
            (now != *times).then_some((*allowed, *said, *times, now))
        })
        .collect();
    assert!(
        multiplied.is_empty(),
        "an allowed mention of {what} is not there the number of times the list allows, so \
         a shipped line may be hiding behind a test's (path, line, allowed, found): {multiplied:#?}"
    );
}

#[test]
fn nothing_a_turn_reaches_calls_block_on() {
    held_to(BLOCK_ON_ALLOWED, "`block_on`", |line| {
        line.contains("block_on")
    });
}

/// The spellings a hand poll builds its waker or its context with.
const BY_HAND: &[&str] = &[
    "Waker::noop",
    "noop_waker",
    "Waker::from",
    "RawWaker",
    "Context::from_waker",
];

/// Every hand poll a shipped file may hold, trimmed, with how many times that
/// file may hold it: `answered!`'s one poll, which only the `proof` feature
/// compiles, for a test driving a fake service. The count makes the same line
/// written once more in that file, wherever, one too many.
const BY_HAND_ALLOWED: &[(&str, &str, usize)] = &[(
    "crates/crucible-runtime/src/future.rs",
    ".poll(&mut Context::from_waker(Waker::noop()))",
    1,
)];

#[test]
fn nothing_shipped_polls_a_future_by_hand() {
    held_to(BY_HAND_ALLOWED, "a hand poll", |line| {
        !line.trim().starts_with("//") && BY_HAND.iter().any(|spelling| names(line, spelling))
    });
}
