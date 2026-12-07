# Contributing

Thanks for helping improve Crucible. Participation is covered by the
[Code of Conduct](CODE_OF_CONDUCT.md); report security issues through
[SECURITY.md](SECURITY.md), never a public issue.

## Set up

The Rust version and components are pinned in `rust-toolchain.toml`, so rustup
installs them on first use.

```bash
git clone https://github.com/augments-labs/crucible-code
cd crucible-code
cargo build
cargo run -- --help
```

The gate runs the tests through [cargo-nextest](https://nexte.st), which runs
each test in a process of its own and many at once: at most one per processor
for the tests that keep a processor busy, and several per processor beside them
for the tests that mostly wait. Install the version CI uses:

```bash
cargo install cargo-nextest --version '=0.9.146' --locked
```

On Linux, clone and build under `umask 022`. Many distributions default to
`umask 002`, which leaves the checkout and `target/` group-writable, and the
sandbox refuses a broker image that a group member could rewrite, checking every
directory above it. The sandbox tests then fail for a directory mode rather than
for your change, with an error that names the broker path and says "a directory
above it is writable by a group or by everyone"; `namei -l <path>` shows which
one. To repair a checkout already made, run `chmod -R go-w .` from its root, or
fix the directory `namei` names if it lies above the checkout.

[Building](docs/building/index.md) lists platform packages and cross-compilation
options.

## Branches

`dev` is where work lands and `main` is what shipped. Every commit on `main`
came through `dev` first, except a hotfix, so `main` is always a state that was
released or is about to be.

Branch from `dev`, and open the pull request against `dev` or against another
branch that merges into it. One opened against `main` is asked to retarget
before anyone reviews it — not as ceremony, but because merging it would put an
unreleased change into the branch a tag is cut from. Only two kinds of branch
target `main`: a release branch carrying the version bump, and a hotfix for
something already published. [`RELEASING.md`](RELEASING.md) owns both.

Both branches refuse direct pushes, force-pushes and deletion, and need
`CI required` green before a merge. A pull request to `dev` can merge once
`CI required` is green on a head that is up to date with `dev`. Everything else
is a task branch, and merging its pull request deletes it — the work is on `dev` by
then, and the ruleset is what keeps the same rule from reaching `dev` or `main`.
Who may merge or close a pull request is set out under
[merging and closing](#merging-and-closing).

## Make a change

1. Branch from `dev` and keep one reason to change per pull request.
2. Read the module documentation beside the code being changed.
3. Start new behavior with a failing test; reproduce a bug before fixing it.
4. Run the narrow test while working, then the complete local gate.
5. Update user documentation, and give the pull request its
   [changelog entry](#changelog-entries), when shipped behavior changes.
6. Open a pull request and state what changed and how it was verified.

Coding agents begin in [`AGENTS.md`](AGENTS.md), which holds the repository
constraints for implementation, dependencies and writing. Human contributors
can read the same guide. Finishing, review and publication follow this file and
[`RELEASING.md`](RELEASING.md);
[`.agents/skills/run-the-gate`](.agents/skills/run-the-gate/SKILL.md) owns the
local gate.

### Adding a vendor

A vendor's facts come from its own reference, each with its link and the day
it was read: the address, headers and fields, the stream and error bodies, the
rungs of each model, the web tool, the cache, the fast form, the key variable,
and what its terms say of a client that is not its own and of what is sent to
it. A fact taken only from another harness is marked so. Where no source
settles one, the vendor ships with the choice that asks least of it (no rung,
no web tool, no fast form) and the docs say which fact was not settled.

1. Write the vendor as a dialect in `crates/crucible-provider`: a
   `completions::Dialect` for Chat Completions or a `responses::Dialect` for
   Responses. The shared wire modules name no vendor, and
   `scripts/sh/repo-checks.sh` fails one that does.
2. Register it in `crates/crucible-app/src/providers.rs`: an entry in the
   provider table, with its key variable, window, fast form, models, default
   model and the day its pages were read, and its `/login` rows. A row's
   stored name is the provider, `@` and its site, and never changes once
   shipped.
3. Regenerate the model table with `src/bin/generate-models.rs`; the agreement
   tests beside the registry say every model offered has a row.
4. Where its terms say what is sent may train or improve its models, add each
   route to `crates/crucible-app/src/content_use.rs` with the vendor's sentence,
   page and day, and every documented address to the recognised ones.
5. Add its rows to the content-use and fast tables under `docs/providers/`,
   which agreement tests hold to the code, name its variable in the help text
   and its accepted copy `tests/differential/command-line.txt`, and update the
   pages that list the providers.
6. Record where each recorded fixture came from, its link and the day it was
   read, in `crates/crucible-provider/src/<vendor>/fixtures/SOURCES.md`.

Vendors release and retire models several times a year. The `model-drift`
workflow puts the models.dev database against the shipped lists on the 1st and
15th of each month and keeps one `model-drift` issue open while they differ,
reporting a newer model, one gone or deprecated, rungs that differ, a family
crucible does not offer, an offered model revised since it was reviewed and a
`labs` model of Mistral nothing holds or declines;
[refresh-the-models](.agents/skills/refresh-the-models/SKILL.md) says how to
settle it.

### Adding a command

`crucible completion SHELL` writes each shell's completion script from the
command tree in `src/cli.rs` as it stands, so a new subcommand or flag is in the
next script with nothing to regenerate. A new subcommand is named in `COMMANDS`
in `src/cli/completion/tests.rs`, which fails until it is, and the test beside
it holds that every shell's script completes it. Run
`cargo test completion` and update the help text in
`tests/differential/command-line.txt`.

## Local gates

```bash
scripts/sh/check.sh
```

This compatibility command runs all deterministic checks expected on a normal
contributor machine. Its current children can also be run independently:

```bash
scripts/sh/rust-checks.sh     # formatting, package isolation, clippy, tests, required cases and rustdoc
scripts/sh/repo-checks.sh     # cross-file repository policy and crate layering
scripts/sh/python-checks.sh   # harness fixtures, campaign reports and this version's release notes
```

`scripts/sh/rust-checks.sh --only tests` runs one section, `--skip tests`
every section but that one, and `--only tests --partition hash:1/4` the first
quarter of the suite. CI spreads the gate over machines this way; run without
arguments, it is the whole gate.

`scripts/sh/repo-checks.sh` and the tests and required-cases sections of
`scripts/sh/rust-checks.sh` need `python3` 3.11 or later: the crate-layering
check reads Cargo manifests and configuration, the tests section reads how many
slots nextest's gate profile gives a test, and the required-cases check reads
nextest's test groups, with the standard library's `tomllib`.

A script lives under `scripts/sh` if a shell runs it and `scripts/python` if
python3 does, so looking for one language means opening one directory. A new
script goes in the directory for its language; `scripts/sh/repo-checks.sh`
fails on one left anywhere else, because a file outside those two directories
is one no gate compiles or runs.

What those scripts write lands under `generated/`, which git ignores whole: a
budget measurement, a campaign report or a canary report is evidence of one run
on one machine, not something the repository carries. A single document goes
under the directory for its format, `generated/json` or `generated/txt`, and a
command that writes a tree gets a directory of its own. A generated file the
repository does keep, such as the configuration schema, is committed where it
is read instead, and `scripts/sh/repo-checks.sh` fails on anything tracked
under `generated/`.

Run the checks from a checkout made under `umask 022`, as
[Set up](#set-up) describes; on Linux the sandbox tests fail otherwise.

On Linux, a test build keeps the sandbox's state in a directory of its own
checkout, `/var/tmp/crucible-code-sandbox-{uid}-v1-{token}`, where the token is
taken from the checkout's path when the build is compiled. Two checkouts, such
as two worktrees, can then run their tests at once without locking, recovering
or changing each other's state. `cargo test --workspace` and a narrow
`cargo test -p` of a package that uses the sandbox turn this on for you, and
`scripts/sh/rust-checks.sh` reruns a required case in the binary that
`--workspace` build made.
A narrow run of the sandbox crate itself has to ask for it, and needs a plain
`cargo build` first, which puts the broker in `target/debug/`: its enforcing
tests look for `crucible-sandbox-broker` in the test binary's directory and the
one above it, and a narrow `cargo test -p` builds no other package's binaries,
so in a fresh checkout they fail with "no trusted crucible-sandbox-broker
executable was found":

```bash
cargo build
cargo test -p crucible-sandbox-local --features per-checkout-state
```

Without it, that run's integration tests use
`/var/tmp/crucible-code-sandbox-{uid}-v1`, the directory every crucible that is
not a test build uses, so they share it with any crucible you have running.
`scripts/sh/repo-checks.sh` fails if a manifest would turn the feature on for a
build that ships, or if the workspace resolver would carry it there from a
dev-dependency; a release command that asks for the feature itself is not
something it reads. A `crucible` binary that `cargo test` left in the
checkout's `target/` is a test build too, until a plain `cargo build` replaces
it: it keeps its state in that checkout's directory, so it does not share the
publication lock with an installed crucible working on the same repository.

Beside each per-checkout directory, a test build writes
`/var/tmp/crucible-code-sandbox-{uid}-v1-{token}.checkout`, holding the
checkout's path. A test process takes a lock on that claim the first time it
asks for its sandbox state, not when it starts, and holds it until it ends. At
that same first request, before claiming its own, it removes every other
checkout's directory, claim and lock files whose recorded path no longer
exists and whose claim no process holds. So the next test run of any checkout
cleans up after a worktree you removed. A checkout that was renamed or moved,
or that sits on a drive that is not mounted, counts as removed too, and its
test state is reclaimed the same way; only test state is affected, never the
shipped directory. A directory with no claim beside it, such as one left by a
build from before claims were written, is never removed this way; delete it by
hand if you want it gone.

The tests that run display math through the installed TeX in the sandbox,
`crucible-app`'s `math_sandboxed`, need the broker built first in the same way.
Each of them reads this host for itself and asserts the half it decides: with
TeX and a sandbox that holds TeX's policy, the picture is made and every bound
holds; without either, the check names the first thing missing and the formula
stays text. Neither half is a skip. To run the TeX half on Linux you need:

- TeX where crucible looks for it: `latex` and `dvisvgm` in `/usr/bin` or
  `/bin`, the only `PATH` TeX's run is given, with that directory on your own
  `PATH` too, which is where the tests look; and `/etc/texmf` and
  `/var/lib/texmf`, as the Debian-family packages install them. TeX installed
  only elsewhere, such as under `/usr/local/texlive`, is not found. On Debian
  or Ubuntu, `sudo apt install texlive-latex-base dvisvgm`.
- Bubblewrap 0.11.0 or newer that lists `--size` (`bwrap --help` shows it),
  and a kernel of 5.14 or newer.
- Unprivileged user namespaces. Ubuntu restricts them with AppArmor; relax
  that with `sudo sysctl kernel.apparmor_restrict_unprivileged_userns=0`.

Then run them on their own, and read the line each test prints, `ran the
TeX-present half` or `ran the TeX-absent half`, to see which one ran:

```bash
cargo build -p crucible-sandbox-broker
cargo test -p crucible-app --test math_sandboxed -- --show-output
```

`scripts/required-cases.json` names the obligations that must keep running
whatever the tests are called: `scripts/sh/rust-checks.sh` checks that each one
is still discovered by the same selection the suite runs under, is not ignored,
still hashes to the source recorded for it, and passes when run by exact name
in the test binary that selection built, so the check builds nothing of its own.
Moving a case is a `source` edit. Changing what one asserts is a `body_sha256`
edit, and the reviewer is agreeing to the new assertion, not to a green total.

A `doc` entry names a documentation example instead of a function, and its hash
covers the fenced block including the opening fence. That is where the assertion
lives for one of those: `compile_fail` is what makes the example a proof, and
`ignore`, `no_run`, `text` or another edition would leave it listed and green
while it proves nothing. rustdoc does not check the error code written beside
`compile_fail`, so that code records which failure the example is about rather
than enforcing it, and the hash is what keeps both from changing unreviewed.

The Rust tests include the whole-screen pseudo-terminal suite. Its
installed-agent cases start a fake agent, built from
`crucible-external-harnesses`, in place of a vendor's program; the gate builds
it, and a case that finds it missing or built from other sources says so with
the command that builds it. Run that suite on its own with:

```bash
cargo build -p crucible-external-harnesses --features proof --bin crucible-fake-peer
cargo test --test whole_screen
```

Snapshot changes must be reviewed as terminal screens, not accepted merely to
make a test green.

CI has additional owners for supported-platform tests, dependency licenses and
sources, performance, advisories and release artifacts. The workflow map is in
[`.github/workflows/README.md`](.github/workflows/README.md). Advisories remain
separate because their answer can change without a source change.

## Pull requests

Scope is decided by purpose, not changed-line arithmetic. A pull request that
needs two independent summaries is usually two changes; a module whose code and
proof do not compile apart remains one.

Use the pull-request template and answer every section it asks for. A blank
section, kept placeholder text or bundled unrelated changes get the pull
request closed rather than reviewed. The surfaces it lists — security
boundaries, durable formats, generated files, platform-specific behavior,
terminal rendering, performance-sensitive paths and required-case obligations —
are the ones a reviewer cannot recover from the diff alone. A user-visible
change gives its [changelog entry](#changelog-entries) under the template's
surfaces section.

It opens by asking who made the change. Who orchestrated it, a human, an agent
or both, says who decided why it exists; which models wrote which part, in which
harness, is part of reproducing the work, and a reviewer reads what an agent
wrote with different questions than what a person wrote. It closes by asking
whether a person has read the complete diff. A green gate is evidence about the
checks that ran, not about whether the change answers the right problem, so
that reading is a separate thing a pull request either has or has not — and
one nobody has read leaves the box empty, with `-` in the table, rather than
claiming otherwise; a name goes in that row only when a human wrote the change
or asked for their name there, never on an agent's own initiative. That is a
complete answer when whoever orchestrated the change relies on the agent's own
review, and the template then asks for that review instead: which agents read
the diff, in the table, and what each checked against and found, under the
box. The pull request is weighed on who made it, its proof and that review,
not closed for the empty box.

### Merging and closing

Only a maintainer, or an agent a maintainer authorized, merges or closes a
pull request. A maintainer is a person with maintain or admin access to the
repository on GitHub. Opening a pull request, or having write access, is not
leave to merge or close one.

An agent merges a pull request only when all of these hold:

- **A maintainer authorized it.** A maintainer said, in the pull request or
  in the session that drives the agent, that the agent may merge that pull
  request.
- **The merged head is the one reviewed and green.** `CI required` is green
  on the head the review read, and that head is up to date with the base. The
  merge names the head, with `gh pr merge --merge --match-head-commit <sha>`,
  so a commit pushed after the review stops it.
- **Every finding has an outcome.** Each one is fixed and re-reviewed,
  refuted with the evidence, or left with the reason the pull request states.
  A finding that would make the change wrong or unsafe to ship is neither
  refuted nor left except by a maintainer's decision.

A maintainer merges these, never an agent:

- anything against `main`, which means a release branch or a hotfix;
- a change that weakens or removes a gate, a required case, a CI workflow or
  a ruleset, or widens a budget;
- a change that widens the licenses `deny.toml` allows;
- a change to who may merge or close a pull request.

An agent a maintainer authorized to close pull requests closes only one it
opened, and only when another pull request supersedes or duplicates it. It
links that pull request in a comment as it closes. Any other pull request is
closed by a maintainer.

## Changelog entries

An entry is for a user-visible change, written for someone deciding whether to
upgrade. It is never committed: a pull request gives it in its description,
and whoever merges writes it to `changelog.d/<name>.md` in the checkout
releases are cut from, a directory git ignores. Entries are drafts for whoever
writes the release, so no change has to agree with another about them, and
only a release commit edits `CHANGELOG.md`.

`<name>` is lower-case letters, digits and hyphens and starts with a letter or
a digit, such as the branch's last part. The first line is exactly one of the
headings listed below, the second line is empty, and from the third line on
come one or more list items, the first opening with a bold lead:

```markdown
### Fixed

- **A bold lead saying what changed.** At most three sentences, for someone
  deciding whether to upgrade.
```

The headings are `### Added`, `### Changed`, `### Fixed`, `### Removed`,
`### Security`, `### Documentation` and `### Internal`. An entry holds no other
heading and is at most 4096 bytes. The repository gate fails on any file under
`changelog.d/` that is committed, and runs
`python3 scripts/python/changelog-entries.py check`, which holds every entry it
finds to that shape and `## [Unreleased]` to staying empty.
[`RELEASING.md`](RELEASING.md) says how the entries become the version section.

## Dependencies

Use the [dependency guidance](AGENTS.md#dependencies) when adding a crate or
widening its features. Repository checks enforce exact
pins, manifest justification and the current internal crate graph. Blocking CI
installs `cargo-deny` and enforces license and source policy; contributors do not
need that tool for the ordinary local gate.

## Performance

Performance-sensitive changes must run:

```bash
scripts/sh/bench.sh
```

The probes and thresholds are owned by that script. Use its `startup`,
`tools`, `mem`, `grep`, `stream`, `live`, `drawing`, `picture-wait` or
`tex-slab` argument to run one family:

- `drawing` times a diff, formula or diagram drawer laying out the largest
  block it accepts at its caps, and a diagram made into a picture.
- `picture-wait` times the drawing thread while a display formula's picture is
  being made, and needs nothing but the default build.
- `tex-slab` weighs the host's kernel memory while TeX writes files in the
  sandbox. It runs only when named, never in a run with no argument, and on a
  host without TeX or the sandbox's backend it fails rather than skips. It
  needs the TeX, Bubblewrap, kernel and user namespaces the `math_sandboxed`
  tests need above, on Linux, and it builds `crucible-sandbox-broker` in
  release for you.
- `mem`'s colour probe measures a `crucible` built with the
  `bench-math-stand-in` feature, which answers every display formula with one
  kept picture without TeX or the sandbox. The script builds that probe and
  `crucible` with the feature, copies them into
  `target/bench-math-stand-in/release/`, builds the default straight away,
  which costs one more build and link of the root package, then runs the
  colour probe from the copy. A run that completes leaves the default build at
  `target/release/crucible`; one stopped between the two builds, killed or
  failed (a failed default build also leaves it), leaves the stand-in there
  until the next run replaces it. No other build names the feature, and a
  build that ships must not.

Shared CI runners provide a trend; release measurements are taken on a quiet
machine as described in [`RELEASING.md`](RELEASING.md).

Compile-time changes can also be compared without an absolute gate:

```bash
scripts/sh/build-comparison.sh BASE CANDIDATE
```

That command requires a clean checkout, GNU `/usr/bin/time` and `python3`. It
checks both revisions on the same machine with independent Cargo targets, and
writes clean, no-op, leaf-touch and root-touch timing/RSS evidence plus Cargo
timing reports to an optional third argument, `generated/build-comparison` by
default. Live release,
provider, and coding-task campaigns are scheduled or manual workflows rather
than local or pull-request requirements; their ownership and credentials are
listed in [the workflow map](.github/workflows/README.md).

## Commit messages

Use a conventional subject with the affected area when useful:

```text
feat(tools): add glob tool
fix(runner): stop an in-flight stream on escape
chore(ci): split Rust and repository checks
```

Use [Writing the change](AGENTS.md#writing-the-change) for the repository's
commit, changelog and pull-request conventions.
