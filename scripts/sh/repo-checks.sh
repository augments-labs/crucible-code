#!/usr/bin/env bash
# Cross-file repository policy. Language compilation and tests belong in their
# language gates; this file may inspect any language where repository structure
# spans files or ecosystems.
set -uo pipefail
shopt -s nullglob

cd "$(dirname "$0")/../.."

readonly MAX_RUST_FILE_LINES=5000

failed=0
any=0
current=""
failures=()

section() {
    close_section
    current=$1
    failed=0
    echo "==> $1"
}

close_section() {
    if [[ -n "$current" ]] && ((failed)); then
        failures+=("$current")
        any=1
    fi
}

section "merge conflict markers"
scan=0
conflicted=$(git grep -InE '^(<{7}|\|{7}|={7}|>{7})( |$)') || scan=$?
case $scan in
    0)
        printf '%s\n' "$conflicted"
        printf '    FAIL the lines above are what a merge left behind\n'
        failed=1
        ;;
    1) ;;
    *)
        printf '%s\n' "$conflicted"
        printf '    FAIL the scan could not be completed; this check measured nothing\n'
        failed=1
        ;;
esac

section "script layout"
# `scripts/sh` holds what a shell runs, `scripts/python` what python3 runs and
# `scripts/ps1` what PowerShell runs, so a reader looking for one language opens
# one directory. Nothing else in the tree names a script, and every reference in
# the repository spells the language directory, so a file left at the top drops
# out of every gate silently rather than failing.
for script in scripts/*.sh scripts/*.py scripts/*.ps1; do
    if [[ -e $script ]]; then
        printf '    FAIL %s belongs under scripts/sh, scripts/python or scripts/ps1\n' "$script"
        failed=1
    fi
done
for stray in $(find scripts -mindepth 2 -name '*.sh' -not -path 'scripts/sh/*'); do
    printf '    FAIL %s is Bash outside scripts/sh\n' "$stray"
    failed=1
done
for stray in $(find scripts -mindepth 2 -name '*.py' -not -path 'scripts/python/*'); do
    printf '    FAIL %s is Python outside scripts/python\n' "$stray"
    failed=1
done
for stray in $(find scripts -mindepth 2 -name '*.ps1' -not -path 'scripts/ps1/*'); do
    printf '    FAIL %s is PowerShell outside scripts/ps1\n' "$stray"
    failed=1
done
for language in sh python ps1; do
    if [[ -z $(find "scripts/$language" -maxdepth 1 -type f -print -quit 2>/dev/null) ]]; then
        printf '    FAIL scripts/%s holds nothing; the split it names is gone\n' "$language"
        failed=1
    fi
done

section "generated artifacts"
# A run writes its budgets, campaign and canary reports under `generated/`, so
# a person can read what one produced without a measurement ever entering the
# history. The directory earns that only while it is ignored and empty of
# tracked files: one committed there is a generated file the repository now has
# to keep true, which is what `schema/` is for instead.
if ! grep -qx 'generated/' .gitignore; then
    printf '    FAIL .gitignore does not ignore generated/\n'
    failed=1
fi
while read -r tracked; do
    [[ -n $tracked ]] || continue
    printf '    FAIL %s is tracked under generated/\n' "$tracked"
    failed=1
done < <(git ls-files -- generated)

section "installer"
for script in scripts/sh/install.sh scripts/sh/uninstall.sh scripts/sh/install-tests.sh; do
    if ! bash -n "$script"; then
        printf '    FAIL %s is not valid Bash\n' "$script"
        failed=1
    fi
done
if ! scripts/sh/install-tests.sh; then
    printf '    FAIL the installer did not preserve its checksum, ownership, rollback or output contract\n'
    failed=1
fi
# install.ps1 is the Windows peer of install.sh, so the release stages, sums,
# attests and publishes it wherever it does install.sh. Its tests need a
# Windows runner, and run in rust-ci.yml.
while IFS= read -r line; do
    if [[ $line != *install.ps1* ]]; then
        printf '    FAIL release.yml handles install.sh without install.ps1: %s\n' "${line#"${line%%[![:space:]]*}"}"
        failed=1
    fi
done < <(grep -E 'install\.sh.*(release-metadata/|SHA256SUMS|assets/uninstall\.sh)' .github/workflows/release.yml)
if ! grep -qE '^ +assets/install\.ps1$' .github/workflows/release.yml; then
    printf '    FAIL release.yml does not attest install.ps1 beside install.sh\n'
    failed=1
fi

section "a pull request that changes only documentation"
# blocking-ci.yml asks scripts/sh/docs-only.sh whether a pull request changes
# nothing but documentation, and then leaves macOS and Windows to the run its
# merge makes. A wrong yes skips a platform that a change could break, so each
# case below is one the answer must get right.
docs_only_case() {
    local want=$1 got
    shift
    got=$(printf '%s\0' "$@" | scripts/sh/docs-only.sh) || got="exit $?"
    if [[ "$got" != "$want" ]]; then
        printf '    FAIL docs-only says %s, not %s, for:%s\n' "$got" "$want" "$(printf ' %q' "$@")"
        failed=1
    fi
}
docs_only_case true docs/reference/cli.md
docs_only_case true README.md "docs/user guide/a b.md" docs/assets/flow.svg .github/PULL_REQUEST_TEMPLATE.md
docs_only_case false docs/reference/cli.md crates/crucible-app/src/lib.rs
# The release notes are compiled into the binary.
docs_only_case false CHANGELOG.md
docs_only_case false docs/reference/cli.md CHANGELOG.md
docs_only_case false .github/workflows/rust-ci.yml
docs_only_case false notes.md.rs
docs_only_case false scripts/sh/install.sh
# A pull request that changes no file has nothing to say it is documentation.
docs_only_case false

section "the local gate runs its gates at once and reports them in order"
# scripts/sh/check.sh runs a copy of itself here over stub gates. The
# repository stub waits up to 10 s for the Python stub to start, and says it ran
# alone if it never does, so the output differs when the two gates do not run
# at once. On bash before 4.3 check.sh runs them one after the other, and the
# stub, run by the same bash, does not wait. Each case gives exit statuses for
# the Rust, repository and Python stubs, and the exit and output check.sh must
# give: every gate's output in that order, then the failed ones by name. A
# Python status of "interrupted" has its stub send itself Ctrl-C's signal, which
# a gate started in the background ignores unless check.sh gives it back; the
# stub then says it ran on, as the real gate would. That case is skipped, saying
# so, when this gate itself started with Ctrl-C ignored, since every gate then
# rightly ignores it.
local_gate=$(mktemp -d)
mkdir -p "$local_gate/scripts/sh"
cp scripts/sh/check.sh "$local_gate/scripts/sh/"
cat >"$local_gate/scripts/sh/rust-checks.sh" <<'STUB'
#!/usr/bin/env bash
echo rust
exit "$RUST_EXIT"
STUB
cat >"$local_gate/scripts/sh/repo-checks.sh" <<'STUB'
#!/usr/bin/env bash
if ((BASH_VERSINFO[0] * 100 + BASH_VERSINFO[1] >= 403)); then
    for ((tries = 0; tries < 200; tries++)); do
        [[ -e python-started ]] && break
        sleep 0.05
    done
    [[ -e python-started ]] || echo "repository ran alone"
fi
echo repository
exit "$REPO_EXIT"
STUB
cat >"$local_gate/scripts/sh/python-checks.sh" <<'STUB'
#!/usr/bin/env bash
: >python-started
echo python
echo python-warning >&2
if [[ $PYTHON_EXIT == interrupted ]]; then
    kill -INT $$
    echo "python ran on after Ctrl-C"
    exit 0
fi
exit "$PYTHON_EXIT"
STUB
chmod 755 "$local_gate"/scripts/sh/*.sh
local_gate_case() {
    local rust=$1 repo=$2 python=$3 want_exit=$4 want=$5 got code=0
    rm -f "$local_gate/python-started"
    got=$(RUST_EXIT=$rust REPO_EXIT=$repo PYTHON_EXIT=$python "$local_gate/scripts/sh/check.sh" 2>&1) || code=$?
    if [[ $code != "$want_exit" || $got != "$want" ]]; then
        printf '    FAIL check.sh with Rust %s, repository %s and Python %s exited %s, saying:\n%s\n' \
            "$rust" "$repo" "$python" "$code" "$got"
        failed=1
    fi
}
local_gate_case 0 0 0 0 $'rust\nrepository\npython\npython-warning\n\nall deterministic gates passed'
local_gate_case 1 0 1 1 $'rust\nrepository\npython\npython-warning\n\nFAILED gates:\n    Rust\n    Python'
local_gate_case 0 1 0 1 $'rust\nrepository\npython\npython-warning\n\nFAILED gates:\n    repository'
local_gate_case 1 1 1 1 $'rust\nrepository\npython\npython-warning\n\nFAILED gates:\n    Rust\n    repository\n    Python'
if [[ $(bash -c 'kill -INT $$; echo survived' 2>/dev/null) == survived ]]; then
    printf '    skip check.sh and Ctrl-C: this gate started with Ctrl-C ignored\n'
else
    local_gate_case 0 0 interrupted 1 $'rust\nrepository\npython\npython-warning\n\nFAILED gates:\n    Python'
fi
rm -rf "$local_gate"

section "tracked source secrets"
# Deliberately narrow signatures: each names a credential format whose prefix is
# part of the provider's contract. Generic entropy and words such as `password`
# produce findings nobody can distinguish from fixtures and teach maintainers to
# ignore this gate. Files come from Git, so build output and a developer's local
# untracked configuration are never read.
secret_scan=0
# The expression's alternatives are assembled across lines so the scanner also
# covers this file: policy source must not need an exclusion from its own rule.
secret_parts=(
    'AKIA[0-9A-Z]{16}'
    'ASIA[0-9A-Z]{16}'
    'gh[pousr]_[A-Za-z0-9]{20,}'
    'github_pat_[A-Za-z0-9_]{20,}'
    'glpat-[A-Za-z0-9_-]{20,}'
    'xox[baprs]-[A-Za-z0-9-]{10,}'
    'AIza[A-Za-z0-9_-]{35}'
    'sk_live_[A-Za-z0-9]{16,}'
    'sk-ant-[A-Za-z0-9_-]{20,}'
    'sk-(proj-)?[A-Za-z0-9_-]{20,}'
    'BEGIN ([A-Z0-9 ]+ )?PRIVATE KEY'
)
secret_pattern=$(IFS='|'; printf '%s' "${secret_parts[*]}")
secrets=$(git grep -InE "$secret_pattern" -- .) || secret_scan=$?
case $secret_scan in
    0)
        printf '%s\n' "$secrets"
        printf '    FAIL the tracked lines above contain a credential-shaped value\n'
        printf '         replace a fixture with a conspicuously fake value; never allowlist a real secret\n'
        failed=1
        ;;
    1) ;;
    *)
        printf '%s\n' "$secrets"
        printf '    FAIL the tracked-source secret scan could not be completed\n'
        failed=1
        ;;
esac

section "cross-crate wildcard re-exports"
# A sibling crate re-exported whole becomes this crate's public API by accident:
# every public item added there is published here without an edit at this seam.
# Explicit names keep that API reviewable. `pub use crate::...::*` stays a local
# module choice and is not what this cross-crate boundary guards.
wildcard_scan=0
wildcards=$(git grep -InE \
    '^[[:space:]]*pub[[:space:]]+use[[:space:]]+(::)?crucible_[a-z0-9_]+(::[A-Za-z0-9_]+)*::\*[[:space:]]*;' \
    -- '*.rs') || wildcard_scan=$?
case $wildcard_scan in
    0)
        printf '%s\n' "$wildcards"
        printf '    FAIL cross-crate wildcard re-exports make another crate public wholesale\n'
        printf '         re-export the intended names explicitly\n'
        failed=1
        ;;
    1) ;;
    *)
        printf '%s\n' "$wildcards"
        printf '    FAIL the cross-crate wildcard re-export scan could not be completed\n'
        failed=1
        ;;
esac

section "file length (<= ${MAX_RUST_FILE_LINES} lines)"
counted=0
while IFS= read -r file; do
    counted=$((counted + 1))
    lines=$(wc -l <"$file")
    if ((lines > MAX_RUST_FILE_LINES)); then
        printf '    FAIL %s: %d lines > %d\n' "$file" "$lines" "$MAX_RUST_FILE_LINES"
        failed=1
    fi
done < <(find crates src -type f -name '*.rs')
if ((counted == 0)); then
    printf '    FAIL no .rs files under crates/ or src/; this check measured nothing\n'
    failed=1
fi

section "no process memory in shipped files"
# A work item is named by capitals, a hyphen and a number (`AB-12`), by one
# capital and a word (`A-NAME`), or by capitals and one or two capitals with a
# number (`AB-C3`, `AB-CD3`). Capitals on both sides, as `JSON-RPC` or a device
# code a test makes up, cannot be told from a work item by shape, so they are
# not read.
scan=0
memory=$(grep -rIonE '\b[A-Z]{1,6}-[0-9]{1,4}\b|\b[A-Z]-[A-Z][A-Z0-9]+\b|\b[A-Z]{1,6}-[A-Z]{1,2}[0-9]{1,3}\b|sdlc-skills|\bADR\b|\.claude/|\.agents/|\.codex/' \
    --include='*.rs' --include='*.md' --include='*.json' --include='*.toml' \
    crates src docs schema README.md Cargo.toml) || scan=$?
case $scan in
    0)
        # Standards and the public GPT model family are not internal work-item
        # identities; their names remain meaningful outside this repository.
        memory=$(printf '%s\n' "$memory" |
            grep -vE ':(UTF|SHA|ISO|IEC|RFC|IEEE|ECMA|ANSI|CVE|AES|GPT)-[0-9]+$') || memory=""
        if [[ -n "$memory" ]]; then
            printf '%s\n' "$memory"
            printf '    FAIL the lines above name something only this repository can resolve\n'
            failed=1
        fi
        ;;
    1) ;;
    *)
        printf '%s\n' "$memory"
        printf '    FAIL the scan could not be completed; this check measured nothing\n'
        failed=1
        ;;
esac

section "documentation links"
pages=()
while IFS= read -r -d '' page; do
    pages+=("$page")
done < <(
    find docs -name '*.md' -type f -print0
    find . -maxdepth 1 -name '*.md' -type f -print0
)
if ((${#pages[@]} == 0)); then
    printf '    FAIL no markdown under docs/ or at the root; this check measured nothing\n'
    failed=1
fi

while IFS= read -r found; do
    file=${found%%:*}
    target=${found#*:}
    if [[ "$target" == \<* ]]; then
        target=${target#<}
        target=${target%%>*}
    else
        target=${target%%[[:space:]]*}
    fi

    [[ -z "$target" || "$target" == \#* ]] && continue
    if [[ ! -e "$(dirname "$file")/${target%%#*}" ]]; then
        printf '    FAIL %s: link to %s leads nowhere\n' "$file" "$target"
        failed=1
    fi
done < <(
    {
        grep -IHoE '\]\([^)#][^)]*\)' -- "${pages[@]}" </dev/null |
            sed -E 's/\]\(([^)]*)\)$/\1/'
        grep -IHoE '^[[:space:]]{0,3}\[[^]]+\]:[[:space:]]*[^[:space:]]+' \
            -- "${pages[@]}" </dev/null |
            sed -E 's/:[[:space:]]*\[[^]]*\]:[[:space:]]*/:/'
        # An image in <img src> or <source srcset> is a link too, and a
        # diagram whose file moved renders as nothing. A srcset may list
        # several candidates, each a path and an optional size; an inline
        # data URI names no file. Only a double-quoted value on one line is
        # read, which is how every page writes one.
        grep -IHoE '(src|srcset)="[^"]*"' -- "${pages[@]}" </dev/null |
            awk -F'"' 'tolower($2) !~ /^[[:space:]]*data:/ {
                file = $1
                sub(/:(src|srcset)=$/, "", file)
                n = split($2, candidates, ",")
                for (i = 1; i <= n; i++) {
                    sub(/^[[:space:]]+/, "", candidates[i])
                    print file ":" candidates[i]
                }
            }'
    } | grep -v '://'
)

section "agent guidance"
guides=0
while IFS= read -r guide; do
    guides=$((guides + 1))
    if [[ -L "$guide" || ! -f "$guide" ]]; then
        printf '    FAIL %s: must be a regular canonical file\n' "$guide"
        failed=1
        continue
    fi
    if (($(awk 'END { print NR }' "$guide") > 200)); then
        printf '    FAIL %s: exceeds the 200-line guidance limit\n' "$guide"
        failed=1
    fi
    link="$(dirname "$guide")/CLAUDE.md"
    if [[ ! -L "$link" ]]; then
        printf '    FAIL %s: must be a symlink to AGENTS.md\n' "$link"
        failed=1
    elif [[ "$(readlink "$link")" != "AGENTS.md" ]]; then
        printf '    FAIL %s: points at %s, expected AGENTS.md\n' "$link" "$(readlink "$link")"
        failed=1
    fi
done < <(find . -path ./target -prune -o -name AGENTS.md -print)
if ((guides == 0)); then
    printf '    FAIL no AGENTS.md anywhere; harnesses lose the canonical guide\n'
    failed=1
fi
while IFS= read -r link; do
    if [[ ! -L "$link" || "$(readlink "$link")" != "AGENTS.md" || ! -f "$link" ]]; then
        printf '    FAIL %s: must resolve through a symlink to its canonical AGENTS.md\n' "$link"
        failed=1
    fi
done < <(find . -path ./target -prune -o -name CLAUDE.md -print)

if [[ -L ".agents/skills" || ! -d ".agents/skills" ]]; then
    printf '    FAIL .agents/skills must be a real canonical directory\n'
    failed=1
fi

skills=(.agents/skills/*)
if ((${#skills[@]} == 0)); then
    printf '    FAIL .agents/skills/ holds no skill\n'
    failed=1
fi
for skill in "${skills[@]}"; do
    name=$(basename "$skill")
    if [[ -L "$skill" || ! -d "$skill" || -L "$skill/SKILL.md" || ! -f "$skill/SKILL.md" ]]; then
        printf '    FAIL %s: must be a canonical skill directory with a regular SKILL.md\n' "$skill"
        failed=1
    fi

    link=".claude/skills/$name"
    want="../../.agents/skills/$name"
    if [[ ! -L "$link" ]]; then
        printf '    FAIL %s: must be a symlink to %s\n' "$link" "$want"
        failed=1
    elif [[ "$(readlink "$link")" != "$want" ]]; then
        printf '    FAIL %s: points at %s, expected %s\n' "$link" "$(readlink "$link")" "$want"
        failed=1
    fi
done
for entry in .claude/skills/*; do
    [[ -e "$entry" || -L "$entry" ]] || continue
    want="../../.agents/skills/$(basename "$entry")"
    if [[ ! -L "$entry" || "$(readlink "$entry")" != "$want" || ! -f "$entry/SKILL.md" ]]; then
        printf '    FAIL %s: must resolve through a symlink to %s\n' "$entry" "$want"
        failed=1
    fi
done

section "component fit sweep"
sweep=crates/crucible-tui/src/fits.rs
if [[ ! -f "$sweep" ]]; then
    printf '    FAIL %s is missing; nothing holds the components to one width rule\n' "$sweep"
    failed=1
else
    swept=0
    for file in crates/crucible-tui/src/*.rs; do
        module=$(basename "$file" .rs)
        grep -qE '^[[:space:]]*pub fn (rows|row|within)\(&self, columns: usize' "$file" || continue
        swept=$((swept + 1))
        if ! grep -q "^use crate::$module::" "$sweep"; then
            printf '    FAIL %s lays rows out against a width and %s never draws it\n' "$file" "$sweep"
            failed=1
        fi
    done
    if ((swept == 0)); then
        printf '    FAIL no component found to sweep; the signature this looks for has moved\n'
        failed=1
    fi
fi
# A drawer crate (`crucible-tui-*`) lays one kind of block out under the same
# width rule, and holds its own sweep in `src/fits.rs`, since the sweep above
# cannot name a crate built on top of its own. Every `impl Draws for` in the
# crate's sources, at any depth of module, names its type on a line of that
# file that is not a comment, or the drawer was never held to the rule.
# Tests, which implement the contract to exercise it, are not drawers.
drawers=0
for crate in crates/crucible-tui-*/; do
    own="${crate}src/fits.rs"
    if [[ ! -f "$own" ]]; then
        printf '    FAIL %s is a drawer crate with no %s; nothing holds its drawers to the width rule\n' "${crate%/}" "$own"
        failed=1
        continue
    fi
    while IFS=: read -r file line drawer; do
        [[ -z "$file" ]] && continue
        drawers=$((drawers + 1))
        drawer=$(sed -E 's/.*[[:space:]]for[[:space:]]+([A-Za-z_][A-Za-z0-9_]*).*/\1/' <<<"$drawer")
        if ! grep -vE '^[[:space:]]*//' "$own" | grep -qw -- "$drawer"; then
            printf '    FAIL %s:%s implements Draws for %s and %s never draws it\n' "$file" "$line" "$drawer" "$own"
            failed=1
        fi
    done < <(grep -rnE --include='*.rs' --exclude=tests.rs --exclude=fits.rs \
        '^[[:space:]]*impl[[:space:]]+([A-Za-z_]+::)*Draws[[:space:]]+for[[:space:]]' "${crate}src" |
        grep -v '/tests/')
done
if ((drawers == 0)); then
    printf '    FAIL no drawer found in a crucible-tui-* crate; the signature this looks for has moved\n'
    failed=1
fi
# A panel the terminal lays out itself, rather than one of the crate's
# components, is not walked by that sweep, so the tests beside it carry a
# sweep of their own. A row is `file panel`: `file` lays `panel` out against a
# width and a room, and its tests sweep it under a comment naming the panel's
# own fit sweep.
own='src/cli/converse/command/login.rs Working
src/cli/converse/command/login/sign_in.rs SigningIn
src/cli/converse/command/agents.rs Listing'
while IFS=' ' read -r file panel; do
    tests="${file%.rs}/tests.rs"
    if ! grep -qE "^struct $panel \{" "$file"; then
        printf '    FAIL %s no longer lays out %s; this check measured nothing\n' "$file" "$panel"
        failed=1
    elif ! grep -q "panel's own fit sweep" "$tests" || ! grep -qE "fn [a-z_]+\(.*\) -> $panel \{" "$tests"; then
        printf '    FAIL %s lays %s out and %s holds no fit sweep of its own over it\n' "$file" "$panel" "$tests"
        failed=1
    fi
done <<<"$own"

section "whole-screen cases reach /login rows by name"
# A case that walks to a /login row by pressing Down a counted number of times
# lands on another row the moment one is added above it, and still passes if
# that row opens the same screen. Each case reaches a row by what it says,
# through the one helper that does, so a row added moves no case. Every file
# of the suite is read, since a case in any of them can walk the same way; the
# check measured nothing when none of them types /login.
screens=(tests/whole_screen/*.rs)
if ((${#screens[@]} == 0)) || ! grep -qE '"/login' "${screens[@]}"; then
    printf '    FAIL no file under tests/whole_screen types /login; this check measured nothing\n'
    failed=1
else
    # A walk is counted when its presses are spelled twice in a function,
    # on one line or several, taken from `downs(`, or sent from a loop that
    # has not looked at the picture since it opened; one press in a loop that
    # looks first stops when it sees its row and counts nothing. A call may
    # wrap, so a function is read whole rather than by the line naming /login.
    counted=$(awk '
        FNR == 1 || /^fn |^    fn / { login = 0; presses = 0; looked = 1 }
        /\/login/ { login = 1 }
        /for .* in / { looked = 0 }
        /picture\(\)/ { looked = 1 }
        /\\x1b\[B/ { presses += gsub(/\\x1b\[B/, "&") }
        login && (presses > 1 || /downs\(/ || /\\x1b\[B"\.repeat/ || (/\\x1b\[B/ && !looked)) {
            print FILENAME ":" FNR ": " $0
        }
    ' "${screens[@]}")
    if [[ -n "$counted" ]]; then
        printf '%s\n' "$counted"
        printf '    FAIL the lines above walk to a /login row by counting Down keys; use takes()\n'
        failed=1
    fi
fi

section "every vendor client is built where its hold was decided"
# A request leaves through a client, and a hold is handed to a client when it
# is built; an installed agent's process is a client of its vendor, and its
# hold is the `Held` its launch is given. Each file below builds an HTTP
# client, mints a `Held` or launches an agent outside a tests file, and each
# was decided about: content_use.rs mints a `Held` only for a route the user
# said yes to, and launching.rs is the one place an installed agent is started,
# under that hold, or for the catalog intake's probe under a hold of its own: a
# probe sends one fixed `initialize` with no user content, the sandbox closes the
# network, and only a disposable runner may run it without the sandbox; it also
# runs a catalog agent's install script, under the hold its install asked for,
# in a sandbox reaching only the hosts the entry's review named;
# conformance.rs launches the fake peer, which reaches no vendor, and compiles only under the proof feature; renewal.rs builds the
# client sign-ins and renewals go through, handed the application's hold;
# release.rs lends the client provider turns and web posts share only under a
# hold its caller hands in, and builds the release check's own, which reaches
# GitHub alone; catalog_fetch.rs builds the one the agent catalog is fetched
# through, which carries nothing from a session and is held to the host the
# catalog is published on and the hosts a redirect from it may name, so it
# reaches no vendor; agent_download.rs builds the one a catalog agent's
# release is downloaded through, after the install's yes, which carries nothing
# from a session, is held to the hosts the entry lists and those the catalog is
# published through, and asks the application's hold beside them; command.rs
# builds the one `crucible update` asks a loopback release source through,
# which reaches this machine alone and carries nothing from a session;
# transport/http.rs builds one only inside its test module. One more file is
# one more decision to take. A line is a use wherever it names one, called or
# not, and a `Held` under another name still mints through `::granted`.
decided="crates/crucible-app/src/agent_download.rs
crates/crucible-app/src/catalog_fetch.rs
crates/crucible-app/src/content_use.rs
crates/crucible-app/src/launching.rs
crates/crucible-auth/src/oauth/renewal.rs
crates/crucible-external-harnesses/src/conformance.rs
crates/crucible-provider/src/transport/http.rs
crates/crucible-update/src/command.rs
crates/crucible-update/src/release.rs"
built=$(git ls-files 'crates/*.rs' 'src/*.rs' |
    grep -v -E '(^|/)tests(\.rs|/)' |
    xargs grep -l -E '^[[:space:]]*([^/[:space:]].*)?(Http::new|::granted|Host::launch)\b' | sort)
if [[ -z "$built" ]]; then
    printf '    FAIL no file builds a vendor client; this check measured nothing\n'
    failed=1
elif [[ "$built" != "$decided" ]]; then
    diff <(printf '%s\n' "$decided") <(printf '%s\n' "$built") | sed 's/^/    /'
    printf '    FAIL the files building a vendor client changed; decide whether each is held\n'
    failed=1
fi

# A vendor on a shared wire supplies a dialect; the wire itself, and the tests
# that hold it, are every vendor's. A vendor's name there would be one vendor's
# case written into all of them, so it belongs in that vendor's dialect instead.
# Called with the wire's name, the names that may not appear, and the files.
wire_names_no_vendor() {
    local wire=$1 vendors=$2 shared named
    shift 2
    shared=$(git ls-files "$@")
    if [[ -z "$shared" ]]; then
        printf '    FAIL the shared %s module was not found; this check measured nothing\n' "$wire"
        failed=1
    elif named=$(printf '%s\n' "$shared" | xargs grep -n -i -E "$vendors"); then
        printf '%s\n' "$named" | sed 's/^/    /'
        printf '    FAIL the shared %s wire names a vendor; move it into the dialect\n' "$wire"
        failed=1
    fi
}

section "the shared Chat Completions wire names no vendor"
wire_names_no_vendor 'Chat Completions' \
    'moonshot|kimi|deepseek|\bzai\b|z\.ai|bigmodel|\bglm|qwen|dashscope|aliyun|\bmimo\b|xiaomi|minimax|mistral|\bmeta\b|muse|xai|grok' \
    'crates/crucible-provider/src/completions.rs' \
    'crates/crucible-provider/src/completions/*'

section "the shared Responses wire names no vendor"
# Its vendors, their products, and the one model whose turns go back as the
# items it answered with. `meta` is matched only as a word of its own: inside
# one it is `metadata`, which the cache code on this wire says on purpose, and
# a check that failed on that would be one people learn to read past.
wire_names_no_vendor 'Responses' \
    'openai|chatgpt|codex|astra|\bmeta\b|muse|xai|grok|moonshot|kimi|deepseek|\bzai\b|z\.ai|bigmodel|\bglm|qwen|dashscope|aliyun|\bmimo\b|xiaomi|minimax|mistral' \
    'crates/crucible-provider/src/responses.rs' \
    'crates/crucible-provider/src/responses/*'

section "the client contract names no vendor"
# Every front end and every route a conversation runs on speak this contract, so
# a vendor's name in it, a test's fixture included, would be one vendor's case
# written into what all of them share. Providers and agents reach it as names.
contract=$(git ls-files 'crates/crucible-client-api/src/*')
vendors='anthropic|claude|google|gemini|antigravity|openai|chatgpt|codex'
if [[ -z "$contract" ]]; then
    printf '    FAIL the client contract was not found; this check measured nothing\n'
    failed=1
elif named=$(printf '%s\n' "$contract" | xargs grep -n -i -E "$vendors"); then
    printf '%s\n' "$named" | sed 's/^/    /'
    printf '    FAIL the client contract names a vendor; give it a name no vendor owns\n'
    failed=1
fi

section "accepted screens"
# The whole-screen suite proves a capture matches its accepted picture. It
# cannot prove the picture is still the one a reviewer accepted, because a
# regenerated picture agrees with whatever drew it. This reads the manifest
# instead, and is the check a redrawn screen has to be explained to.
if ! python3 scripts/python/screen-baseline.py; then
    printf '    FAIL a terminal screen changed without scripts/screen-baseline.json saying so\n'
    failed=1
fi

# Both spellings, and the tests with the source. A call written
# `RecordedToolOutput::replayed(output, ..)` is the same call as
# `output.replayed(..)`, and a pin that only knew the dot form would be a pin
# anyone could walk past without meaning to. Occurrences rather than lines,
# because two calls on one line are two calls.
doors() {
    grep -rEoh --include='*.rs' "$1" "${@:2}" | wc -l
}

section "who may be sent a restricted result is decided once"
# A vendor's term keeping what it answered to its own models travels on the
# result, and `crucible_models::transfer` is where it is read. A caller that
# asked a provider what it restricts would be deciding the question again from a
# vendor's name, which is the branch the runner no longer has; tests may ask.
decider="crates/crucible-models/src/transfer.rs"
asks='(\.|::)restricts_results\('
# Comment lines are not callers: a documentation example may show the method.
askers=$(grep -rnE --include='*.rs' "$asks" crates src tests |
    grep -vE '^[^:]+:[0-9]+:[[:space:]]*//' |
    cut -d: -f1 | sort -u |
    grep -vE '(^|/)tests(/|\.rs$)|_tests\.rs$' || true)
if [[ "$askers" != "$decider" ]]; then
    while IFS= read -r file; do
        [[ -z "$file" || "$file" == "$decider" ]] && continue
        printf '    FAIL %s asks a provider what it restricts; only %s decides that\n' "$file" "$decider"
    done <<<"$askers"
    if ! grep -Fxq "$decider" <<<"$askers"; then
        printf '    FAIL %s no longer asks what a provider restricts; this check measured nothing\n' "$decider"
    fi
    failed=1
fi

# Keeping a restricted result where it is, for a recipient that reaches no model,
# is safe only because that recipient sends nothing anywhere. A provider that said
# so and still reached a model would be handed what its vendor may not see, so the
# one shipped stand-in is the only provider that says it. Counted by definition
# rather than by file: the trait's default, the transfer tests' provider and the
# runner's fake each write it once beside the stand-in, and a second definition in
# any of those files is as much a new provider saying it as one anywhere else.
stand_in="crates/crucible-provider/src/unavailable.rs"
expected=$(printf '%s:1\n' \
    crates/crucible-models/src/provider.rs \
    crates/crucible-models/src/transfer.rs \
    crates/crucible-runner/src/fake.rs \
    "$stand_in" | sort)
written=$(grep -rcE --include='*.rs' 'fn reaches_a_model\(' crates src tests |
    grep -vE ':0$' |
    grep -vE '(^|/)tests(/|\.rs:)|_tests\.rs:' | sort || true)
if [[ "$written" != "$expected" ]]; then
    printf '    FAIL only %s may say a provider reaches no model; reaches_a_model is written, by file and count:\n' "$stand_in"
    sed 's/^/        /' <<<"$written"
    printf '    and is expected once in each of:\n'
    sed 's/^/        /' <<<"$expected"
    failed=1
fi

section "the replay seam"
replay="crates/crucible-session/src/session/wire.rs"
opens='(\.|RecordedToolOutput::)replayed\('
elsewhere=$(grep -rlE --include='*.rs' "$opens" crates src tests | grep -Fxv "$replay" || true)
if [[ -n "$elsewhere" ]]; then
    while IFS= read -r file; do
        printf '    FAIL %s calls RecordedToolOutput::replayed; only %s may\n' "$file" "$replay"
    done <<<"$elsewhere"
    failed=1
fi
here=$(doors "$opens" "$replay")
if ((here != 1)); then
    printf '    FAIL %s calls RecordedToolOutput::replayed %d times; the replay is one call\n' "$replay" "$here"
    failed=1
fi

# The door the extraction opened. `RecordedToolOutput` lives in a crate that
# cannot name `Approved`, so the constructor that mints one with attachments
# cannot ask for the permission proof the live `with_attachments` requires. What
# stands in for the type is this: one caller, inside the conversion the live
# value walks out through, so an attachment still reaches a request only from a
# value the permission engine bound. Unlike the seam above there is no dot form
# to pin -- `recorded` takes no `self` -- and the bare name belongs to other
# types, so only qualified spellings are pinned: the type's own name, and
# `Self`, which is how a second door would be opened from inside the file that
# defines it, beside the builders already living there.
mints="crates/crucible-tools/src/tool.rs"
attaches='(RecordedToolOutput|Self)::recorded\('
elsewhere=$(grep -rlE --include='*.rs' "$attaches" crates src tests | grep -Fxv "$mints" || true)
if [[ -n "$elsewhere" ]]; then
    while IFS= read -r file; do
        printf '    FAIL %s calls RecordedToolOutput::recorded; only %s may\n' "$file" "$mints"
    done <<<"$elsewhere"
    failed=1
fi
here=$(doors "$attaches" "$mints")
if ((here != 1)); then
    printf '    FAIL %s calls RecordedToolOutput::recorded %d times; the recording is one call\n' "$mints" "$here"
    failed=1
fi

# The other half of the same seam. What a pruning cleared is held beside the
# transcript so a resumed screen can say it again, and Pruned::showed is the one
# door out of that side-table. A second caller is how text the model was told to
# stop being sent finds its way back into a request, which is the whole thing the
# side-table is shaped to prevent. The one file that defines and tests the type
# is left alone; the rest of its crate is not, because a door is no narrower for
# being opened by a neighbour.
reader="src/cli/converse/replaying.rs"
owner="crates/crucible-session/src/session/replay.rs"
reads='(\.|Pruned::)showed\('
elsewhere=$(grep -rlE --include='*.rs' "$reads" crates src tests |
    grep -Fxv "$reader" |
    grep -Fxv "$owner" || true)
if [[ -n "$elsewhere" ]]; then
    while IFS= read -r file; do
        printf '    FAIL %s reads Pruned::showed; only %s may\n' "$file" "$reader"
    done <<<"$elsewhere"
    failed=1
fi
here=$(doors "$reads" "$reader")
if ((here != 1)); then
    printf '    FAIL %s reads Pruned::showed %d times; the substitution is one call\n' "$reader" "$here"
    failed=1
fi

section "the path that is described, not opened"
# `Workspace::intended` hands back a plain path instead of a proof, and it
# resolves through the nearest *existing* ancestor — the one shape that must
# never be opened by name. The permission engine needs exactly that, because it
# describes a call rather than making one. The workspace being a crate of its
# own makes the call `pub`, and Cargo cannot say "public to one caller", so the pin
# says it here. The owning crate defines and tests it, as the pins above leave
# their owners.
asker="crates/crucible-tools/src/permissions/sensitivity.rs"
owner="crates/crucible-workspace/src/resolve.rs"
tests="crates/crucible-workspace/src/tests.rs"
asks='(\.|Workspace::|Self::)intended\('
elsewhere=$(grep -rlE --include='*.rs' "$asks" crates src tests |
    grep -Fxv "$asker" |
    grep -Fxv "$owner" |
    grep -Fxv "$tests" || true)
if [[ -n "$elsewhere" ]]; then
    while IFS= read -r file; do
        printf '    FAIL %s calls Workspace::intended; only %s may\n' "$file" "$asker"
    done <<<"$elsewhere"
    failed=1
fi
here=$(doors "$asks" "$asker")
if ((here != 1)); then
    printf '    FAIL %s calls Workspace::intended %d times; the question is asked once\n' "$asker" "$here"
    failed=1
fi

section "the file opened by walking, not by name"
# `Opened::named` opens a path the way the operating system resolves it, which
# is right for one the person at the keyboard typed in full and wrong for one a
# model reached: the workspace settled containment at an earlier instant, and
# only the descriptor walk behind `Opened::reached` proves the tree still agrees
# at the open.
owner="crates/crucible-attachments/src/lib.rs"
typed=(
    "crates/crucible-runner/src/runner/attachments.rs"
    "src/cli/converse/attaching.rs"
)
by_name='Opened::named\('
elsewhere=$(grep -rlE --include='*.rs' "$by_name" crates src tests |
    grep -Fxv "$owner" |
    grep -Fxv "${typed[0]}" |
    grep -Fxv "${typed[1]}" || true)
if [[ -n "$elsewhere" ]]; then
    while IFS= read -r file; do
        printf '    FAIL %s opens an attachment by name; a reached path takes the walk\n' "$file"
    done <<<"$elsewhere"
    failed=1
fi
# The counter-assertion the negative check cannot make: `attaching.rs` is
# allowed to open by name, so nothing above would notice its workspace arm
# turning into a second one. Each of these reaches for the walk exactly once.
by_walk='Opened::reached\('
for reader in crates/crucible-builtins/src/read.rs src/cli/converse/attaching.rs; do
    here=$(doors "$by_walk" "$reader")
    if ((here != 1)); then
        printf '    FAIL %s opens a workspace path through the walk %d times; it is opened once\n' "$reader" "$here"
        failed=1
    fi
done

section "every crate says what it is for"
# AGENTS.md sends a reader to the first line of each crate's `src/lib.rs` for the
# map of the workspace, so a crate that opens with anything else is missing from
# it: line 1 is `//! ` and at least three words.
crate_dirs=(crates/*/)
if ((${#crate_dirs[@]} == 0)); then
    printf '    FAIL no crate under crates/; this check read nothing\n'
    failed=1
fi
for dir in "${crate_dirs[@]}"; do
    lib="${dir}src/lib.rs"
    if [[ ! -f "$lib" ]]; then
        printf '    FAIL %s is missing; a crate says what it is for on its first line\n' "$lib"
        failed=1
        continue
    fi
    opening=""
    IFS= read -r opening <"$lib" || true
    if [[ ! "$opening" =~ ^//!\ [^[:space:]]+([[:space:]]+[^[:space:]]+){2} ]]; then
        printf '    FAIL %s: line 1 is not `//! ` and at least three words saying what the crate is for\n' "$lib"
        failed=1
    fi
done

member_manifests=(crates/*/Cargo.toml)
manifests=(Cargo.toml "${member_manifests[@]}")

section "crate layering"
# Cargo is asked which crates each crate takes. A reader of the manifests here
# sees only the spellings it was written for, and an edge spelled another way
# would pass unseen. Every manifest is handed over as well, and the reader refuses
# unless they are exactly the workspace's packages, because a crate Cargo does
# not count as a member is one whose edges it never describes. It also refuses a
# workspace that patches, replaces or overrides a dependency, or includes
# configuration that could, because Cargo names where such a dependency comes from
# only when resolving.
if ! python3 scripts/python/crate-edges.py --self-test; then
    printf '    FAIL the crate-edge reader failed its self-test\n'
    failed=1
fi
# Both ends of an edge are written the short way, so the allowed list reads as
# the layering rather than package names.
if ! edges=$(python3 scripts/python/crate-edges.py Cargo.toml "${manifests[@]}" | sed -E 's/(^| )crucible-/\1/g'); then
    printf '    FAIL the crate-edge reader gave no answer for Cargo.toml\n'
    failed=1
elif [[ -z "$edges" ]]; then
    printf '    FAIL no internal dependency edges found; this check measured nothing\n'
    failed=1
fi

# Every crate names each type it uses from its owner, or from the crate that
# hands it out; there is no facade that re-exports other crates' names
# wholesale, so an edge here is a dependency on a crate that owns or hands out
# what is named.
#
# `app` is where a run is composed, so it is the one crate that names concrete
# providers, tools, storage and sandboxes together. It names their owners
# directly, and never the broker, which is the command
# line's to install. `code extension` and `code mcp` are test-only edges: the
# integration tests drive those two crates, and nothing that ships names them,
# which the next section holds. `code tools` ships: the command line draws and
# asks about tool calls in that crate's words, and `bench-grep` and
# `bench-tools` lend the calls they time its tool worker, which the probe list
# below writes down.
#
# `client-api` is what a front end and the application say to each other, so it
# has one owner below it -- `types`, for the identity a session is resumed by --
# and two crates above it: `app`, which carries a request out, and the command
# line, which is one front end. The check after the list holds both ends.
#
# `runtime` is named by each crate whose contract hands back its future, each
# that implements one, and each that is stopped or steered by its controls.
# `extension runtime` is a test-only edge: a stand-in process in its tests
# implements `SandboxProcess`, whose stop hands back a `BoxFuture`.
# `storage` hands back the same type spelled out, because it names no workspace
# crate but `types`, and so it names no runtime.
# `auth` names it for `BoxFuture`, the shape a renewal's request is handed to
# the owner of renewals in.
#
# `http` is an HTTP client built for outgoing requests to share. It sends the
# headers a credential was applied to and hands its connector's work back as a
# runtime future, and it names nothing else in the workspace. `auth` sends
# every account login and renewal request through it. `sandbox-local` asks it
# which proxy, if any, carries a confined command's allowed traffic, so that
# traffic and crucible's own requests are routed by the same settings.
#
# `provider` names `tools` for the source contract its web adapters answer;
# `runner` names `tools`, `storage` and `sandbox` for what a tool is, what a turn
# is resumed from and what a confined process was allowed to do; `session` names
# `sandbox` for the records a resume reads a live backend out of.
# `code credentials` and `code storage` are test-only edges: the tests build
# fixtures from those values, and the command line names neither.
#
# `execution` is the contract every agent a conversation runs on answers, so it
# names `runtime` for the future an operation is awaited in and `types` for the
# turn a pending action belongs to, and nothing that runs a turn: a path from it
# to `provider`, `runner` or `app` would make one backend's machinery every
# backend's. `app execution` is the composition root putting the native runner
# behind that contract.
#
# `external-harnesses` supervises another vendor's agent as a child process: it
# names `execution` for the contract the child answers as, `sandbox` and
# `transport` for the confinement it starts under and the bounded frames over
# its pipes, `privacy` for its owner-only journal, and `runtime` and `types` for
# what it waits in and is identified by. `app external-harnesses` is the
# composition root launching one. `code external-harnesses` is a test-only
# edge: the whole-screen captures install its fake peer as an agent's program,
# and the command line names nothing of it.
#
# A drawer is a crate that lays one kind of block out for the terminal. It
# names `tui` alone, for the drawing contract it answers and the rows it
# lays out, so `tui-diff tui` is the whole of what the diff drawer takes,
# `tui-math tui` the whole of what the formula drawer takes, and
# `tui-mermaid tui` the whole of what the diagram drawer takes.
# `code tui-diff` ships: the command line draws a tool's change through the
# drawer that draws a diff in an answer, so the two cannot drift apart.
# `code tui-math` ships: the command line hands every renderer of a session
# the formula drawer, so math in an answer is drawn as text.
# `code tui-mermaid` ships: the command line hands every renderer of a
# session the diagram drawer, so a mermaid fence in an answer is drawn as text.
# `code raster` ships: the command line draws a diagram's picture to pixels
# and a PNG for a terminal that confirmed it can show one, the drawing probe
# times a diagram's picture rasterised and encoded as it is shown, and the
# tests hold the font the raster draws with to the characters a drawer lets
# into a picture. A drawer names no raster type; it hands an SVG to whatever
# composes it.
# `app attachments` and `app raster` ship: an image a turn named is read for a
# front end by the application, under the permission engine's proof, through
# the bounded open a prompt's attachment is read with, and decoded and encoded
# again as a PNG under the raster's ceilings and its one decode slot.
allowed='code app
code attachments
code auth
code client-api
code config
code context
code credentials
code extension
code external-harnesses
code mcp
code models
code privacy
code provider
code raster
code registry
code update
code runner
code runtime
code sandbox
code session
code builtins
code sandbox-broker
code sandbox-local
code storage
code tools
code tui
code tui-diff
code tui-math
code tui-mermaid
code types
code workspace
app agents
app attachments
app auth
app builtins
app client-api
app config
app context
app credentials
app execution
app extension
app external-harnesses
app http
app mcp
app models
app privacy
app provider
app raster
app registry
app runner
app runtime
app sandbox
app sandbox-local
app session
app tools
app types
app update
app workspace
agents models
agents tools
agents types
attachments types
attachments workspace
client-api types
auth credentials
auth http
auth privacy
auth runtime
auth types
config models
config sandbox
config tools
config types
config workspace
context models
context tools
context types
context workspace
credentials types
execution runtime
execution types
models credentials
models runtime
models types
extension registry
extension runtime
extension sandbox
extension transport
extension types
external-harnesses execution
external-harnesses privacy
external-harnesses runtime
external-harnesses sandbox
external-harnesses transport
external-harnesses types
http credentials
http runtime
mcp runtime
mcp sandbox
mcp tools
mcp transport
mcp types
provider credentials
provider http
provider models
provider runtime
provider tools
provider types
runner agents
runner attachments
runner context
runner models
runner registry
runner runtime
runner sandbox
runner storage
runner tools
runner types
runner workspace
session privacy
session runtime
session sandbox
session storage
session tools
session types
session workspace
sandbox runtime
sandbox storage
sandbox types
sandbox workspace
sandbox-local http
sandbox-local privacy
sandbox-local runtime
sandbox-local sandbox
sandbox-local sandbox-broker
sandbox-local storage
sandbox-local types
sandbox-local workspace
storage types
tools registry
tools runtime
tools sandbox
tools storage
tools types
tools workspace
transport runtime
transport sandbox
transport types
tui-diff tui
tui-math tui
tui-mermaid tui
update http
update privacy
update runtime
update types
builtins attachments
builtins runtime
builtins sandbox
builtins tools
builtins types
builtins workspace'
# Test-support edges are kept apart from the list above. The test-only edges in
# that list are ones the layering would let shipped code take as well; an edge
# here is one it would not, because a test's need is never permission for code
# that ships. `builtins sandbox-local` is how the tools' tests get one machine's
# confinement to run a command under, and `external-harnesses sandbox-local`
# is how its tests launch the fake peer under the same; the check at the end
# of this section holds each of these out of every table a build that ships
# resolves, reading the manifest under `crates/`, so each names a member crate, not the root.
test_support='builtins sandbox-local
external-harnesses sandbox-local'
while IFS= read -r edge; do
    [[ -z "$edge" ]] && continue
    if ! grep -Fxq "$edge" <<<"$allowed" && ! grep -Fxq "$edge" <<<"$test_support"; then
        printf '    FAIL dependency edge %s is outside the workspace layering\n' "$edge"
        failed=1
    fi
done <<<"$edges"
# Each list is the graph as well as the rule, so a line no manifest takes any
# more is taken out with the dependency it stood for: a reader learns the crate
# model from it, and a line naming an edge that is gone, or a crate that is,
# teaches one that is not there.
for list in allowed test_support; do
    while IFS= read -r edge; do
        [[ -z "$edge" ]] && continue
        if ! grep -Fxq "$edge" <<<"$edges"; then
            printf '    FAIL the %s list names %s, which no manifest takes; take the line out with the dependency\n' "${list/_/-}" "$edge"
            failed=1
        fi
    done <<<"${!list}"
done
# The list is a layering only while no crate can reach itself through it.
# Cargo refuses a cycle among the edges declared today, not one the list would
# let a later manifest complete.
if ! python3 -c '
import sys

taken = {}
for line in sys.stdin.read().splitlines():
    words = line.split()
    if len(words) != 2:
        print("    FAIL the allowed list has a line that is not one edge: %r" % line)
        sys.exit(1)
    taken.setdefault(words[0], []).append(words[1])

state = {}

def visit(crate, path):
    state[crate] = "open"
    for dependency in taken.get(crate, []):
        if state.get(dependency) == "open":
            loop = path[path.index(dependency):] + [dependency]
            print("    FAIL the allowed list lets crucible-%s reach itself: %s" % (dependency, " -> ".join(loop)))
            sys.exit(1)
        if dependency not in state:
            visit(dependency, path + [dependency])
    state[crate] = "closed"

for crate in list(taken):
    if crate not in state:
        visit(crate, [crate])
' <<<"$allowed"; then
    failed=1
fi
# `crucible-core` was the facade other crates reached names through. Its names
# now live with the crates that own them, and a package by that name is the
# facade coming back.
if ! packages=$(cargo metadata --no-deps --offline --format-version 1 --color never --manifest-path Cargo.toml 2>/dev/null |
    python3 -c 'import json, sys; print("\n".join(p["name"] for p in json.load(sys.stdin)["packages"]))') ||
    [[ -z "$packages" ]]; then
    printf '    FAIL cargo named no workspace package; this check measured nothing\n'
    failed=1
elif grep -Fxq crucible-core <<<"$packages"; then
    printf '    FAIL the workspace has a crucible-core package; each name lives with the crate that owns it\n'
    failed=1
fi
# Tighter than the allowed-edge list above for these crates, and for
# crucible-runtime tighter than the architecture's maximum: giving one of them
# a workspace dependency is a decision to take here rather than a line to add.
for crate in privacy registry runtime sandbox-broker tui types workspace; do
    if grep -qE "^$crate " <<<"$edges"; then
        printf '    FAIL crucible-%s must not depend on another workspace crate\n' "$crate"
        failed=1
    fi
done

# The client contract is what may leave the process, so no engine type may
# become reachable from it, and nothing the engine is made of may come to depend
# on how a front end spells a request. The list above already says so; this
# says it as a rule, so that adding a line there is not all it takes.
while IFS= read -r edge; do
    [[ -z "$edge" ]] && continue
    case "$edge" in
        'client-api types' | 'app client-api' | 'code client-api') ;;
        'client-api '*)
            printf '    FAIL crucible-client-api depends on crucible-%s; it may name crucible-types alone\n' "${edge#client-api }"
            failed=1
            ;;
        *' client-api')
            printf '    FAIL crucible-%s depends on crucible-client-api; only the application and a front end may\n' "${edge% client-api}"
            failed=1
            ;;
    esac
done <<<"$edges"
if ! grep -Fxq 'client-api types' <<<"$edges" || ! grep -Fxq 'app client-api' <<<"$edges"; then
    printf '    FAIL the client contract is not between the application and crucible-types; this check measured nothing\n'
    failed=1
fi

# A test-support edge never justifies a shipped one. A tool names the sandbox
# service contract; naming one machine's answer to it in a table that ships is
# how that distinction would quietly disappear. Every such table counts, not
# only `[dependencies]`: a build script that pulls a backend in ships it too.
# Cargo answers which tables those are, so this section runs `cargo`, and it
# asks manifests whose answer is known as well as the one that matters. Only 3
# is a clean answer, because 1 is also what a crashed reader exits with.
if ! python3 scripts/python/shipped-edge.py --self-test; then
    printf '    FAIL the shipped-edge check failed its self-test\n'
    failed=1
fi
while read -r crate dependency; do
    [[ -z "$crate" ]] && continue
    python3 scripts/python/shipped-edge.py "crates/crucible-$crate/Cargo.toml" "crucible-$dependency"
    case $? in
        0)
            printf '    FAIL crucible-%s must reach crucible-%s only as a dev-dependency\n' "$crate" "$dependency"
            failed=1
            ;;
        3) ;;
        *)
            printf '    FAIL the shipped-edge check gave no answer for crates/crucible-%s/Cargo.toml\n' "$crate"
            failed=1
            ;;
    esac
done <<<"$test_support"

section "a test build's sandbox state stays out of a release"
# `per-checkout-state` names the Linux sandbox's state directory after the
# checkout a test build was compiled from, so that two checkouts testing at once
# keep apart. What ships uses the directory the security documentation names,
# and a build that turned the feature on would move every user's state. This
# holds the manifests to that: no table Cargo resolves for a build that ships
# may turn the feature on. A release command that asks for it itself, with
# `--features`, flags or configuration, is not something a manifest says, and
# is not read here.
#
# Resolver 2 and later resolve dev-dependencies only for tests, benches and
# examples; resolver 1 folds their features into every build. So the root
# manifest must name its resolver, and name 2 or later. The feature may then be
# turned on by a dev-dependency and nothing else: not by a normal or build
# dependency, under any target, not by the workspace table a member inherits
# from, and not by a feature of any package, the crate's own `default` included.
# Cargo is asked for the manifests as it reads them, with every inherited line
# folded in; the resolver, which it does not describe, is read from the root
# manifest it names. Every package that takes the crate turns the feature on
# for its own tests, because a narrow `cargo test -p` of it builds no other
# package's dev-dependencies. A narrow run of the crate's own integration tests
# cannot, since a crate that took itself would be an edge, and passes
# `--features per-checkout-state` instead.
sandbox_state=$(cargo metadata --no-deps --offline --format-version 1 --color never --manifest-path Cargo.toml 2>/dev/null |
    python3 -c '
import json, os, sys, tomllib

OWNER, FEATURE = "crucible-sandbox-local", "per-checkout-state"
described = json.load(sys.stdin)
packages = described["packages"]
with open(os.path.join(described["workspace_root"], "Cargo.toml"), "rb") as source:
    root = tomllib.load(source)
resolvers = [table["resolver"] for table in (root.get("workspace", {}), root.get("package", {})) if "resolver" in table]
if not resolvers:
    print(f"the root Cargo.toml names no resolver, so nothing says a release build leaves out {FEATURE}")
for resolver in resolvers:
    if not (isinstance(resolver, str) and resolver.isdigit() and int(resolver) >= 2):
        print(f"the workspace resolver is {resolver!r}; before 2, a release build takes the {FEATURE} a dev-dependency turns on")
owner = [package for package in packages if package["name"] == OWNER]
if len(owner) != 1 or FEATURE not in owner[0]["features"]:
    sys.exit(0)
tested = 0
for package in packages:
    name = package["name"]
    keys, testing = set(), False
    for dependency in package["dependencies"]:
        if dependency["name"] != OWNER:
            continue
        keys.add(dependency.get("rename") or dependency["name"])
        if FEATURE not in dependency["features"]:
            continue
        kind = dependency["kind"] or "normal"
        if kind == "dev":
            testing = True
        else:
            print(f"{name} turns on {FEATURE} in a {kind} dependency, which a release build resolves")
    for feature, enables in package["features"].items():
        if name == OWNER:
            named = feature != FEATURE and FEATURE in enables
        else:
            named = any(f"{key}{joint}{FEATURE}" in enables for key in keys for joint in ("/", "?/"))
        if named:
            print(f"{name} turns on {FEATURE} through its feature {feature}, which a release build can ask for")
    if keys and name != OWNER:
        if testing:
            tested += 1
        else:
            print(f"{name} takes {OWNER} and its tests do not turn on {FEATURE}; they would share the state of every checkout")
if tested:
    print("measured")
')
if ! grep -Fxq measured <<<"$sandbox_state"; then
    printf '    FAIL crucible-sandbox-local was not found declaring per-checkout-state and a package turning it on for its tests; this check measured nothing\n'
    failed=1
fi
while IFS= read -r line; do
    [[ -z "$line" || "$line" == measured ]] && continue
    printf '    FAIL %s\n' "$line"
    failed=1
done <<<"$sandbox_state"

section "a drawer's test helpers stay out of a release"
# `crucible-tui`'s `testing` feature carries the fit sweep's widths and rooms,
# `dump` and the fit check, and the corpus of answers with the helpers that
# read one through the reader, which a drawer crate's tests check a drawing
# with.
# What ships draws through the contract alone, so no table Cargo resolves for a
# build that ships may turn the feature on: not a normal or build dependency,
# under any target, not the workspace table a member inherits from, and not a
# feature of any package, `crucible-tui`'s own `default` included. A
# dev-dependency may, and one must, or nothing here was measured. The resolver
# that keeps a dev-dependency's features out of a release is held by the
# section on the sandbox's test state above.
drawer_tests=$(cargo metadata --no-deps --offline --format-version 1 --color never --manifest-path Cargo.toml 2>/dev/null |
    python3 -c '
import json, sys

OWNER, FEATURE = "crucible-tui", "testing"
packages = json.load(sys.stdin)["packages"]
owner = [package for package in packages if package["name"] == OWNER]
if len(owner) != 1 or FEATURE not in owner[0]["features"]:
    sys.exit(0)
tested = 0
for package in packages:
    name = package["name"]
    keys = set()
    for dependency in package["dependencies"]:
        if dependency["name"] != OWNER:
            continue
        keys.add(dependency.get("rename") or dependency["name"])
        if FEATURE not in dependency["features"]:
            continue
        kind = dependency["kind"] or "normal"
        if kind == "dev":
            tested += 1
        else:
            print(f"{name} turns on {OWNER}/{FEATURE} in a {kind} dependency, which a release build resolves")
    for feature, enables in package["features"].items():
        if name == OWNER:
            named = feature != FEATURE and FEATURE in enables
        else:
            named = any(f"{key}{joint}{FEATURE}" in enables for key in keys for joint in ("/", "?/"))
        if named:
            print(f"{name} turns on {OWNER}/{FEATURE} through its feature {feature}, which a release build can ask for")
if tested:
    print("measured")
')
if ! grep -Fxq measured <<<"$drawer_tests"; then
    printf '    FAIL crucible-tui was not found declaring testing and a package turning it on for its tests; this check measured nothing\n'
    failed=1
fi
while IFS= read -r line; do
    [[ -z "$line" || "$line" == measured ]] && continue
    printf '    FAIL %s\n' "$line"
    failed=1
done <<<"$drawer_tests"

section "a drawer or raster crate reaches no network"
# A drawer lays out text the model wrote, and the raster crate decodes and
# rasterises what a drawer or a file hands it: hostile input, read on the
# drawing thread, that must open nothing beyond itself. Their tests show the
# corpus drawn in a child process printing nothing; this holds what each can
# reach. Cargo is asked for each crate's normal dependency graph on every
# target, and no package in it may be an HTTP, TLS or socket client, or an
# async runtime that brings one, from the list below. One row per crate: each
# new drawer or raster crate adds its own when it is added to the workspace.
# Cargo reads the graph offline from the locked sources, so they must be
# present (`cargo fetch --locked`, which the policy job runs first); without
# them nothing is described, and that fails rather than passing.
#
# `mio` is the terminal's input poller, reached through `crucible-tui`, whose
# contract every drawer implements; it is allowed there and nowhere nearer, so
# a crate that takes it itself, where its sockets would be one call away, fails.
offline_crates='crucible-tui-diff
crucible-tui-math
crucible-tui-mermaid
crucible-raster'
network_clients=' async-io async-net async-std attohttpc curl curl-sys h2 h3 hyper hyper-util isahc native-tls openssl quinn reqwest rustls smol socket2 surf tokio tokio-tungstenite tungstenite ureq '
graphs=0
while IFS= read -r crate; do
    [[ -z "$crate" ]] && continue
    if ! graph=$(cargo tree -p "$crate" -e normal --target all --offline --color never --prefix depth -f '{p}' 2>/dev/null) ||
        [[ -z "$graph" ]]; then
        printf '    FAIL cargo tree could not describe %s; nothing says what it reaches\n' "$crate"
        failed=1
        continue
    fi
    graphs=$((graphs + 1))
    while read -r depth package; do
        if [[ "$network_clients" == *" $package "* ]]; then
            printf '    FAIL %s reaches %s, a network client, through its normal dependencies\n' "$crate" "$package"
            failed=1
        elif [[ "$package" == mio && "$depth" == 1 ]]; then
            printf '    FAIL %s takes mio itself, rather than through the terminal crate it draws for\n' "$crate"
            failed=1
        fi
    done < <(sed -E 's/^([0-9]+)([^ ]+).*/\1 \2/' <<<"$graph" | sort -s -n -k1,1 | sort -s -u -k2,2)
done <<<"$offline_crates"
if ((graphs == 0)); then
    printf '    FAIL no drawer or raster crate was described; this check measured nothing\n'
    failed=1
fi

section "the agents a test build starts stay out of a release"
# A test of the whole program runs the binary over agents this release does not
# ship, or over none, by naming them in one variable that `crucible-app`'s
# `proof` module reads, and over a catalog it serves by naming that in a second.
# A build that ships must have no reader of either, so each name is allowed only
# where it is read and in the whole-screen cases that set it, the module is
# compiled only under `proof`, and `proof` is turned on the
# way `per-checkout-state` is above: by a dev-dependency and by nothing a
# release build resolves. Its own one edge, to the fake peer's `proof`, is the
# only feature it may turn on.
#
# The agent catalog's test signer is the same kind of seam: a catalog it signs
# verifies under a key it minted, so a build that carried it would hand out a
# key that is not the catalog owner's. Its module is declared only under the
# harness crate's own `proof`, and that feature is turned on by a
# dev-dependency or by the application's `proof` above, and by nothing else.
seam_reader="crates/crucible-app/src/proof.rs"
for seam_name in CRUCIBLE_CODE_PROOF_REGISTRY CRUCIBLE_CODE_PROOF_CATALOG; do
    named=$(grep -rlF --include='*.rs' "$seam_name" crates src tests || true)
    if ! grep -Fxq "$seam_reader" <<<"$named"; then
        printf '    FAIL %s does not read %s; this check measured nothing\n' "$seam_reader" "$seam_name"
        failed=1
    fi
    while IFS= read -r file; do
        [[ -z "$file" || "$file" == "$seam_reader" || "$file" == tests/whole_screen/* ]] && continue
        printf '    FAIL %s names %s; only %s and tests/whole_screen/ may\n' "$file" "$seam_name" "$seam_reader"
        failed=1
    done <<<"$named"
done
for seam in "crates/crucible-app/src/lib.rs proof" \
    "crates/crucible-external-harnesses/src/catalog/mod.rs fixture"; do
    seam_root=${seam% *}
    seam_module=${seam#* }
    declared=$(grep -nE "^[[:space:]]*pub mod ${seam_module};" "$seam_root" || true)
    if [[ $(grep -c . <<<"$declared") -ne 1 ]]; then
        printf '    FAIL %s declares pub mod %s; %d times, not once\n' "$seam_root" "$seam_module" "$(grep -c . <<<"$declared")"
        failed=1
    else
        line=${declared%%:*}
        if [[ "$(sed -n "$((line - 1))p" "$seam_root")" != '#[cfg(feature = "proof")]' ]]; then
            printf '    FAIL %s:%s declares pub mod %s; without #[cfg(feature = "proof")] on the line above\n' "$seam_root" "$line" "$seam_module"
            failed=1
        fi
    fi
done
proof_feature=$(cargo metadata --no-deps --offline --format-version 1 --color never --manifest-path Cargo.toml 2>/dev/null |
    python3 -c '
import json, sys

OWNER, FEATURE = "crucible-app", "proof"
ALLOWED = {"crucible-external-harnesses/proof"}
packages = json.load(sys.stdin)["packages"]
owner = [package for package in packages if package["name"] == OWNER]
if len(owner) != 1 or FEATURE not in owner[0]["features"]:
    sys.exit(0)
for enabled in owner[0]["features"][FEATURE]:
    if enabled not in ALLOWED:
        print(f"{OWNER}/{FEATURE} turns on {enabled}; it may turn on only {sorted(ALLOWED)}")
tested = 0
for package in packages:
    name = package["name"]
    keys = set()
    for dependency in package["dependencies"]:
        if dependency["name"] != OWNER:
            continue
        keys.add(dependency.get("rename") or dependency["name"])
        if FEATURE not in dependency["features"]:
            continue
        kind = dependency["kind"] or "normal"
        if kind == "dev":
            tested += 1
        else:
            print(f"{name} turns on {OWNER}/{FEATURE} in a {kind} dependency, which a release build resolves")
    for feature, enables in package["features"].items():
        if name == OWNER:
            named = feature != FEATURE and FEATURE in enables
        else:
            named = any(f"{key}{joint}{FEATURE}" in enables for key in keys for joint in ("/", "?/"))
        if named:
            print(f"{name} turns on {OWNER}/{FEATURE} through its feature {feature}, which a release build can ask for")
if tested:
    print("measured")
')
if ! grep -Fxq measured <<<"$proof_feature"; then
    printf '    FAIL crucible-app was not found declaring proof and a package turning it on for its tests; this check measured nothing\n'
    failed=1
fi
while IFS= read -r line; do
    [[ -z "$line" || "$line" == measured ]] && continue
    printf '    FAIL %s\n' "$line"
    failed=1
done <<<"$proof_feature"
signer_feature=$(cargo metadata --no-deps --offline --format-version 1 --color never --manifest-path Cargo.toml 2>/dev/null |
    python3 -c '
import json, sys

OWNER, FEATURE = "crucible-external-harnesses", "proof"
# The one feature that may turn it on, itself turned on only for tests above.
ALLOWED = {("crucible-app", "proof")}
packages = json.load(sys.stdin)["packages"]
owner = [package for package in packages if package["name"] == OWNER]
if len(owner) != 1 or FEATURE not in owner[0]["features"]:
    sys.exit(0)
tested = 0
for package in packages:
    name = package["name"]
    keys = set()
    for dependency in package["dependencies"]:
        if dependency["name"] != OWNER:
            continue
        keys.add(dependency.get("rename") or dependency["name"])
        if FEATURE not in dependency["features"]:
            continue
        kind = dependency["kind"] or "normal"
        if kind == "dev":
            tested += 1
        else:
            print(f"{name} turns on {OWNER}/{FEATURE} in a {kind} dependency, which a release build resolves")
    for feature, enables in package["features"].items():
        if name == OWNER:
            named = feature != FEATURE and FEATURE in enables
        else:
            named = any(f"{key}{joint}{FEATURE}" in enables for key in keys for joint in ("/", "?/"))
        if named and (name, feature) not in ALLOWED:
            print(f"{name} turns on {OWNER}/{FEATURE} through its feature {feature}, which a release build can ask for")
if tested:
    print("measured")
')
if ! grep -Fxq measured <<<"$signer_feature"; then
    printf '    FAIL crucible-external-harnesses was not found declaring proof and a package turning it on for its tests; this check measured nothing\n'
    failed=1
fi
while IFS= read -r line; do
    [[ -z "$line" || "$line" == measured ]] && continue
    printf '    FAIL %s\n' "$line"
    failed=1
done <<<"$signer_feature"

section "the colour probe's stand-in engine stays out of a release"
# The colour-on memory probe measures a session that keeps sixteen math
# pictures on any runner, TeX or none, so `scripts/sh/bench.sh` builds a copy of
# `crucible` whose engine answers every formula with one kept picture. That
# copy comes from the root package's one bench-only feature, and a build that
# shipped with it would draw every user's formulas as the same picture. So the
# feature is held as the `proof` seam is above: the root package declares it
# and turns nothing else on with it, no `default` and no other feature of any
# package names it, no dependency asks for it, and no workflow or script but
# `bench.sh`, which asks for it, and this check names it. `release.yml` may not
# build with every feature on, which would turn it on without naming it. The
# selection that reads it is `src/cli/math_engine.rs`'s, and no other Rust file
# may name it, so no test can be gated on it. A check that finds no reader or
# no declaration measured nothing and fails.
stand_in_feature=bench-math-stand-in
stand_in_reader="src/cli/math_engine.rs"
if ! grep -qF "$stand_in_feature" "$stand_in_reader"; then
    printf '    FAIL %s does not name %s; this check measured nothing\n' "$stand_in_reader" "$stand_in_feature"
    failed=1
fi
while IFS= read -r file; do
    [[ -z "$file" || "$file" == "$stand_in_reader" ]] && continue
    printf '    FAIL %s names %s; only %s may, so no test is gated on it\n' "$file" "$stand_in_feature" "$stand_in_reader"
    failed=1
done < <(git ls-files -z -- '*.rs' | xargs -0 grep -lF "$stand_in_feature" -- 2>/dev/null || true)
while IFS= read -r file; do
    [[ -z "$file" || "$file" == scripts/sh/bench.sh || "$file" == scripts/sh/repo-checks.sh ]] && continue
    printf '    FAIL %s names %s; only scripts/sh/bench.sh asks for it\n' "$file" "$stand_in_feature"
    failed=1
done < <(git ls-files -z -- .github/workflows scripts | xargs -0 grep -lF "$stand_in_feature" -- 2>/dev/null || true)
if grep -nE -- '--all-features' .github/workflows/release.yml >/dev/null; then
    printf '    FAIL .github/workflows/release.yml builds with --all-features, which turns on %s\n' "$stand_in_feature"
    failed=1
fi
stand_in_manifests=$(cargo metadata --no-deps --offline --format-version 1 --color never --manifest-path Cargo.toml 2>/dev/null |
    python3 -c '
import json, sys

OWNER, FEATURE = "crucible-code", "bench-math-stand-in"
packages = json.load(sys.stdin)["packages"]
owner = [package for package in packages if package["name"] == OWNER]
if len(owner) != 1 or FEATURE not in owner[0]["features"]:
    sys.exit(0)
for enabled in owner[0]["features"][FEATURE]:
    print(f"{OWNER}/{FEATURE} turns on {enabled}; it changes the root package alone")
for package in packages:
    name = package["name"]
    keys = set()
    for dependency in package["dependencies"]:
        if dependency["name"] != OWNER:
            continue
        keys.add(dependency.get("rename") or dependency["name"])
        if FEATURE in dependency["features"]:
            kind = dependency["kind"] or "normal"
            print(f"{name} turns on {OWNER}/{FEATURE} in a {kind} dependency")
    for feature, enables in package["features"].items():
        if name == OWNER:
            named = feature != FEATURE and FEATURE in enables
        else:
            named = any(f"{key}{joint}{FEATURE}" in enables for key in keys for joint in ("/", "?/"))
        if named:
            print(f"{name} turns on {OWNER}/{FEATURE} through its feature {feature}, which a release build can ask for")
print("measured")
')
if ! grep -Fxq measured <<<"$stand_in_manifests"; then
    printf '    FAIL the root package was not found declaring %s; this check measured nothing\n' "$stand_in_feature"
    failed=1
fi
while IFS= read -r line; do
    [[ -z "$line" || "$line" == measured ]] && continue
    printf '    FAIL %s\n' "$line"
    failed=1
done <<<"$stand_in_manifests"

section "performance.yml partitions every default bench.sh probe once"
# `performance.yml` splits `scripts/sh/bench.sh` across parallel matrix cells
# and recombines their JSON reports in canonical probe order. Both sides must
# stay in sync with `bench.sh`'s `BUDGETS` and `NAMED_ONLY` registries so adding
# or renaming a probe can never silently drop a budget from CI.
perf_partition=$(python3 - <<'PY'
import ast
import pathlib
import re

bench = pathlib.Path("scripts/sh/bench.sh").read_text(encoding="utf-8")
workflow = pathlib.Path(".github/workflows/performance.yml").read_text(encoding="utf-8")

budgets_block = re.search(r"readonly BUDGETS=\((.*?)\n\)", bench, re.S)
named_only_block = re.search(r"readonly NAMED_ONLY=\(([^)]*)\)", bench)
stand_in_match = re.search(r"readonly STAND_IN_PROBE=([^\s]+)", bench)
if not budgets_block or not named_only_block or not stand_in_match:
    print("scripts/sh/bench.sh did not declare BUDGETS, NAMED_ONLY and STAND_IN_PROBE; this check measured nothing")
    raise SystemExit(0)

named_only = set(named_only_block.group(1).split())
stand_in_probe = stand_in_match.group(1)
budgets = re.findall(r'"([^"|]+)\|([^"|]+)\|[^"]*"', budgets_block.group(1))
expected = [(mode, probe) for mode, probe in budgets if mode not in named_only]
if not expected:
    print("scripts/sh/bench.sh declared no default BUDGETS entries; this check measured nothing")
    raise SystemExit(0)

cells = re.findall(
    r"^\s*-\s+group:\s*([^\s]+)\n(?:^\s+\w+:.*\n)*?^\s+modes:\s*([^\n]+)",
    workflow,
    re.M,
)
groups_match = re.search(r"^\s*groups\s*=\s*(\[[^\]]+\])", workflow, re.M)
order_match = re.search(r"^\s*order\s*=\s*(\[[^\]]+\])", workflow, re.M)
if not cells or not groups_match or not order_match:
    print(".github/workflows/performance.yml did not declare matrix groups/modes and combiner groups/order; this check measured nothing")
    raise SystemExit(0)

matrix_groups = [group for group, _ in cells]
combiner_groups = ast.literal_eval(groups_match.group(1))
combiner_order = ast.literal_eval(order_match.group(1))

if combiner_groups != matrix_groups:
    print(f".github/workflows/performance.yml combiner groups {combiner_groups} != matrix groups {matrix_groups}")

expected_probes = [probe for _, probe in expected]
if combiner_order != expected_probes:
    print(
        ".github/workflows/performance.yml combiner order disagrees with scripts/sh/bench.sh default BUDGETS; "
        "update performance.yml to match bench.sh"
    )

def matches(req, mode, probe):
    if req == mode:
        return True
    if req == "mem-plain" and probe == "bench-session-rss":
        return True
    if req == "mem-colour" and probe == stand_in_probe:
        return True
    return False

covered = {probe: [] for _, probe in expected}
for group, modes_text in cells:
    for req in modes_text.split():
        matched = [probe for mode, probe in expected if matches(req, mode, probe)]
        if not matched:
            print(f".github/workflows/performance.yml cell {group} mode {req!r} matches no default probe in scripts/sh/bench.sh")
        for probe in matched:
            covered[probe].append(group)

for probe, owners in covered.items():
    if len(owners) != 1:
        print(f"probe {probe} is covered by {len(owners)} performance.yml matrix cells ({owners}); expected exactly 1")

print("measured")
PY
)
if ! grep -Fxq measured <<<"$perf_partition"; then
    printf '    FAIL performance.yml/bench.sh agreement check produced no measurement\n'
    failed=1
fi
while IFS= read -r line; do
    [[ -z "$line" || "$line" == measured ]] && continue
    printf '    FAIL %s\n' "$line"
    failed=1
done <<<"$perf_partition"

section "the external route is removable"
# Running a conversation on an installed agent is one route a release can drop
# by deleting what it adds, so every tracked file that names it is one this list
# marks removable, whole or in the route's part. The names are the harness crate
# and its fake peer, the ACP Registry, the configuration's `externalAgent`
# access with its `ExternalAgent` type and `externalAgents` block, and the
# `agent:` content-use routes. A driver's bare name is not one, since native
# code names the vendor's models. A listed `.rs` file brings its `tests.rs` and
# `tests/` along, and an entry no tracked file matches fails, so the list stays
# the one a removal reads. `CHANGELOG.md` is the one exception: a release's
# history names the route and is not removed with it.
removable=(
    crates/crucible-external-harnesses
    # The ACP Registry source, the streamed survey, the receipt's probe record
    # and the bzip2 reader are the crate's, named here so a removal reads them.
    crates/crucible-external-harnesses/src/catalog/registry.rs
    crates/crucible-external-harnesses/src/release/unpack.rs
    crates/crucible-external-harnesses/src/store/mod.rs
    # The application's route: the backends, the launch, the turn and its
    # translation, the accounts, the test build's registry, the `agent:` rows,
    # the writes, the start-up arm, the switch, and the refusals they raise.
    crates/crucible-app/src/{access,backends,launching,external,outside,own_program,probing}.rs
    crates/crucible-app/src/launching/{discovery,keyed,own,terminal}.rs
    crates/crucible-app/src/own_program/trying.rs
    crates/crucible-app/src/{proof,content_use,remember,startup,switching}.rs
    crates/crucible-app/src/{conversation,error,lib,client}.rs
    crates/crucible-app/src/client/{accounts,performing,reading}.rs
    crates/crucible-app/src/proof/accounts.rs
    crates/crucible-app/src/doctor.rs crates/crucible-app/src/providers/tests.rs
    # The install of an agent's pinned release and the command that runs it.
    crates/crucible-app/src/installing.rs src/cli.rs src/cli/agents.rs
    # The fetch of the catalog of agents a release may be installed from.
    crates/crucible-app/src/catalog_fetch.rs
    # The gate that runs the preload an npm agent starts under on a real Node.
    scripts/python/validate-node-preload.py
    # The agents door and the download of the releases it installs.
    crates/crucible-app/src/client/agents.rs crates/crucible-app/src/agent_download.rs
    crates/crucible-app/src/client/agents/trying.rs
    crates/crucible-app/tests/headless/agents.rs
    crates/crucible-app/tests/headless/agents/{adding,npm,own_sign_in,piped,registry,shipped_hold,uvx}.rs
    crates/crucible-app/tests/headless.rs crates/crucible-app/tests/headless/external.rs
    crates/crucible-app/tests/headless/external/{catalog_hold,choosing,refusing,routing,session,stopping,unlaunchable}.rs
    crates/crucible-app/Cargo.toml
    # The configuration's access variant and block, their rows and checks.
    crates/crucible-config/src/{lib,shape,remember,error,settings}.rs
    crates/crucible-config/src/settings/access.rs crates/crucible-config/src/shape/rows/tests.rs
    crates/crucible-config/src/document/check.rs
    schema/crucible-code-schema.json
    # The client contract's account commands and their variants.
    crates/crucible-client-api/src/{command,outcome,pending,snapshot,wire,tests}.rs
    # The terminal's choosers, the /agents list and the agent screen it opens,
    # the client part that carries out the agent move /login is handed back,
    # and the whole-screen cases over them with the screens of an agent
    # installed from a test catalog.
    src/cli/converse/command/{agents,login,logout}.rs src/cli/converse/command.rs
    src/cli/client.rs
    src/cli/converse/command/login/sign_in.rs src/cli/converse/command/login/sign_in/tests.rs
    tests/whole_screen/{agents,main,providers,watched}.rs scripts/screen-baseline.json
    tests/whole_screen/snapshots/whole_screen__agents__*.snap
    tests/whole_screen/snapshots/whole_screen__a_slash_{opens_the_command_list_above_the_box,typed_mid_turn_opens_the_command_list}.snap
    Cargo.toml Cargo.lock scripts/sh/repo-checks.sh
    # The gate profile names the harness crate's test binaries; they go with the route.
    .config/nextest.toml
    docs/providers/{agents,index,providers,content-use,network}.md
    docs/configuration/configuration.md docs/reference/cli.md
    docs/security/{index,sandboxing}.md docs/sessions/sessions.md
    docs/getting-started/{troubleshooting,how-crucible-works,first-session}.md
    README.md CONTRIBUTING.md
)
pathspecs=()
for entry in "${removable[@]}"; do
    if [[ -z "$(git ls-files -- "$entry")" ]]; then
        printf '    FAIL %s is listed as removable and no tracked file is\n' "$entry"
        failed=1
    fi
    pathspecs+=("$entry")
    if [[ $entry == *.rs && $entry != */tests.rs ]]; then
        pathspecs+=("${entry%.rs}/tests.rs" "${entry%.rs}/tests")
    fi
done
naming=$({
    git grep -l -F -e crucible-external-harnesses -e crucible_external_harnesses \
        -e crucible-fake-peer -e externalAgent -e ExternalAgent
    git grep -l -F -e 'ACP Registry' -e cdn.agentclientprotocol.com \
        -e catalog::registry
    git grep -l -E '(^|[^A-Za-z_-])agent:[a-z]'
} | grep -v -F -x CHANGELOG.md | LC_ALL=C sort -u)
if [[ -z "$naming" ]]; then
    printf '    FAIL no tracked file names the external route; this check measured nothing\n'
    failed=1
fi
listed=$(git ls-files -- "${pathspecs[@]}" | LC_ALL=C sort -u)
while IFS= read -r file; do
    [[ -z "$file" ]] && continue
    printf '    FAIL %s names the external route and is not listed as removable\n' "$file"
    failed=1
done < <(LC_ALL=C comm -23 <(printf '%s\n' "$naming") <(printf '%s\n' "$listed"))

section "no spawned thread in the hosted crates"
# No shipped source in the transport, MCP, extension or external-harnesses
# crates starts its own thread: a `thread::spawn` in any of the four fails, which is also what keeps
# a detached pipe thread from coming back. Sync calls remain —
# `Frames::next_frame`/`Written::send` and `Hosted::greet`/`catalogue`/`call` —
# so this checks threads, not all blocking. Files that
# compile only under test are left out, by the same path rule the shipping
# source boundary uses: a `tests.rs`, anything under a `tests/` directory, and
# a `testing.rs` never ship.
shipped=()
while IFS= read -r file; do
    shipped+=("$file")
done < <(
    find crates/crucible-transport/src crates/crucible-mcp/src crates/crucible-extension/src \
        crates/crucible-external-harnesses/src \
        -name '*.rs' -type f \
        -not -name 'tests.rs' -not -name 'testing.rs' -not -path '*/tests/*' |
        LC_ALL=C sort
)
if ((${#shipped[@]} == 0)); then
    printf '    FAIL no shipped sources found in the hosted crates; this check measured nothing\n'
    failed=1
else
    spawned=$(grep -Hn 'thread::spawn' -- "${shipped[@]}" || true)
    if [[ -n "$spawned" ]]; then
        printf '%s\n' "$spawned"
        printf '    FAIL the lines above start a thread in shipped source of the hosted crates\n'
        failed=1
    fi
fi

section "shipping source boundary"
# The crate graph above is about packages, and the root package is three things
# at once: the command line that ships, the probes that measure it, and the
# integration tests. What the package may depend on is therefore wider than what
# the shipping command line may name. This section is about source text: the
# command line composes a run through `crucible_app` and draws it through
# `crucible_tui`, and the crates that implement a provider, a tool, storage --
# the credential store included -- or a sandbox are named in the application
# instead.
#
# Two of them are named nowhere in the command line and may not come back. The
# rest are still named in the files listed here, each for something that reads a
# key or draws a cell around a concrete value, and the list is a ratchet: a name
# in a file that is not listed fails, and so does a line whose file no longer
# names the crate, so the list can only get shorter. One line was added on
# purpose since: `src/main.rs` settles where the sandbox broker is looked for
# before anything else runs, because only then does the executable's path still
# name the release the process was started from, and the application is built
# after that. Another: `src/cli/picture_cache.rs` keeps the pictures the terminal
# drew owner-only through `crucible_privacy`, as a session log is kept, because
# they are pictures of what the model wrote and the drawing is the terminal's,
# not the application's.
#
# Files that compile only under test are left out, because a fixture has to
# build the thing it stands in for -- which is why a test module that names one
# of these crates is a `tests.rs` of its own and not a block inside the file it
# tests: inside, its names would be counted as the command line's. Comment lines
# are left out because a sentence about a crate is not a dependency on it.
names_in() {
    local file
    for file in "$@"; do
        grep -vE '^[[:space:]]*//' "$file" |
            grep -oE '\bcrucible_[a-z_]+\b' |
            LC_ALL=C sort -u |
            sed "s|^|$file |"
    done
}

shipping=()
while IFS= read -r file; do
    shipping+=("$file")
done < <(
    {
        printf '%s\n' src/main.rs src/cli.rs
        find src/cli -name '*.rs'
    } | grep -vE '(^|/)tests(\.rs|/)|/fake\.rs$|/sample\.rs$' | LC_ALL=C sort
)
if ((${#shipping[@]} < 3)); then
    printf '    FAIL no command-line sources found; this check measured nothing\n'
    failed=1
fi

named=$(names_in "${shipping[@]}")
for never in crucible_extension crucible_mcp; do
    while IFS= read -r line; do
        [[ -z "$line" ]] && continue
        printf '    FAIL %s names %s; the command line reaches it through crucible_app\n' "${line% *}" "$never"
        failed=1
    done < <(grep -E " $never\$" <<<"$named")
done

residue='src/cli.rs crucible_auth
src/cli.rs crucible_builtins
src/cli.rs crucible_sandbox_broker
src/cli.rs crucible_session
src/cli/converse.rs crucible_auth
src/cli/converse.rs crucible_builtins
src/cli/converse.rs crucible_session
src/cli/converse/answering.rs crucible_builtins
src/cli/converse/asking.rs crucible_builtins
src/cli/converse/attaching.rs crucible_privacy
src/cli/converse/command/login.rs crucible_auth
src/cli/converse/command/resume.rs crucible_session
src/cli/converse/command/sandbox.rs crucible_sandbox_local
src/cli/converse/leaving.rs crucible_builtins
src/cli/converse/planning.rs crucible_builtins
src/cli/converse/recalling.rs crucible_session
src/cli/converse/replaying.rs crucible_session
src/cli/converse/resuming.rs crucible_session
src/cli/converse/typing.rs crucible_builtins
src/cli/draw.rs crucible_builtins
src/cli/draw/opening.rs crucible_session
src/cli/picture_cache.rs crucible_privacy
src/cli/standing.rs crucible_builtins
src/main.rs crucible_sandbox_local'
concrete=$(grep -E ' crucible_(auth|builtins|privacy|provider|sandbox_broker|sandbox_local|session)$' <<<"$named")
while IFS= read -r line; do
    [[ -z "$line" ]] && continue
    if ! grep -Fxq "$line" <<<"$residue"; then
        printf '    FAIL %s names %s; the command line reaches it through crucible_app\n' "${line% *}" "${line#* }"
        failed=1
    fi
done <<<"$concrete"
while IFS= read -r line; do
    [[ -z "$line" ]] && continue
    if ! grep -Fxq "$line" <<<"$concrete"; then
        printf '    FAIL %s no longer names %s; take the line out of the residue so it stays out\n' "${line% *}" "${line#* }"
        failed=1
    fi
done <<<"$residue"

# The client contract says what crosses; it does not carry it anywhere. Nothing
# in the contract or in the module that carries a request out opens a socket or
# listens on one, so a front end off this machine is a decision about a
# transport that has not been taken, and cannot be taken by accident here.
contract=(crates/crucible-client-api/src crates/crucible-app/src/client.rs crates/crucible-app/src/client)
for owner in "${contract[@]}"; do
    if [[ ! -e "$owner" ]]; then
        printf '    FAIL %s is missing; the client contract check measured nothing\n' "$owner"
        failed=1
    fi
done
while IFS= read -r line; do
    [[ -z "$line" ]] && continue
    printf '    FAIL %s reaches for the network; the client contract names values, not a transport\n' "$line"
    failed=1
done < <(grep -rnE --include='*.rs' 'std::net|std::os::unix::net|TcpListener|TcpStream|UdpSocket|UnixListener|UnixStream' "${contract[@]}" 2>/dev/null | cut -d: -f1,2)

# That is a search of the source, and a crate that speaks HTTP needs none of
# those words written here to be used. So what the contract takes is written
# down whole, in every dependency table, and Cargo is asked for it rather than
# the manifest being read: one dependency can be spelled many ways. `base64`
# writes and reads the one field of bytes that crosses, the PNG an image a turn
# named is shown as, since JSON has no bytes; it is an encoding and no
# transport.
contract_takes='base64
crucible-types
serde_core
serde_json'
if ! contract_taken=$(cargo metadata --no-deps --offline --format-version 1 --color never --manifest-path Cargo.toml 2>/dev/null |
    python3 -c '
import json, sys
for package in json.load(sys.stdin)["packages"]:
    if package["name"] == "crucible-client-api":
        print("\n".join(sorted({dependency["name"] for dependency in package["dependencies"]})))
'); then
    printf '    FAIL Cargo did not describe the workspace; what the client contract takes was not measured\n'
    failed=1
elif ! grep -Fxq 'serde_json' <<<"$contract_taken"; then
    printf '    FAIL crucible-client-api was not found taking serde_json; this check measured nothing\n'
    failed=1
else
    while IFS= read -r line; do
        [[ -z "$line" ]] && continue
        if ! grep -Fxq "$line" <<<"$contract_takes"; then
            printf '    FAIL crucible-client-api takes %s; the contract names values, and what carries them is taken by a front end\n' "$line"
            failed=1
        fi
    done <<<"$contract_taken"
    while IFS= read -r line; do
        if ! grep -Fxq "$line" <<<"$contract_taken"; then
            printf '    FAIL crucible-client-api no longer takes %s; take the line out so it stays out\n' "$line"
            failed=1
        fi
    done <<<"$contract_takes"
fi

# A probe measures one owner and imports it directly: routed through the
# application it would measure the composition instead, and a budget would move
# for a reason the probe cannot see. What each probe names is written down
# whole, so a new import is a decision taken here. `generate-models` names
# `crucible_types` for the modalities it reads, and again in the text of the
# table it writes, which is compiled where the table is kept; its drift report
# names `crucible_app` for the shipped provider lists and rungs it compares,
# which are the composition itself, and `crucible_models` for the rung ladder.
# `bench-grep` and `bench-tools` name `crucible_tools` for the tool worker they
# lend the calls they time, so what they time includes handing the work to it,
# `crucible_runtime` for the future their permission prompts answer with, and
# `crucible_types` and `crucible_workspace` for the call they build and the
# directory it reaches. `bench-drawing` names `crucible_tui_diff`,
# `crucible_tui_math` and `crucible_tui_mermaid` for the drawers whose worst
# blocks it times, and `crucible_tui` for the contract those drawers are called
# through and the room each is handed, so what it times is the call the drawing
# thread makes; it names `crucible_raster` for the rasterising and encoding
# a diagram's picture is timed through, so a picture's time is what drawing
# it to pixels costs. `bench-render-burst` names `crucible_tui_diff`,
# `crucible_tui_math` and `crucible_tui_mermaid` for the drawers it hands the
# renderer it streams to, so the diff fences, formulas and diagrams of its burst
# are timed drawn as a session draws them, and `bench-live-burst` names them for
# the drawers that draw the answers its band stands over, so a frame is timed
# over a record that keeps a drawer's rows; each builds the drawers in its own
# file, where this list reads what it names. Both name `crucible_raster` for
# the pictures their renderer is handed, as a session on a terminal that
# confirmed Kitty is, so a frame is timed with diagrams drawn to pixels and
# sent as pictures; each draws them in its own file for the same reason.
# `bench-session-rss-colour` names `crucible_tui` for the count of pictures a
# session keeps, which its last answer's gantts go one past, and in its test
# for the room, glyphs and refusal the drawer is asked in; it names
# `crucible_tui_mermaid` for the caps those gantts are built at, and in its
# test for the drawer that shows each is drawn as a picture as wide as the
# measured window takes.
# `bench-first-input-colour-silent` names `crucible_tui` in its test alone, for
# the reply wait its budget is held to the sum of, and measures the built
# binary like every other startup probe.
# `bench-picture-wait` names `crucible_tui` for the renderer whose calls it
# times and the formulas it tells, `crucible_tui_math` for the drawer that
# draws a formula's text until its picture comes, and `crucible_raster` for
# the picture maker that draws an answered formula to pixels in the call that
# finds it, as a session's does. `bench-tex-slab` names `crucible_app` for the
# math engine and the check a session finds it with, and `crucible_sandbox`
# and `crucible_sandbox_local` for the service that check is handed, so what
# it measures is a formula's run as a session makes it.
probes='src/bin/bench-drawing.rs crucible_raster
src/bin/bench-drawing.rs crucible_tui
src/bin/bench-drawing.rs crucible_tui_diff
src/bin/bench-drawing.rs crucible_tui_math
src/bin/bench-drawing.rs crucible_tui_mermaid
src/bin/bench-first-input-colour-silent.rs crucible_tui
src/bin/bench-grep.rs crucible_builtins
src/bin/bench-grep.rs crucible_runtime
src/bin/bench-grep.rs crucible_tools
src/bin/bench-grep.rs crucible_types
src/bin/bench-grep.rs crucible_workspace
src/bin/bench-live-burst.rs crucible_raster
src/bin/bench-live-burst.rs crucible_tui
src/bin/bench-live-burst.rs crucible_tui_diff
src/bin/bench-live-burst.rs crucible_tui_math
src/bin/bench-live-burst.rs crucible_tui_mermaid
src/bin/bench-picture-wait.rs crucible_raster
src/bin/bench-picture-wait.rs crucible_tui
src/bin/bench-picture-wait.rs crucible_tui_math
src/bin/bench-read-back.rs crucible_session
src/bin/bench-read-back.rs crucible_types
src/bin/bench-read-back.rs crucible_workspace
src/bin/bench-render-burst.rs crucible_raster
src/bin/bench-render-burst.rs crucible_tui
src/bin/bench-render-burst.rs crucible_tui_diff
src/bin/bench-render-burst.rs crucible_tui_math
src/bin/bench-render-burst.rs crucible_tui_mermaid
src/bin/bench-session-rss.rs crucible_attachments
src/bin/bench-session-rss.rs crucible_config
src/bin/bench-session-rss-colour.rs crucible_attachments
src/bin/bench-session-rss-colour.rs crucible_config
src/bin/bench-session-rss-colour.rs crucible_tui
src/bin/bench-session-rss-colour.rs crucible_tui_mermaid
src/bin/bench-tex-slab.rs crucible_app
src/bin/bench-tex-slab.rs crucible_sandbox
src/bin/bench-tex-slab.rs crucible_sandbox_local
src/bin/bench-tools.rs crucible_builtins
src/bin/bench-tools.rs crucible_runtime
src/bin/bench-tools.rs crucible_sandbox_local
src/bin/bench-tools.rs crucible_tools
src/bin/bench-tools.rs crucible_types
src/bin/bench-tools.rs crucible_workspace
src/bin/generate-models.rs crucible_app
src/bin/generate-models.rs crucible_models
src/bin/generate-models.rs crucible_types'
probe_sources=(src/bin/*.rs)
if ((${#probe_sources[@]} == 0)); then
    printf '    FAIL no probes found under src/bin; this check measured nothing\n'
    failed=1
fi
probing=$(names_in "${probe_sources[@]}")
while IFS= read -r line; do
    [[ -z "$line" ]] && continue
    if ! grep -Fxq "$line" <<<"$probes"; then
        printf '    FAIL %s names %s, which is not what this probe is recorded as measuring\n' "${line% *}" "${line#* }"
        failed=1
    fi
done <<<"$probing"
while IFS= read -r line; do
    [[ -z "$line" ]] && continue
    if ! grep -Fxq "$line" <<<"$probing"; then
        printf '    FAIL %s no longer names %s; take the line out of the probe list\n' "${line% *}" "${line#* }"
        failed=1
    fi
done <<<"$probes"

section "a request read from bytes is decided about first"
# Nineteen commands change what the session may do or whom it acts as, or ask
# the host to work for whoever sent them: a permission mode, the sandbox, an
# account signed in or out, an installed agent disconnected, removed or signed
# out, a provider connected through one, the catalog of agents listed,
# installed from, added from, updated, rolled back, removed, verified and signed
# in to, an image a turn named shown, and the user's own program for one of its
# agents tried. The application performs them for whoever hands them in, which
# is safe while every request is built on the host by the front end standing
# there.
# `Request::decode` is where one could come from somewhere else, and nothing
# that ships calls it. A file that starts to is written down here with what it
# does about each of the nineteen, so that reading requests from outside is a
# decision taken command by command and not a line added. A row is
# `file command what-is-done-about-it`.
request_owner=crates/crucible-client-api/src
authority='add_agent
agent_catalog
connect
cycle_mode
disconnect
install_agent
login
logout
remove_agent
remove_integration
rollback_agent
sandbox
set_mode
show_image
sign_in_agent
sign_out
try_own_agent
update_agent
verify_agent'
decided=''
kinds=$(sed -n '/pub const KINDS: \[/,/\];/p' "$request_owner/command.rs" | grep -oE '"[a-z_]+"' | tr -d '"' | sort)
# The first five were picked out of the eighteen commands there were. Asking for the
# release notes, the nineteenth, changes nothing a session may do, and neither
# does asking for a speed, the twentieth: it changes what a request costs, not
# what the session may reach or whom it acts as. Asking how the window is spent,
# the twenty-first, reads a count and changes nothing, and asking what the
# session has used, the twenty-second, reads figures the conversation already
# holds and changes nothing either. Changing a setting, the twenty-third, writes
# one row of the settings menu to the user's file, and no row is a permission,
# the sandbox or an account: the menu's own test refuses a row over a key that
# loosens what crucible does unasked. Asking a plan for its limits, the
# twenty-fourth, reads figures the vendor keeps about the credential already in
# use and changes nothing either. Disconnecting an installed agent, the
# twenty-fifth, takes an account out of the session's reach, so it joined the
# five. Removing an installed agent's settings, the twenty-sixth, takes the
# same account out of reach for good, so it joined them too. Signing an
# installed agent out, the twenty-seventh, takes every instance on its sign-in
# out of reach and signs the agent's own program out, so it joined them as
# well. Connecting a provider through an installed agent, the twenty-eighth,
# changes whom the session acts as for that provider, so it joined them too.
# Listing the agents the catalog offers, the twenty-ninth, and verifying an
# installed agent's files against what was reviewed, the thirty-fourth, change
# nothing a session may do: each only reads. They joined the others because a
# client that sends a request from outside is asking this host to work for it,
# fetching a catalog or hashing installed programs, and that is decided command
# by command with the rest. Installing, updating, rolling back and removing a
# catalog agent, the thirtieth to the thirty-third, change which program a route
# may start, and signing one in, the thirty-fifth, changes whom the session
# acts as for that agent, so they joined the others too. Adding a catalog
# agent, the thirty-sixth, installs its program and writes an instance that
# names it into the user's file, so it changes which program a route may start
# and joined them as well. Answering questions the model asked without
# waiting, the thirty-seventh, settles them where they wait and, when nothing
# runs, starts the turn that delivers them, as a prompt does: it is no ruling
# on a pending action and no yes to a route, so it changes nothing a session
# may do and stayed out. Showing an image a turn named, the thirty-eighth,
# reads a file of the host's for whoever sent it, by a path the request names,
# so it joined them: the application reads it only under the permission
# engine's proof, but a client from outside would be asking this host to read
# its files, and that is decided command by command with the rest. Trying the
# user's own program for a catalog agent, the thirty-ninth, starts nothing, but
# writes an instance that names a program the user installed into the user's
# file, so it changes which program a route may start and joined them too.
# One more is one nobody has asked this of.
if (($(grep -c . <<<"$kinds") != 39)); then
    printf '    FAIL the client contract no longer has the 39 commands the nineteen were picked out of; decide whether the new one changes what a session may do, then move the 39 in this check\n'
    failed=1
fi
while IFS= read -r word; do
    if ! grep -Fxq "$word" <<<"$kinds"; then
        printf '    FAIL %s is not a command of the client contract; this check measured nothing\n' "$word"
        failed=1
    fi
done <<<"$authority"
if ! grep -qE 'pub fn decode\(bytes: &\[u8\]\) -> Result<Self, Refused>' "$request_owner/request.rs"; then
    printf '    FAIL %s/request.rs no longer reads a request with Request::decode; this check measured nothing\n' "$request_owner"
    failed=1
fi
reading=$(grep -rlE --include='*.rs' 'Request::decode' src crates tests 2>/dev/null | grep -v "^$request_owner/" | sort || true)
if ! grep -qE '(^|/)tests(/|\.rs$)|_tests\.rs$' <<<"$reading"; then
    printf '    FAIL no test was found reading a request with Request::decode; this check measured nothing\n'
    failed=1
fi
reading=$(grep -vE '(^|/)tests(/|\.rs$)|_tests\.rs$' <<<"$reading" || true)
while IFS= read -r file; do
    [[ -z "$file" ]] && continue
    while IFS= read -r word; do
        # A row is looked up as the words it is, never as a pattern: a dot in a
        # file name would otherwise stand for any character.
        if ! cut -d' ' -f1,2 <<<"$decided" | grep -Fxq "$file $word"; then
            printf '    FAIL %s reads a request from bytes, and nothing is written here about what it does with %s\n' "$file" "$word"
            failed=1
        fi
    done <<<"$authority"
done <<<"$reading"
while IFS= read -r row; do
    [[ -z "$row" ]] && continue
    file=${row%% *}
    rest=${row#* }
    if ! grep -Fxq "$file" <<<"$reading"; then
        printf '    FAIL %s no longer reads a request from bytes; take its rows out so they stay out\n' "$file"
        failed=1
    elif ! grep -Fxq "${rest%% *}" <<<"$authority"; then
        printf '    FAIL %s is written down about %s, which is not one of the commands this asks about\n' "$file" "${rest%% *}"
        failed=1
    elif [[ "$rest" != *' '* || -z "${rest#* }" ]]; then
        printf '    FAIL %s is written down about %s with nothing said about what it does\n' "$file" "${rest%% *}"
        failed=1
    fi
done <<<"$decided"
# Reading bytes is one way a request arrives from somewhere else. The other is
# an adapter that reads a format of its own and builds the command: the variants
# are public, and no `decode` is named on that road. So the files that name one
# of the nineteen are written down too. They are the terminal, which builds
# them from keys pressed on the host, and the application, which performs them,
# or, at the door that asks a plan for its limits and the door for an installed
# agent's account, refuses those it does not own unperformed. A file that joins
# them is one more place a session's mode, sandbox, account or installed program
# can be changed from, and it is added here by somebody who looked at where its
# commands come from. The agents door performs the catalog's commands for a
# client that claimed the capability they need, asking it before anything is
# fetched or changed, and refuses every other; a try of the user's own program
# is asked too, before the instance that runs it is written, and the door
# writes it only where the program the move names is the one a launch would
# find, starting nothing. The terminal's client builds none: it names every
# command once, to decide from the command alone what a request for it claims
# where its sender names no claim, so a new command decides that too. `/login` names the one connect that claims install, and the
# install, update, rollback, sign-in or try of the user's own program it then
# sends is the move that connect handed back, the application's own command
# built on this host, handed to the agents door as it came. `/agents` names the catalog read, a verify and an add,
# each built from the row marked and the key pressed on this host, and hands
# each to the agents door as it is. `crucible agents` names the catalog read and
# every move and sign-in it has subcommands for, each built from the words of
# its own command line on this host, and hands each to the agents door as it
# is, with no conversation. The conversation names the image a turn named, by
# the path its answer wrote or the file its own read tool's call read, once
# that turn on this host is over, and the application reads it only under the
# permission engine's proof.
naming='crates/crucible-app/src/client/accounts.rs
crates/crucible-app/src/client/agents.rs
crates/crucible-app/src/client/asking.rs
crates/crucible-app/src/client/performing.rs
crates/crucible-app/src/client/turning.rs
src/cli/agents.rs
src/cli/client.rs
src/cli/converse.rs
src/cli/converse/command.rs
src/cli/converse/command/agents.rs
src/cli/converse/command/login.rs
src/cli/converse/command/logout.rs
src/cli/converse/command/sandbox.rs
src/cli/converse/typing.rs'
variants=''
while IFS= read -r word; do
    variant=$(awk -F_ '{ for (i = 1; i <= NF; i++) printf "%s%s", toupper(substr($i, 1, 1)), substr($i, 2) }' <<<"$word")
    # The variant is found by the word it is written as, so the two lists
    # cannot drift apart without this saying so.
    if ! grep -qE "Self::$variant( \{ \.\. \}|\(_\))? => \"$word\"" "$request_owner/command.rs"; then
        printf '    FAIL no variant %s is written as %s in %s/command.rs; this check measured nothing\n' "$variant" "$word" "$request_owner"
        failed=1
    fi
    variants+="${variants:+|}$variant"
done <<<"$authority"
named=$(grep -rlE --include='*.rs' "(^|[^A-Za-z0-9_])Command::($variants)([^A-Za-z0-9_]|\$)" src crates 2>/dev/null |
    grep -v "^$request_owner/" | grep -vE '(^|/)tests(/|\.rs$)|_tests\.rs$' |
    while IFS= read -r file; do
        # Other enums are called `Command` too; the contract's is the one a
        # file cannot reach without naming the crate.
        if grep -q 'crucible_client_api' "$file"; then printf '%s\n' "$file"; fi
    done | sort || true)
while IFS= read -r file; do
    [[ -z "$file" ]] && continue
    if ! grep -Fxq "$file" <<<"$naming"; then
        printf '    FAIL %s names a command that changes what a session may do, and is not one of the files known to; find where its commands come from, decide about each of the nineteen if that is outside the host, then add the file here\n' "$file"
        failed=1
    fi
done <<<"$named"
while IFS= read -r file; do
    if ! grep -Fxq "$file" <<<"$named"; then
        printf '    FAIL %s was not found naming one of the nineteen; take it out, or the search measured nothing\n' "$file"
        failed=1
    fi
done <<<"$naming"

section "changelog entries"
# Entries wait in `changelog.d/`, which git ignores, in the checkout releases
# are cut from; only a release commit writes the changelog, assembling the
# section from them. An entry committed anyway, with `git add -f`, is one every
# checkout would then carry into its next release; an entry the release could
# not assemble, where the directory exists, or a line written under
# `## [Unreleased]` by hand, is caught before it is relied on.
while IFS= read -r tracked; do
    printf '    FAIL %s is committed; changelog entries stay untracked in changelog.d/, so remove it with git rm --cached\n' "$tracked"
    failed=1
done < <(git ls-files -- changelog.d)
if ! entry_problems=$(PYTHONDONTWRITEBYTECODE=1 python3 scripts/python/changelog-entries.py check); then
    while IFS= read -r said; do
        printf '    FAIL %s\n' "$said"
    done <<<"${entry_problems:-changelog-entries.py check failed without saying why}"
    failed=1
fi

section "the release notes reach nothing outside the binary"
# `/release-notes` reads the changelog the binary was built with, and so opens
# no socket and reads no file, which is what lets it be asked with no network
# and no credential. The module is held to what it takes values from, written
# down whole in the reader, since most crates of this workspace reach a
# provider, a server or a file one way or another. The reader reads the source
# as Rust is read, strings, characters and comments taken out first, because a
# pattern over the raw text has twice been shown to read code as a string or a
# string as code; its self-test holds every such shape.
notes_owner=src/cli/converse/command/notes.rs
if ! PYTHONDONTWRITEBYTECODE=1 python3 scripts/python/notes-reach.py --self-test; then
    printf '    FAIL the release notes reader failed its self-test\n'
    failed=1
fi
if [[ ! -f "$notes_owner" ]]; then
    printf '    FAIL %s is missing; the release notes check measured nothing\n' "$notes_owner"
    failed=1
elif ! notes_reached=$(PYTHONDONTWRITEBYTECODE=1 python3 scripts/python/notes-reach.py "$notes_owner"); then
    while IFS= read -r said; do
        printf '    FAIL %s %s; the release notes are read from the binary alone\n' "$notes_owner" "$said"
    done <<<"${notes_reached:-was not read}"
    failed=1
fi

section "workspace inheritance"
if ((${#member_manifests[@]} == 0)); then
    printf '    FAIL no member manifests found; workspace inheritance measured nothing\n'
    failed=1
fi

if ! awk '
    /^[[:space:]]*\[workspace\.package\]/ { table = 1; next }
    /^[[:space:]]*\[/                    { table = 0; next }
    table && /^[[:space:]]*publish[[:space:]]*=[[:space:]]*false/ { found = 1 }
    END { exit found ? 0 : 1 }
' Cargo.toml; then
    printf '    FAIL Cargo.toml: no [workspace.package] publish = false\n'
    failed=1
fi

for manifest in "${manifests[@]}"; do
    if ! awk '
        /^[[:space:]]*lints\.workspace[[:space:]]*=[[:space:]]*true/ { found = 1 }
        /^[[:space:]]*\[lints\]/ { table = 1; next }
        /^[[:space:]]*\[/        { table = 0; next }
        table && /^[[:space:]]*workspace[[:space:]]*=[[:space:]]*true/ { found = 1 }
        END { exit found ? 0 : 1 }
    ' "$manifest"; then
        printf '    FAIL %s: no [lints] workspace = true\n' "$manifest"
        failed=1
    fi

done

for manifest in "${manifests[@]}"; do
    if ! awk '
        /^[[:space:]]*\[package\]/ { table = 1; next }
        /^[[:space:]]*\[/          { table = 0; next }
        table && /^[[:space:]]*publish\.workspace[[:space:]]*=[[:space:]]*true/ { found = 1 }
        END { exit found ? 0 : 1 }
    ' "$manifest"; then
        printf '    FAIL %s: no package.publish.workspace = true\n' "$manifest"
        failed=1
    fi
done

unowned=$(awk '
    function opens(s,   n)  { n = gsub(/\{/, "&", s); return n }
    function closes(s,   n) { n = gsub(/\}/, "&", s); return n }
    FNR == 1 { table = 0; depth = 0 }
    /^[[:space:]]*\[/ {
        header = $0
        sub(/^[[:space:]]*\[+[[:space:]]*/, "", header)
        sub(/[[:space:]]*\]+.*$/, "", header)
        table = (header ~ /(^|\.)(dependencies|dev-dependencies|build-dependencies)$/)
        depth = 0
        next
    }
    table == 0 || /^[[:space:]]*#/ || /^[[:space:]]*$/ { next }
    {
        if (depth == 0 &&
            $0 ~ /^[[:space:]]*[a-zA-Z0-9_-]+(\.[a-zA-Z0-9_-]+)*[[:space:]]*=/ &&
            $0 !~ /workspace[[:space:]]*=[[:space:]]*true/) {
            text = $0
            sub(/^[[:space:]]+/, "", text)
            print "        " FILENAME ": " text
        }
        depth += opens($0) - closes($0)
        if (depth < 0) depth = 0
    }
' "${member_manifests[@]}" </dev/null)
if [[ -n "$unowned" ]]; then
    printf '    FAIL member dependencies not inherited from [workspace.dependencies]:\n%s\n' "$unowned"
    failed=1
fi

section "dependency pinning"
unpinned=$(awk '
    function opens(s,   n)  { n = gsub(/\{/, "&", s); return n }
    function closes(s,   n) { n = gsub(/\}/, "&", s); return n }
    function report(   text) {
        text = $0
        sub(/^[[:space:]]+/, "", text)
        print "        " FILENAME ": " (named == "" ? "" : named ": ") text
    }
    /^[[:space:]]*\[/ {
        header = $0
        sub(/^[[:space:]]*\[+[[:space:]]*/, "", header)
        sub(/[[:space:]]*\]+.*$/, "", header)
        table = 0
        named = ""
        depth = 0
        if (header ~ /(^|\.)(dependencies|dev-dependencies|build-dependencies)$/) table = 1
        else if (header ~ /(^|\.)(dependencies|dev-dependencies|build-dependencies)\.[^.]+$/) {
            table = 1
            named = header
            sub(/^.*\./, "", named)
        }
        next
    }
    table == 0 || /^[[:space:]]*#/ { next }
    {
        if ($0 ~ /version[[:space:]]*=/) {
            if ($0 !~ /version[[:space:]]*=[[:space:]]*"=/) report()
        } else if (depth == 0 && named == "" &&
                   $0 ~ /^[a-zA-Z0-9_-]+[[:space:]]*=/ &&
                   $0 !~ /^[a-zA-Z0-9_-]+\./ && $0 !~ /\{/) {
            if ($0 !~ /=[[:space:]]*"=/) report()
        }
        depth += opens($0) - closes($0)
        if (depth < 0) depth = 0
    }
' "${manifests[@]}")
if [[ -n "$unpinned" ]]; then
    printf '    FAIL not =-pinned:\n%s\n' "$unpinned"
    failed=1
fi

section "dependency justification"
unjustified=$(awk '
    function opens(s,   n)  { n = gsub(/\{/, "&", s); return n }
    function closes(s,   n) { n = gsub(/\}/, "&", s); return n }
    function report(what,   text) {
        text = what
        sub(/^[[:space:]]+/, "", text)
        print "        " FILENAME ": " text
    }
    function names(crate) {
        return block ~ ("(^|[^a-zA-Z0-9_-])" crate "([^a-zA-Z0-9_-]|$)")
    }
    function collect() {
        if (spent) { block = ""; spent = 0 }
        block = block " " $0
        covers = 1
    }
    FNR == 1 { table = 0; covers = 0; block = ""; spent = 0; depth = 0; named = ""; last = "" }
    /^[[:space:]]*\[/ {
        header = $0
        sub(/^[[:space:]]*\[+[[:space:]]*/, "", header)
        sub(/[[:space:]]*\]+.*$/, "", header)
        above = covers
        table = 0
        named = ""
        depth = 0
        covers = 0
        block = ""
        spent = 0
        last = ""
        if (header ~ /(^|\.)(dependencies|dev-dependencies|build-dependencies)$/) table = 1
        else if (header ~ /(^|\.)(dependencies|dev-dependencies|build-dependencies)\.[^.]+$/) {
            table = 1
            named = header
            sub(/^.*\./, "", named)
            if (above == 0) report(named)
        }
        next
    }
    table == 0 {
        if ($0 ~ /^[[:space:]]*#/) collect()
        else { covers = 0; block = ""; spent = 0 }
        next
    }
    /^[[:space:]]*#/ { collect(); next }
    /^[[:space:]]*$/ { covers = 0; block = ""; spent = 0; next }
    {
        wrapped = (depth > 0)
        depth += opens($0) - closes($0)
        if (depth < 0) depth = 0
        if (wrapped || named != "") next
        if ($0 ~ /workspace[[:space:]]*=[[:space:]]*true/) next
        if ($0 !~ /^[a-zA-Z0-9_-]+(\.[a-zA-Z0-9_-]+)*[[:space:]]*=/) next
        crate = $0
        sub(/[[:space:]]*=.*$/, "", crate)
        sub(/\..*$/, "", crate)
        if (crate == last) next
        last = crate
        spent = 1
        if ($0 ~ /path[[:space:]]*=[[:space:]]*"crates\//) { covers = 0; next }
        if (covers) { covers = 0; next }
        if (names(crate)) next
        report($0)
    }
' "${manifests[@]}")
if [[ -n "$unjustified" ]]; then
    printf '    FAIL no comment saying why it is needed:\n%s\n' "$unjustified"
    printf '         a comment covers the first dependency under it; name the crate in that\n'
    printf '         comment to add it to the group, or give it a comment of its own\n'
    failed=1
fi

section "release staging"
# A release is built once, by a dispatched run of release.yml that publishes
# nothing, and the tag promotes exactly the bytes that run staged and its cells
# installed. What keeps that true is spread across one workflow, so it is held
# here: the jobs that existed before staging are still there, nothing but the
# promote job can publish and it waits for a tag, every required cell feeds the
# staging verdict, and the shell that decides each question is run below
# against fixtures rather than trusted to read right.
staging_workflow=.github/workflows/release.yml
staging_fail() {
    printf '    FAIL %s\n' "$1"
    failed=1
}
# The body of one job, comments left out unless a second argument asks for
# them, so a check never reads another job's lines or a sentence explaining one.
staging_job() {
    awk -v job="  $1:" -v keep="${2:-}" '
        /^jobs:$/ { jobs = 1; next }
        !jobs { next }
        /^  [A-Za-z0-9_-]+:$/ { inside = ($0 == job); next }
        /^[^ ]/ { inside = 0 }
        inside && (keep != "" || !/^[[:space:]]*#/) { print }
    ' "$staging_workflow"
}
# The shell between `# >>> NAME` and `# <<< NAME`, at the indentation the step
# runs it with. Nothing is printed, and the status is 1, when either is missing.
staging_block() {
    awk -v opening="# >>> $1" -v closing="# <<< $1" '
        { line = $0; sub(/^[[:space:]]+/, "", line) }
        !inside && line == opening { match($0, /^[[:space:]]*/); cut = RLENGTH; inside = 1; next }
        inside && line == closing { inside = 0; found = 1; next }
        inside { body = body substr($0, cut + 1) "\n" }
        END { if (!found) exit 1; printf "%s", body }
    ' "$staging_workflow"
}
# What an Actions `run:` step is, so a block behaves here as it does there.
staging_run() {
    local block=$1 dir=$2
    shift 2
    (cd "$dir" && env "$@" bash --noprofile --norc -eo pipefail -c "$block") >"$staging_scratch/last.log" 2>&1
}
# The install step in FILE whose `tool:` names cargo-nextest, wherever it
# stands among the others the file installs.
staging_nextest_step() {
    awk '
        { before = last; last = this; this = $0 }
        before ~ /uses: taiki-e\/install-action@/ && last ~ /^ *with:$/ && this ~ /^ *tool: cargo-nextest@/ {
            print before; print last; print this; exit
        }
    ' "$1"
}
# Every file a release runs under ROOT: the workflow, each local action it
# uses, and each local action those use, under whichever of its two names the
# action is kept. A local action with neither is put in staging_unreached, for
# a cache it holds cannot be read.
staging_reach() {
    local root=$2 queue=("$2/$1") seen=" " file dir
    staging_reached=()
    staging_unreached=()
    while ((${#queue[@]})); do
        file=${queue[0]}
        queue=("${queue[@]:1}")
        staging_reached+=("$file")
        while IFS= read -r dir; do
            dir=${dir%/}
            [[ $seen == *" $dir "* ]] && continue
            seen+="$dir "
            if [[ -f $root/$dir/action.yml ]]; then
                queue+=("$root/$dir/action.yml")
            elif [[ -f $root/$dir/action.yaml ]]; then
                queue+=("$root/$dir/action.yaml")
            else
                staging_unreached+=("$dir")
            fi
        done < <(sed -n -E "s/^[[:space:]]*(-[[:space:]]+)?uses:[[:space:]]*['\"]?\.\/([^'\"[:space:]]*)['\"]?([[:space:]].*)?$/\2/p" "$file" | sort -u)
    done
}
# Reads the files given as PATH CONTENT pairs as a release made of them, with
# w.yml its workflow, and fails unless the guard reads it as EXPECTED: clean,
# cached, or unreached for a local action it cannot find.
staging_cache_case() {
    local name=$1 expected=$2 repo got
    shift 2
    repo=$(mktemp -d)
    while (($# > 1)); do
        mkdir -p "$repo/$(dirname "$1")"
        printf '%s\n' "$2" >"$repo/$1"
        shift 2
    done
    staging_reach w.yml "$repo"
    if ((${#staging_unreached[@]})); then
        got=unreached
    else
        staging_cached "${staging_reached[@]}" >/dev/null
        case $? in
            0) got=cached ;;
            1) got=clean ;;
            *) got=unreadable ;;
        esac
    fi
    rm -rf "$repo"
    [[ $got == "$expected" ]] || staging_fail "the release cache guard reads $name as $got, not $expected"
}
# The lines of FILES that restore or keep a cache, comments left out: a cache
# action under any owner's spelling, quoted or not, sccache in any form, and a
# `cache:` input such as a setup action takes. The status is 1 when there is
# none and 2 when a file could not be read.
staging_cache_pattern="uses:[[:space:]]*['\"]?[^'\"[:space:]#]*(actions/cache|rust-cache)|sccache|(^|[{,])[[:space:]]*(-[[:space:]]+)?cache:"
staging_cached() {
    local found status
    found=$(grep -HniE -- "$staging_cache_pattern" "$@")
    status=$?
    ((status > 1)) && return 2
    [[ -n $found ]] || return 1
    grep -vE '^[^:]+:[0-9]+:[[:space:]]*#' <<<"$found"
}
if [[ ! -f $staging_workflow ]]; then
    staging_fail "$staging_workflow is missing; this check measured nothing"
else
    # Everything release.yml did before it could stage still runs. A job may
    # move to the staging run; it may not go.
    for job in gate build-linux build freebsd-x86_64 smoke-linux budgets publish; do
        [[ -n $(staging_job "$job") ]] || staging_fail "release.yml has no $job job"
    done
    triggers=$(awk '/^on:$/ { on = 1; next } on && /^[^ #]/ { exit } on && !/^[[:space:]]*(#|$)/ { print }' "$staging_workflow")
    expected_triggers=$'  push:\n    tags: ["v*"]\n  workflow_dispatch:'
    if [[ $triggers != "$expected_triggers" ]]; then
        staging_fail "release.yml runs on more than a v* tag and a dispatch, or on less:"
        printf '%s\n' "$triggers"
    fi
    if [[ $(awk '/^permissions:$/ { p = 1; next } p && /^[^ ]/ { exit } p { print }' "$staging_workflow") != "  contents: read" ]]; then
        staging_fail "release.yml's default token can do more than read"
    fi

    # The gate runs scripts/sh/check.sh, which runs the suites through
    # cargo-nextest, so it installs the cargo-nextest rust-ci.yml installs,
    # before check.sh runs. Nothing a release runs restores a cache: a release
    # is built from nothing another ref wrote.
    gate_job=$(staging_job gate)
    nextest_fixture=$'      - uses: taiki-e/install-action@1 # v1\n        with:\n          tool: cargo-deny@1\n      - uses: taiki-e/install-action@2 # v2\n        with:\n          tool: cargo-nextest@2'
    if [[ $(staging_nextest_step <(printf '%s\n' "$nextest_fixture")) != "$(tail -n3 <<<"$nextest_fixture")" ]]; then
        staging_fail "the cargo-nextest step is not picked out when another install-action step comes first"
    fi
    nextest_step=$(staging_nextest_step .github/workflows/rust-ci.yml)
    if [[ $nextest_step != *'tool: cargo-nextest@'* ]]; then
        staging_fail "rust-ci.yml installs no cargo-nextest for this check to hold the release gate to"
    else
        nextest_at=$(grep -nxF -- "$(tail -n1 <<<"$nextest_step")" <<<"$gate_job" | head -n1 | cut -d: -f1)
        check_at=$(grep -nE '^ +- run: scripts/sh/check\.sh$' <<<"$gate_job" | head -n1 | cut -d: -f1)
        if [[ -z $nextest_at || $(staging_nextest_step <(printf '%s\n' "$gate_job")) != "$nextest_step" ]]; then
            staging_fail "the release gate does not install cargo-nextest as rust-ci.yml does:"
            printf '%s\n' "$nextest_step"
        elif [[ -z $check_at ]] || ((check_at < nextest_at)); then
            staging_fail "the release gate runs check.sh before it installs cargo-nextest"
        fi
    fi
    staging_reach "$staging_workflow" .
    for dir in ${staging_unreached[@]+"${staging_unreached[@]}"}; do
        staging_fail "a release uses $dir, which holds no action.yml or action.yaml"
    done
    cached=$(staging_cached "${staging_reached[@]}")
    case $? in
        0) staging_fail "a release restores a cache another ref may have written: $cached" ;;
        2) staging_fail "a file a release runs could not be read for a cache: ${staging_reached[*]}" ;;
    esac
    staging_cache_case "a release with no cache" clean \
        w.yml $'steps:\n  # restores no cache\n  - uses: actions/checkout@v4\n  - uses: ./a' \
        a/action.yml $'runs:\n  steps:\n    - run: true'
    staging_cache_case "actions/cache" cached w.yml '  - uses: actions/cache@v4'
    staging_cache_case "a lowercase owner" cached w.yml '  - uses: swatinem/rust-cache@v2'
    staging_cache_case "a quoted name" cached w.yml '  - uses: "actions/cache@v4"'
    staging_cache_case "a single-quoted name" cached w.yml "  - uses: 'Swatinem/rust-cache@v2'"
    staging_cache_case "the sccache action" cached w.yml '  - uses: mozilla-actions/sccache-action@v0.0.9'
    staging_cache_case "sccache as the compiler wrapper" cached w.yml $'env:\n  RUSTC_WRAPPER: sccache'
    staging_cache_case "a setup action's cache input" cached \
        w.yml $'  - uses: actions/setup-python@v5\n    with:\n      cache: pip'
    staging_cache_case "a cache input written inline" cached \
        w.yml '  - uses: actions/setup-node@v4
    with: {node-version: 22, cache: npm}'
    staging_cache_case "a cache named only in a comment" clean \
        w.yml $'  - uses: actions/checkout@v4\n    # uses: actions/cache@v4\n    # cache: pip'
    staging_cache_case "a cache in a local action another uses" cached \
        w.yml '  - uses: ./a' a/action.yml '    - uses: ./b' b/action.yml '    - uses: actions/cache/restore@v4'
    staging_cache_case "a cache in an action.yaml" cached \
        w.yml '  - uses: ./c' c/action.yaml '    - uses: actions/cache@v4'
    staging_cache_case "a local action that is not there" unreached w.yml '  - uses: ./gone'

    # Publication is one job, and that job never runs on a branch. Another job
    # may download a published release, which is how a cell installs the one it
    # upgrades from; it may do nothing else with one.
    publish_job=$(staging_job publish)
    while IFS= read -r job; do
        [[ $job == publish ]] && continue
        body=$(staging_job "$job")
        if grep -E 'gh +release' <<<"$body" | grep -qvE 'gh +release +download ' ||
            grep -qE 'gh +api.*releases|action-gh-release|contents: *write' <<<"$body"; then
            staging_fail "$job can publish or write to the repository; only publish may"
        fi
    done < <(sed -n 's/^  \([A-Za-z0-9_-]*\):$/\1/p' <(sed -n '/^jobs:$/,$p' "$staging_workflow"))
    if ! grep -qxF "    if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')" <<<"$publish_job"; then
        staging_fail "publish does not run on a pushed v* tag alone"
    fi
    grep -qxF '    needs: gate' <<<"$publish_job" || staging_fail "publish does not wait for the gate"
    if grep -qE '^ +(run: *)?cargo ' <<<"$publish_job"; then
        staging_fail "publish builds something; it promotes what the staging run built"
    fi
    # Every download in publish reads the staging run the finder named, never
    # an artifact this run could have built.
    unbound=$(awk '
        function close_step() { if (pending) print step; pending = 0 }
        /^      - / { close_step(); step = $0 }
        /uses: actions\/download-artifact@/ { pending = 1 }
        /^ +run-id: \$\{\{ steps\.stage\.outputs\.run \}\}$/ { pending = 0 }
        END { close_step() }
    ' <<<"$publish_job")
    [[ -z $unbound ]] || staging_fail "publish downloads from a run the finder did not name: $unbound"

    # Every required cell feeds the verdict, and none of them may fail quietly.
    staged_job=$(staging_job staged)
    staged_needs=$(sed -n 's/^    needs: *\[\(.*\)\]$/\1/p' <<<"$staged_job" | tr -d ' ' | tr ',' '\n')
    cells=(staged-checksums stage-unix stage-freebsd stage-windows stage-update-unix stage-update-freebsd stage-update-windows)
    while IFS= read -r job; do cells+=("$job"); done < <(sed -n 's/^  \(stage-[A-Za-z0-9_-]*\):$/\1/p' "$staging_workflow")
    for job in "${cells[@]}"; do
        body=$(staging_job "$job")
        if [[ -z $body ]]; then
            staging_fail "release.yml has no $job job"
            continue
        fi
        grep -qxF "$job" <<<"$staged_needs" || staging_fail "the staged verdict does not wait for $job"
        grep -q 'continue-on-error' <<<"$body" && staging_fail "$job may fail without failing the stage"
    done
    grep -q 'continue-on-error' <<<"$staged_job" && staging_fail "the staged verdict may fail without failing the stage"
    if ! grep -qxF "    if: always() && github.event_name == 'workflow_dispatch'" <<<"$staged_job"; then
        staging_fail "the staged verdict does not run whenever a stage does"
    fi
    grep -qE '^ {6,}if:' <<<"$staged_job" && staging_fail "a step of the staged verdict can be skipped"
    staged_steps=$(staging_job staged keep)
    verdict_line=$(grep -n '# >>> staged verdict' <<<"$staged_steps" | cut -d: -f1)
    upload_line=$(grep -n 'uses: actions/upload-artifact@' <<<"$staged_steps" | head -n1 | cut -d: -f1)
    if [[ -z $verdict_line || -z $upload_line ]] || ((upload_line < verdict_line)); then
        staging_fail "the staged artifact is not uploaded after, and only after, the verdict"
    fi
    for cell in 'stem: linux-x86_64, runner: ubuntu-latest, backend: linux-bubblewrap, upgrades: true, rollback: true' \
                'stem: linux-aarch64, runner: ubuntu-24.04-arm, backend: linux-bubblewrap, upgrades: true, rollback: false' \
                'stem: macos-aarch64, runner: macos-latest, backend: macos-seatbelt, upgrades: false, rollback: false' \
                'stem: macos-x86_64, runner: macos-15-intel, backend: macos-seatbelt, upgrades: false, rollback: false'; do
        grep -qF -- "- { $cell }" <<<"$(staging_job stage-unix)" || staging_fail "stage-unix lost the cell { $cell }"
    done

    # The rollback cell names no release: the drill says which one it rolls
    # back to, so the release that follows moves one line and no workflow.
    if ! rollback=$(staging_block rollback); then
        staging_fail "release.yml has no rollback block for this check to read"
    else
        grep -qF "sed -n 's/^readonly PRIOR_TAG=//p' scripts/sh/rollback-drill.sh" <<<"$rollback" ||
            staging_fail "the rollback cell does not read PRIOR_TAG from scripts/sh/rollback-drill.sh"
        if named=$(grep -E '[0-9]+\.[0-9]+\.[0-9]+' <<<"$rollback"); then
            staging_fail "the rollback cell names a release: $named"
        fi
    fi
    # `crucible update` is staged on every platform a release is built for:
    # each build job builds the releases the cells move between, and each
    # cell runs on what those builds made.
    for job in build-linux build freebsd-x86_64; do
        body=$(staging_job "$job")
        grep -qF 'tests/fixtures/installer/update-build.sh' <<<"$body" ||
            staging_fail "$job builds none of the releases the update cells move between"
        grep -qF 'name: update-' <<<"$body" || staging_fail "$job uploads no update- artifact"
    done
    for cell in 'stem: linux-x86_64, runner: ubuntu-latest, backend: linux-bubblewrap' \
                'stem: linux-aarch64, runner: ubuntu-24.04-arm, backend: linux-bubblewrap' \
                'stem: macos-aarch64, runner: macos-latest, backend: macos-seatbelt' \
                'stem: macos-x86_64, runner: macos-15-intel, backend: macos-seatbelt'; do
        grep -qF -- "- { $cell }" <<<"$(staging_job stage-update-unix)" ||
            staging_fail "stage-update-unix lost the cell { $cell }"
    done
    for cell in 'stem: windows-x86_64, runner: windows-latest' 'stem: windows-aarch64, runner: windows-11-arm'; do
        grep -qF -- "- { $cell }" <<<"$(staging_job stage-update-windows)" ||
            staging_fail "stage-update-windows lost the cell { $cell }"
    done
    for job in stage-update-unix stage-update-freebsd; do
        grep -qF 'bash tests/fixtures/installer/update-cells.sh' <<<"$(staging_job "$job")" ||
            staging_fail "$job does not run tests/fixtures/installer/update-cells.sh"
    done
    canary_jobs=$(sed -n 's/^  \([A-Za-z0-9_-]*\):$/\1/p' <(sed -n '/^jobs:$/,$p' .github/workflows/release-canary.yml) | tr '\n' ' ')
    [[ $canary_jobs == "latest container windows " ]] ||
        staging_fail "release-canary.yml runs '$canary_jobs', not latest, container and windows"
    grep -qF 'scripts/ps1/release-canary.ps1' .github/workflows/release-canary.yml ||
        staging_fail "release-canary.yml does not run scripts/ps1/release-canary.ps1"

    # The shell that decides, run against fixtures. A block that reads an
    # Actions expression could not run here, and would be a block whose
    # decision nobody tested, so one is refused.
    staging_scratch=$(mktemp -d)
    mkdir -p "$staging_scratch/bin"
    if ! command -v sha256sum >/dev/null; then
        printf '#!/bin/sh\nexec shasum -a 256 "$@"\n' >"$staging_scratch/bin/sha256sum"
    fi
    # `gh api PATH` answers with the file named for PATH, and `gh release
    # download` copies what a release is made to hold. Anything else is an error.
    cat >"$staging_scratch/bin/gh" <<'GH'
#!/usr/bin/env bash
case $1 in
    api)
        answer=$FAKE_GH/api/$(printf '%s' "$2" | tr '/?&=' '____').json
        [[ $# == 2 && -f $answer ]] || { echo "fake gh: nothing for $*" >&2; exit 1; }
        cat "$answer"
        ;;
    release)
        [[ $2 == download ]] || { echo "fake gh: no release $2" >&2; exit 1; }
        shift 2
        dir=.
        while (($#)); do
            case $1 in --dir) dir=$2; shift 2 ;; *) shift ;; esac
        done
        mkdir -p "$dir" && cp "$FAKE_GH"/release/* "$dir"/
        ;;
    *) echo "fake gh: $1 is not faked" >&2; exit 1 ;;
esac
GH
    chmod 755 "$staging_scratch"/bin/*
    staging_path=$staging_scratch/bin:$PATH
    staging_blocks=()
    for name in 'promote by digest' 'staged verdict' 'staging run' 'published as staged' 'update pair'; do
        if ! body=$(staging_block "$name"); then
            staging_fail "release.yml has no '$name' block for this check to run"
        elif grep -qF '${{' <<<"$body"; then
            staging_fail "the '$name' block reads an Actions expression, so it cannot be run here"
        else
            staging_blocks+=("$name")
            printf '%s\n' "$body" >"$staging_scratch/$name.sh"
        fi
    done
    staging_has() { [[ " ${staging_blocks[*]} " == *" $1 "* ]]; }
    # A release made of six small files, and the sums its staging run kept.
    staging_release() {
        rm -rf "$1" && mkdir -p "$1"
        for asset in crucible-1.2.3-linux-x86_64.tar.gz crucible-1.2.3-windows-x86_64.exe \
                     crucible-sandbox-broker-1.2.3-windows-x86_64.exe install.sh uninstall.sh install.ps1; do
            printf '%s bytes\n' "$asset" >"$1/$asset"
        done
        (cd "$1" && sha256sum -- * >"$staging_scratch/staged.sums")
        printf 'notes\n' >"$1/NOTES.md"
    }
    staging_expect() {
        local expect=$1 what=$2 status=$3
        if [[ $expect == pass && $status != 0 ]]; then
            staging_fail "$what: refused, expected to pass"
            sed 's/^/         /' "$staging_scratch/last.log"
        elif [[ $expect == refuse && $status == 0 ]]; then
            staging_fail "$what: passed, expected a refusal"
        fi
    }

    if staging_has 'promote by digest'; then
        block=$(<"$staging_scratch/promote by digest.sh")
        assets=$staging_scratch/assets
        sums=STAGED_SUMS=$staging_scratch/staged.sums
        staging_release "$assets"
        status=0; staging_run "$block" "$assets" PATH="$staging_path" "$sums" || status=$?
        staging_expect pass "promote: the staged bytes" "$status"
        cmp -s "$assets/SHA256SUMS" "$staging_scratch/staged.sums" ||
            staging_fail "promote: the published SHA256SUMS is not the staged one"
        # The failing-first case: a rebuilt archive is a different archive.
        staging_release "$assets"
        printf 'rebuilt\n' >>"$assets/crucible-1.2.3-linux-x86_64.tar.gz"
        status=0; staging_run "$block" "$assets" PATH="$staging_path" "$sums" || status=$?
        staging_expect refuse "promote: an archive whose digest is not the staged one" "$status"
        staging_release "$assets"
        printf 'extra\n' >"$assets/crucible-1.2.3-macos-aarch64.tar.gz"
        status=0; staging_run "$block" "$assets" PATH="$staging_path" "$sums" || status=$?
        staging_expect refuse "promote: an archive the staging run never checked" "$status"
        staging_release "$assets"
        rm "$assets/install.ps1"
        status=0; staging_run "$block" "$assets" PATH="$staging_path" "$sums" || status=$?
        staging_expect refuse "promote: a staged file missing" "$status"
    fi

    if staging_has 'staged verdict'; then
        block=$(<"$staging_scratch/staged verdict.sh")
        for needs in 'pass {"a":{"result":"success"},"b":{"result":"success"}}' \
                     'refuse {"a":{"result":"success"},"b":{"result":"failure"}}' \
                     'refuse {"a":{"result":"success"},"b":{"result":"skipped"}}' \
                     'refuse {"a":{"result":"cancelled"},"b":{"result":"success"}}' \
                     'refuse {}' 'refuse '; do
            status=0; staging_run "$block" "$staging_scratch" PATH="$staging_path" NEEDS="${needs#* }" || status=$?
            staging_expect "${needs%% *}" "staged verdict: ${needs#* }" "$status"
        done
    fi

    if staging_has 'staging run'; then
        block=$(<"$staging_scratch/staging run.sh")
        # A commit's tree, a dispatched run of one commit, and what it kept.
        staging_api() { printf '%s\n' "$2" >"$staging_scratch/gh/api/$(printf '%s' "$1" | tr '/?&=' '____').json"; }
        staging_find() {
            local expect=$1 what=$2 runs=$3
            shift 3
            rm -rf "$staging_scratch/gh" && mkdir -p "$staging_scratch/gh/api"
            staging_api repos/o/r/git/commits/tagged '{"tree":{"sha":"t1"}}'
            staging_api repos/o/r/git/commits/same-tree '{"tree":{"sha":"t1"}}'
            staging_api repos/o/r/git/commits/other-tree '{"tree":{"sha":"t2"}}'
            staging_api 'repos/o/r/actions/workflows/release.yml/runs?event=workflow_dispatch&per_page=100' "{\"workflow_runs\":[$runs]}"
            # `ID=JSON` is what run ID kept; `jobs:ID=JSON` is the jobs it ran.
            local fixture
            for fixture in "$@"; do
                case $fixture in
                    jobs:*) fixture=${fixture#jobs:}
                            staging_api "repos/o/r/actions/runs/${fixture%%=*}/jobs?per_page=100" "${fixture#*=}" ;;
                    *) staging_api "repos/o/r/actions/runs/${fixture%%=*}/artifacts?name=staged" "${fixture#*=}" ;;
                esac
            done
            : >"$staging_scratch/output"
            status=0
            staging_run "$block" "$staging_scratch" PATH="$staging_path" FAKE_GH="$staging_scratch/gh" \
                GITHUB_REPOSITORY=o/r GITHUB_SHA=tagged GITHUB_OUTPUT="$staging_scratch/output" || status=$?
            staging_expect "$expect" "staging run: $what" "$status"
        }
        staging_dispatch() { printf '{"id":%s,"event":"workflow_dispatch","status":"%s","head_sha":"%s","head_repository":{"full_name":"%s"},"html_url":"u"}' "$1" "${4:-completed}" "$2" "${3:-o/r}"; }
        # Every `staged` job below ran from 01:00 to 01:10, and the artifact it
        # kept was made at 01:09 unless a case says otherwise.
        at() { printf '2026-10-04T%s:00Z' "$1"; }
        artifact() { printf '{"name":"staged","expired":false,"created_at":"%s","updated_at":"%s"}' "$1" "${2:-$1}"; }
        staging_kept() { printf '{"total_count":%s,"artifacts":[%s]}' "$1" "$2"; }
        kept=$(staging_kept 1 "$(artifact "$(at 01:09)")")
        none='{"total_count":0,"artifacts":[]}'
        staging_find refuse "no staging run at all" ''
        # The restoration case: a stage that failed kept no verdict, and
        # leaves nothing a tag could publish.
        staging_find refuse "a run of this tree whose stage failed" "$(staging_dispatch 11 same-tree)" "11=$none"
        staging_find refuse "a staged run of another tree" "$(staging_dispatch 12 other-tree)" "12=$kept"
        staging_find refuse "a staged run from another repository" "$(staging_dispatch 13 tagged x/r)" "13=$kept"
        staging_find refuse "a staged run whose verdict expired" "$(staging_dispatch 14 tagged)" \
            '14={"total_count":1,"artifacts":[{"name":"staged","expired":true}]}'
        # Any action in a staging run can upload an artifact named `staged`, so
        # the artifact counts only beside a `staged` job that passed.
        staging_jobs() { printf '{"total_count":%s,"jobs":[%s]}' "$1" "$2"; }
        verdict() { printf '{"name":"staged","conclusion":"%s","started_at":"%s","completed_at":"%s"}' "$1" "${2:-$(at 01:00)}" "${3:-$(at 01:10)}"; }
        cell='{"name":"staged linux-x86_64","conclusion":"success"}'
        staging_find refuse "a staged artifact whose staged job failed" "$(staging_dispatch 17 tagged)" "17=$kept" \
            "jobs:17=$(staging_jobs 2 "$cell,$(verdict failure)")"
        staging_find refuse "a staged artifact whose staged job has not finished" "$(staging_dispatch 18 tagged)" "18=$kept" \
            "jobs:18=$(staging_jobs 1 '{"name":"staged","conclusion":null}')"
        staging_find refuse "a staged artifact from a run with no staged job" "$(staging_dispatch 19 tagged)" "19=$kept" \
            "jobs:19=$(staging_jobs 1 "$cell")"
        staging_find refuse "a staged artifact from a run with two staged jobs" "$(staging_dispatch 20 tagged)" "20=$kept" \
            "jobs:20=$(staging_jobs 2 "$(verdict success),$(verdict success)")"
        staging_find refuse "a staged artifact from a run with more jobs than one page" "$(staging_dispatch 21 tagged)" "21=$kept" \
            "jobs:21=$(staging_jobs 101 "$(verdict success)")"
        staging_find refuse "a staged run that has not finished" "$(staging_dispatch 22 tagged o/r in_progress)" "22=$kept" \
            "jobs:22=$(staging_jobs 1 "$(verdict success)")"
        # A job outside the verdict's needs can outlive it, so an artifact
        # counts only when it was made, and last changed, while `staged` ran.
        staging_find refuse "a staged artifact made after its staged job finished" "$(staging_dispatch 23 tagged)" \
            "23=$(staging_kept 1 "$(artifact "$(at 02:00)")")" "jobs:23=$(staging_jobs 1 "$(verdict success)")"
        staging_find refuse "a staged artifact changed after its staged job finished" "$(staging_dispatch 24 tagged)" \
            "24=$(staging_kept 1 "$(artifact "$(at 01:09)" "$(at 02:00)")")" "jobs:24=$(staging_jobs 1 "$(verdict success)")"
        staging_find refuse "a staged artifact made before its staged job started" "$(staging_dispatch 25 tagged)" \
            "25=$(staging_kept 1 "$(artifact "$(at 00:59)")")" "jobs:25=$(staging_jobs 1 "$(verdict success)")"
        staging_find refuse "two staged artifacts" "$(staging_dispatch 26 tagged)" \
            "26=$(staging_kept 2 "$(artifact "$(at 01:08)"),$(artifact "$(at 01:09)")")" \
            "jobs:26=$(staging_jobs 1 "$(verdict success)")"
        # A time that cannot be read is a time that cannot be shown inside.
        staging_find refuse "a staged artifact with no creation time" "$(staging_dispatch 27 tagged)" \
            '27={"total_count":1,"artifacts":[{"name":"staged","expired":false,"updated_at":"2026-10-04T01:09:00Z"}]}' \
            "jobs:27=$(staging_jobs 1 "$(verdict success)")"
        staging_find refuse "a staged job whose finish cannot be read" "$(staging_dispatch 28 tagged)" "28=$kept" \
            "jobs:28=$(staging_jobs 1 "$(verdict success "$(at 01:00)" soon)")"
        staging_find refuse "times with no offset" "$(staging_dispatch 29 tagged)" \
            "29=$(staging_kept 1 "$(artifact 2026-10-04T01:09:00)")" \
            "jobs:29=$(staging_jobs 1 "$(verdict success 2026-10-04T01:00:00 2026-10-04T01:10:00)")"
        staging_find pass "a staged artifact made as its staged job started and changed as it finished" "$(staging_dispatch 30 tagged)" \
            "30=$(staging_kept 1 "$(artifact "$(at 01:00)" "$(at 01:10)")")" "jobs:30=$(staging_jobs 1 "$(verdict success)")"
        staging_find pass "a staged run of this tree" \
            "$(staging_dispatch 17 tagged),$(staging_dispatch 15 same-tree),$(staging_dispatch 16 tagged)" \
            "17=$kept" "jobs:17=$(staging_jobs 2 "$cell,$(verdict failure)")" \
            "15=$kept" "jobs:15=$(staging_jobs 2 "$cell,$(verdict success)")" "16=$none"
        [[ $(<"$staging_scratch/output") == run=15 ]] ||
            staging_fail "staging run: named '$(<"$staging_scratch/output")', expected run=15"
        unset -f staging_dispatch staging_jobs verdict at artifact staging_kept
    fi

    if staging_has 'published as staged'; then
        block=$(<"$staging_scratch/published as staged.sh")
        published() {
            local expect=$1 what=$2
            rm -rf "$staging_scratch/gh" "$staging_scratch/promote" && mkdir -p "$staging_scratch/promote"
            staging_release "$staging_scratch/gh/release"
            rm "$staging_scratch/gh/release/NOTES.md"
            cp "$staging_scratch/staged.sums" "$staging_scratch/gh/release/SHA256SUMS"
            "${@:3}"
            status=0
            staging_run "$block" "$staging_scratch/promote" PATH="$staging_path" FAKE_GH="$staging_scratch/gh" \
                STAGED_SUMS="$staging_scratch/staged.sums" GITHUB_REF_NAME=v1.2.3 GITHUB_REPOSITORY=o/r || status=$?
            staging_expect "$expect" "published as staged: $what" "$status"
        }
        published pass "the staged bytes" true
        published refuse "an asset changed after staging" \
            sh -c "printf x >>'$staging_scratch/gh/release/install.sh'"
        published refuse "an asset the staging run never checked" \
            sh -c "printf x >'$staging_scratch/gh/release/crucible-1.2.3-macos-aarch64.tar.gz'"
        published refuse "a staged asset missing" rm "$staging_scratch/gh/release/install.ps1"
        published refuse "a SHA256SUMS that is not the staged one" \
            sh -c "printf '\n' >>'$staging_scratch/gh/release/SHA256SUMS'"
        unset -f published
    fi

    if staging_has 'update pair'; then
        block=$(<"$staging_scratch/update pair.sh")
        # The releases the gate names, for a manifest VERSION and the drill's
        # PRIOR_TAG line, as the outputs it writes, joined on one line.
        pair() {
            local expect=$1 version=$2 tag_line=$3 named=${4:-}
            rm -rf "$staging_scratch/pair" && mkdir -p "$staging_scratch/pair/scripts/sh"
            printf '%s\n' '#!/usr/bin/env bash' "$tag_line" >"$staging_scratch/pair/scripts/sh/rollback-drill.sh"
            : >"$staging_scratch/pair/output"
            status=0
            staging_run "$block" "$staging_scratch/pair" PATH="$staging_path" VERSION="$version" \
                GITHUB_OUTPUT="$staging_scratch/pair/output" || status=$?
            staging_expect "$expect" "update pair: VERSION $version with '$tag_line'" "$status"
            if [[ $expect == pass && $(paste -sd' ' "$staging_scratch/pair/output") != "$named" ]]; then
                staging_fail "update pair: VERSION $version named '$(paste -sd' ' "$staging_scratch/pair/output")', expected '$named'"
            fi
        }
        pair pass 1.4.0 'readonly PRIOR_TAG=v1.4.0' 'prior=1.4.0 older=1.5.0 newer=1.5.1 build-older=true'
        pair pass 1.5.0 'readonly PRIOR_TAG=v1.4.0' 'prior=1.4.0 older=1.5.0 newer=1.5.1 build-older=false'
        pair pass 1.10.2 'readonly PRIOR_TAG=v1.9.0' 'prior=1.9.0 older=1.10.2 newer=1.10.3 build-older=false'
        pair refuse 1.3.9 'readonly PRIOR_TAG=v1.4.0'
        pair refuse 1.5.0 'PRIOR_TAG=v1.4.0'
        pair refuse 1.5.0 'readonly PRIOR_TAG=1.4.0'
        pair refuse 1.5 'readonly PRIOR_TAG=v1.4.0'
        if named=$(grep -E '[0-9]+\.[0-9]+\.[0-9]+' "$staging_scratch/update pair.sh"); then
            staging_fail "the update pair names a release: $named"
        fi
        unset -f pair
    fi
    rm -rf "$staging_scratch"
fi

section "github actions pinning"
workflow_count=0
if [[ -d .github/workflows ]]; then
    while IFS= read -r workflow; do
        workflow_count=$((workflow_count + 1))
    done < <(find .github/workflows -maxdepth 1 -type f \( -name '*.yml' -o -name '*.yaml' \))
    floating=$(grep -rn 'uses:' .github/workflows .github/actions |
        grep -vE 'uses: *\./' |
        grep -vE 'uses: *[^@]+@[0-9a-f]{40} +# ' || true)
    if [[ -n "$floating" ]]; then
        printf '    FAIL not pinned to a commit sha:\n%s\n' "$floating"
        failed=1
    fi
fi
if ((workflow_count == 0)); then
    printf '    FAIL no workflow files found; this check measured nothing\n'
    failed=1
fi

close_section

if ((any)); then
    echo
    echo "FAILED — see the lines marked FAIL above, under:"
    printf '    %s\n' "${failures[@]}"
    exit 1
fi

echo
echo "all repository checks passed"
