//! What `/catalog` draws of what the door listed, which entries a query keeps,
//! and what an add and a check against the receipts say.

use crucible_external_harnesses::store::{Differs, Mismatch};
use crucible_types::AgentKey;

use super::*;

/// What the door lists of `key`, offered at `offered`, under `license`,
/// holding `installed`.
fn listed(key: &str, offered: &[&str], license: &str, installed: &[&str]) -> door::Listed {
    door::Listed {
        agent: AgentKey::new(key).expect("an agent key"),
        offered: offered.iter().map(|&version| version.into()).collect(),
        unoffered: None,
        license: license.into(),
        terms: None,
        caution: None,
        installed: Ok(installed.iter().map(|&version| version.into()).collect()),
        keeps_no_sign_in: false,
        registry: false,
        probed: None,
        own: None,
    }
}

/// Three agents, two of them under the same licence.
fn three() -> Listing {
    Listing::new(
        vec![
            listed("goose", &["1.0.0"], "Apache-2.0", &[]),
            listed("opencode", &["0.9.1", "0.9.0"], "MIT", &["0.9.0"]),
            listed("aider", &["2.1.0"], "MIT", &[]),
        ],
        false,
        None,
        None,
    )
}

/// The rows `listing` lays out at `columns` in `room`, as text.
fn drawn(listing: &mut Listing, columns: usize, room: usize) -> Vec<String> {
    listing
        .laid(columns, room, Glyphs::Unicode)
        .0
        .iter()
        .map(Row::text)
        .collect()
}

/// `text` typed into the listing's search line, a key at a time.
fn typed(listing: &mut Listing, text: &str) {
    for c in text.chars() {
        assert_eq!(listing.pressed(Pressed::Key(Key::Char(c))), Moved::Redraw);
    }
}

/// The keys of the agents `listing` keeps, as its last frame found them.
fn kept(listing: &Listing) -> Vec<&str> {
    listing
        .found
        .iter()
        .filter_map(|&at| listing.agents.get(at))
        .map(|entry| entry.listed.agent.as_str())
        .collect()
}

#[test]
fn an_entry_is_its_key_and_newest_version_over_its_licence_and_what_is_held() {
    let mut listing = three();
    let rows = drawn(&mut listing, 100, 30).join("\n");

    assert!(rows.contains("ACP Registry · 3 of 3 offered"), "{rows}");
    assert!(rows.contains("goose 1.0.0"), "{rows}");
    assert!(rows.contains("Apache-2.0 · not installed"), "{rows}");
    assert!(rows.contains("opencode 0.9.1"), "{rows}");
    assert!(rows.contains("MIT · installed"), "{rows}");
    // An entry names no version it holds: one cut short would read as
    // another, and the preview and the agent's screen say them whole.
    assert!(!rows.contains("installed 0.9"), "{rows}");
    assert_eq!(kept(&listing), ["goose", "opencode", "aider"]);
}

#[test]
fn the_preview_holds_the_licence_the_versions_held_the_terms_and_the_caution() {
    let mut agent = listed("opencode", &["0.9.1", "0.9.0"], "MIT", &["0.9.1", "0.9.0"]);
    agent.terms = Some("https://example.com/opencode/terms".into());
    agent.caution = Some("Read the opencode terms first.".into());
    let mut listing = Listing::new(vec![agent], false, None, None);

    let rows = drawn(&mut listing, 100, 30).join("\n");
    for told in [
        "Licence: MIT.",
        "Installed, each with a receipt: 0.9.1, 0.9.0.",
        "Terms: https://example.com/opencode/terms",
        "Caution: Read the opencode terms first.",
    ] {
        assert!(rows.contains(told), "{told}: {rows}");
    }
}

#[test]
fn what_the_catalog_says_of_an_agent_cannot_draw_a_line_or_reach_the_terminal() {
    let mut hostile = listed("goose", &["1.0\u{1b}[2J"], "MIT\nfake: line", &["0.1\u{7}"]);
    hostile.terms = Some("https://example.com/\u{1b}]8;;x\u{7}".into());
    hostile.caution = Some("read\u{202e}this\nfirst".into());
    let mut listing = Listing::new(vec![hostile], false, None, None);

    let rows = drawn(&mut listing, 120, 30);
    let told = provenance(&listing.agents.first().expect("an entry").listed, None);

    for line in rows.iter().chain(&told) {
        assert!(
            !line.chars().any(|c| c.is_control() || c == '\u{202e}'),
            "{line:?}"
        );
    }
    let rows = rows.join("\n");
    assert!(rows.contains("goose 1.0\\u{1b}[2J"), "{rows}");
    assert!(rows.contains("MIT\\nfake: line"), "{rows}");
    let told = told.join("\n");
    assert!(
        told.contains("Terms: https://example.com/\\u{1b}]8;;x\\u{7}"),
        "{told}"
    );
    assert!(
        told.contains("Caution: read\\u{202e}this\\nfirst"),
        "{told}"
    );
    assert!(
        told.contains("Installed, each with a receipt: 0.1\\u{7}."),
        "{told}"
    );
}

#[test]
fn what_is_typed_keeps_the_agents_whose_key_or_licence_holds_it() {
    let mut listing = three();
    drawn(&mut listing, 100, 30);

    typed(&mut listing, "mit");
    let rows = drawn(&mut listing, 100, 30).join("\n");
    assert_eq!(kept(&listing), ["opencode", "aider"]);
    assert!(rows.contains("ACP Registry · 2 of 3 offered"), "{rows}");
    assert!(!rows.contains("goose"), "{rows}");

    listing.query.clear();
    typed(&mut listing, "GOO");
    drawn(&mut listing, 100, 30);
    assert_eq!(kept(&listing), ["goose"]);
}

#[test]
fn a_query_that_keeps_nothing_says_so_and_enter_takes_nothing() {
    let mut listing = three();
    let _ = listing.query.paste("zzz\u{1b}[2J");
    let rows = drawn(&mut listing, 100, 30);

    assert!(kept(&listing).is_empty());
    for row in &rows {
        assert!(!row.chars().any(char::is_control), "{row:?}");
    }
    let rows = rows.join("\n");
    assert!(rows.contains("no agent matches \"zzz"), "{rows}");
    assert_eq!(listing.pressed(Pressed::Key(Key::Enter)), Moved::Still);
    assert!(listing.marked().is_none());
}

#[test]
fn the_mark_walks_the_kept_agents_and_enter_takes_the_one_it_is_on() {
    let mut listing = three();
    drawn(&mut listing, 100, 30);

    assert_eq!(listing.pressed(Pressed::Up), Moved::Still);
    assert_eq!(listing.pressed(Pressed::Down), Moved::Redraw);
    assert_eq!(listing.pressed(Pressed::Down), Moved::Redraw);
    assert_eq!(listing.pressed(Pressed::Down), Moved::Still);
    assert_eq!(listing.pressed(Pressed::Key(Key::Enter)), Moved::Took);
    let marked = listing.marked().expect("an agent marked");
    assert_eq!(marked.listed.agent.as_str(), "aider");

    // A query that narrows the list walks the mark back to its top.
    typed(&mut listing, "o");
    drawn(&mut listing, 100, 30);
    let marked = listing.marked().expect("an agent marked");
    assert_eq!(marked.listed.agent.as_str(), "goose");
}

#[test]
fn escape_clears_what_was_typed_before_it_leaves() {
    let mut listing = three();
    typed(&mut listing, "mit");

    assert_eq!(listing.pressed(Pressed::Escape), Moved::Redraw);
    assert!(listing.query.is_empty());
    assert_eq!(listing.pressed(Pressed::Escape), Moved::Left);
    assert_eq!(listing.pressed(Pressed::Key(Key::Interrupt)), Moved::Left);
}

#[test]
fn an_agents_screen_tells_where_it_comes_from() {
    let mut agent = listed("goose", &["1.1.0", "1.0.0"], "Apache-2.0", &["1.0.0"]);
    agent.terms = Some("https://example.com/goose/terms".into());
    agent.caution = Some("Read the goose terms first.".into());
    agent.keeps_no_sign_in = true;

    assert_eq!(
        provenance(&agent, None),
        [
            "Offered: 1.1.0, 1.0.0.",
            "Licence: Apache-2.0.",
            "Terms: https://example.com/goose/terms",
            "Caution: Read the goose terms first.",
            "Installed, each with a receipt: 1.0.0.",
            UNKEPT_SIGN_IN,
        ]
    );
}

#[test]
fn a_long_list_of_versions_names_the_first_few_and_counts_the_rest() {
    let offered: Vec<String> = (0..12).map(|minor| format!("1.{minor}.0")).collect();
    let offered: Vec<&str> = offered.iter().map(String::as_str).collect();
    let agent = listed("goose", &offered, "MIT", &[]);

    let told = provenance(&agent, None);
    let first = told.first().expect("the versions offered");
    assert!(first.starts_with("Offered: 1.0.0, 1.1.0, "), "{first}");
    assert!(first.ends_with("1.7.0, and 4 more."), "{first}");
}

#[test]
fn a_store_that_could_not_be_read_says_so_on_the_entry_and_why_on_the_screen() {
    let mut agent = listed("goose", &["1.0.0"], "MIT", &[]);
    agent.installed = Err("permission\u{1b} denied".into());
    let mut listing = Listing::new(vec![agent], false, None, None);

    let rows = drawn(&mut listing, 100, 30).join("\n");
    assert!(rows.contains("MIT · the store could not be read"), "{rows}");
    let told = provenance(&listing.agents.first().expect("an entry").listed, None);
    assert!(
        told.contains(&"The install store could not be read: permission\\u{1b} denied".to_owned()),
        "{told:?}"
    );
}

#[test]
fn the_closing_lines_say_more_are_offered_and_that_the_catalog_was_not_refreshed() {
    let mut listing = Listing::new(
        vec![listed("goose", &["1.0.0"], "MIT", &[])],
        true,
        Some(&FetchError::Status(503)),
        None,
    );

    let rows = drawn(&mut listing, 200, 30).join("\n");
    assert!(rows.contains(MORE), "{rows}");
    assert!(
        rows.contains(
            "the catalog could not be refreshed, so this is what was believed before: \
             the catalog host answered 503"
        ),
        "{rows}"
    );
}

/// What `printed` says of `listing` on a window `columns` wide, a row each.
fn said(listing: &Listing, columns: usize) -> Vec<String> {
    let mut renderer = Renderer::new(crucible_tui::Recording::new(columns, 24));
    printed(&mut renderer, listing, Glyphs::Unicode).expect("the terminal to be written");
    renderer.terminal().picture().said()
}

#[test]
fn with_no_list_to_stand_each_agent_is_printed_on_a_line_of_its_own_escaped_and_cut() {
    let long = format!("MIT\n{}", "x".repeat(300));
    let listing = Listing::new(
        vec![
            listed("goose", &["1.0.0"], "Apache-2.0", &[]),
            listed("opencode", &["0.9.1", "0.9.0"], "MIT", &["0.9.1", "0.9.0"]),
            listed("aider", &["2.1\u{1b}[2J"], &long, &[]),
        ],
        true,
        None,
        None,
    );

    // Wide enough that no line folds, so a row is a line said.
    let rows = said(&listing, 400);
    let cut = format!("MIT\\n{}…", "x".repeat(256 - "MIT\\n".len()));
    assert_eq!(
        rows,
        [
            "goose 1.0.0 · Apache-2.0 · not installed".to_owned(),
            // Folded rather than cut, so it names the versions held.
            "opencode 0.9.1 · MIT · installed 0.9.1, 0.9.0".to_owned(),
            format!("aider 2.1\\u{{1b}}[2J · {cut} · not installed"),
            MORE.to_owned(),
        ]
    );
}

/// `/catalog` lists what crucible installs: an agent the door listed only
/// as the user's own program, since crucible installs no version of it, is
/// left out, neither counted among those offered nor said to be one more.
#[test]
fn catalog_leaves_out_an_entry_crucible_does_not_install() {
    let cursor = door::Listed {
        unoffered: Some("the ACP Registry gives cursor no SHA-256".into()),
        own: Some(std::path::PathBuf::from("/opt/tools/cursor-agent")),
        registry: true,
        ..listed("cursor", &[], "Proprietary", &[])
    };
    let mut listing = Listing::new(
        vec![listed("goose", &["1.0.0"], "Apache-2.0", &[]), cursor],
        false,
        None,
        None,
    );

    let rows = drawn(&mut listing, 100, 30).join("\n");

    assert!(rows.contains("ACP Registry · 1 of 1 offered"), "{rows}");
    assert!(!rows.contains("cursor"), "{rows}");
    assert!(!rows.contains(MORE), "{rows}");
    assert_eq!(kept(&listing), ["goose"]);
    assert_eq!(
        said(&listing, 400),
        ["goose 1.0.0 · Apache-2.0 · not installed"]
    );
}

/// `/catalog` says more are offered only where an agent crucible installs
/// was past the most the door names, whatever the door says of the rest: one
/// past it that the door would list only as the user's own program is not one
/// more to a list of what crucible installs.
#[test]
fn catalog_says_no_more_for_an_entry_crucible_does_not_install() {
    let goose = || vec![listed("goose", &["1.0.0"], "Apache-2.0", &[])];

    let own_past = Listing::catalog(
        goose(),
        door::Installable {
            more: false,
            ..door::Installable::default()
        },
        None,
        None,
    );
    let offered_past = Listing::catalog(
        goose(),
        door::Installable {
            more: true,
            ..door::Installable::default()
        },
        None,
        None,
    );

    assert_eq!(
        said(&own_past, 400),
        ["goose 1.0.0 · Apache-2.0 · not installed"]
    );
    assert_eq!(
        said(&offered_past, 400),
        ["goose 1.0.0 · Apache-2.0 · not installed", MORE]
    );
}

/// `/catalog` says where its rows come from only where that line stands
/// beside the rows it keeps: the registry line the door gave for an agent it
/// listed only as the user's own program is not shown, and one beside a
/// registry row crucible installs is.
#[test]
fn catalog_says_the_registry_source_only_beside_what_it_keeps() {
    let line = "Source: ACP Registry, read 2026-11-11; not reviewed by Crucible.";
    let cursor = door::Listed {
        unoffered: Some("the ACP Registry gives cursor no SHA-256".into()),
        own: Some(std::path::PathBuf::from("/opt/tools/cursor-agent")),
        registry: true,
        ..listed("cursor", &[], "Proprietary", &[])
    };
    let goose = door::Listed {
        registry: true,
        ..listed("goose", &["1.0.0"], "Apache-2.0", &[])
    };

    let own_only = Listing::catalog(
        vec![listed("aider", &["2.1.0"], "MIT", &[]), cursor],
        door::Installable::default(),
        None,
        Some(line),
    );
    let offered = Listing::catalog(
        vec![goose],
        door::Installable {
            registry: true,
            ..door::Installable::default()
        },
        None,
        Some(line),
    );

    assert_eq!(said(&own_only, 400), ["aider 2.1.0 · MIT · not installed"]);
    assert_eq!(
        said(&offered, 400),
        ["goose 1.0.0 · Apache-2.0 · not installed", line]
    );
}

#[test]
fn an_empty_catalog_says_that_none_is_offered() {
    let listing = Listing::new(Vec::new(), false, None, None);

    assert_eq!(said(&listing, 80), [NONE_OFFERED]);
}

#[test]
fn an_add_names_the_instance_written_which_is_the_last_the_door_gives() {
    let said = added(&door::Outcome::Moved {
        agent: AgentKey::new("goose").expect("an agent key"),
        how: How::Added,
        version: "1.0.0".into(),
        instances: vec!["goose".into(), "goose-2".into()],
        left: vec!["mine\u{1b}".into()],
        downloaded: false,
        standing: false,
        probe: None,
        unsmoked: None,
        unpruned: None,
    })
    .expect("an add says what came of it");

    assert_eq!(
        said,
        "Added goose 1.0.0 as the instance \"goose-2\". \"goose\" moved onto 1.0.0. \
         \"mine\\u{1b}\" changed meanwhile and were left as they are."
    );
}

#[test]
fn an_add_that_was_not_smoke_tested_or_pruned_says_why() {
    let said = added(&door::Outcome::Moved {
        agent: AgentKey::new("goose").expect("an agent key"),
        how: How::Added,
        version: "1.0.0".into(),
        instances: vec!["goose".into()],
        left: Vec::new(),
        downloaded: true,
        standing: false,
        probe: None,
        unsmoked: Some("the sandbox is off".into()),
        unpruned: Some(Box::new(AgentsError::TooLarge)),
    })
    .expect("an add says what came of it");

    assert!(
        said.starts_with("Added goose 1.0.0 as the instance \"goose\". It was not smoke-tested: the sandbox is off. Older versions were kept: "),
        "{said}"
    );
    assert!(!said.contains("! "), "{said}");
}

#[test]
fn a_move_that_is_not_an_add_is_not_said_as_one() {
    let moved = door::Outcome::Moved {
        agent: AgentKey::new("goose").expect("an agent key"),
        how: How::Installed,
        version: "1.0.0".into(),
        instances: vec!["goose".into()],
        left: Vec::new(),
        downloaded: true,
        standing: false,
        probe: None,
        unsmoked: None,
        unpruned: None,
    };

    assert!(added(&moved).is_none());
    assert!(added(&door::Outcome::Undecided).is_none());
}

#[test]
fn a_check_names_the_files_and_records_that_differ_and_counts_the_rest() {
    let mismatch = |path: String| Mismatch {
        path: path.into(),
        what: Differs::Bytes,
    };
    let found = checked(&door::Outcome::Verified {
        agent: AgentKey::new("goose").expect("an agent key"),
        versions: vec![
            ("1.0.0".into(), Vec::new()),
            ("0.9.0".into(), vec![mismatch("bin/goose\u{1b}".to_owned())]),
            (
                "0.8.0".into(),
                (0..10).map(|at| mismatch(format!("lib/{at}"))).collect(),
            ),
        ],
    })
    .expect("a check says what it found");

    let [whole, one, many] = found.as_slice() else {
        panic!("a line a version: {found:?}");
    };
    assert_eq!(
        whole,
        "1.0.0: every file and record is as recorded at install."
    );
    assert_eq!(
        one,
        "0.9.0: 1 difference from what was recorded at install: \"bin/goose\\u{1b}\"."
    );
    assert!(
        many.starts_with("0.8.0: 10 differences from what was recorded at install: \"lib/0\", "),
        "{many}"
    );
    assert!(many.ends_with("\"lib/7\" and 2 more."), "{many}");
    assert!(checked(&door::Outcome::Undecided).is_none());
}

#[test]
fn a_check_is_told_on_the_screen_after_what_the_store_holds() {
    let agent = listed("goose", &["1.0.0"], "MIT", &["1.0.0"]);
    let found = vec!["1.0.0: every file and record is as recorded at install.".to_owned()];

    let told = provenance(&agent, Some(&found));
    assert_eq!(
        told.last().map(String::as_str),
        Some("1.0.0: every file and record is as recorded at install.")
    );
}

/// A list of `agents` agents, each offered at many versions under a long
/// licence, its closing lines given or not, `typed` in its search line.
fn listing(agents: usize, closing: bool, typed: &str) -> Listing {
    let offered: Vec<String> = (0..20).map(|minor| format!("1.{minor}.0")).collect();
    let offered: Vec<&str> = offered.iter().map(String::as_str).collect();
    let licence = "Apache-2.0 WITH LLVM-exception OR MIT OR Zlib OR Unlicense ".repeat(4);
    let listed: Vec<door::Listed> = (0..agents)
        .map(|at| {
            let mut agent = listed(&format!("agent-{at}"), &offered, &licence, &["1.0.0"]);
            agent.terms = Some(format!("https://example.com/{}", "terms/".repeat(40)).into());
            agent.caution = Some("Read the terms first. ".repeat(20).into());
            agent
        })
        .collect();
    let mut listing = Listing::new(listed, closing, closing.then_some(&FetchError::Late), None);
    let _ = listing.query.paste(typed);
    listing
}

#[test]
fn every_state_of_the_list_fits_every_window_it_is_given() {
    // The panel's own fit sweep, since it is laid out here and not among the
    // components the crate's sweep walks: one agent and many, with the closing
    // lines and without, a query that keeps some and one that keeps none, each
    // at every width and room the picker decides anything at, in either glyph
    // set.
    let states = [
        ("one", listing(1, false, "")),
        ("many", listing(40, false, "")),
        ("closing", listing(40, true, "")),
        ("narrowed", listing(40, true, "agent-1")),
        ("nothing kept", listing(40, true, "zzz")),
    ];
    for (state, mut panel) in states {
        for glyphs in [Glyphs::Unicode, Glyphs::Ascii] {
            for columns in 1..=200 {
                for room in [0, 1, 4, 8, 9, 10, 11, 12, 13, 14, 16, 24] {
                    let (laid, _) = panel.laid(columns, room, glyphs);
                    assert!(
                        laid.len() <= room,
                        "{state} {glyphs:?} {columns}x{room}: {} rows",
                        laid.len()
                    );
                    for row in &laid {
                        assert!(
                            row.columns() <= columns,
                            "{state} {glyphs:?} {columns}x{room}: {:?}",
                            row.text()
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn the_keys_and_the_printed_lines_are_parted_with_the_glyph_sets_own_dot() {
    // A terminal set to ASCII glyphs is not sent U+00B7, on the panel or on
    // the lines printed where there is no room for it.
    for (glyphs, takes) in [
        (Glyphs::Ascii, "Enter to open - Esc to cancel"),
        (Glyphs::Unicode, "Enter to open · Esc to cancel"),
    ] {
        let mut listing = three();
        let rows: Vec<String> = listing
            .laid(80, 24, glyphs)
            .0
            .iter()
            .map(Row::text)
            .collect();
        assert!(rows.iter().any(|row| row.contains(takes)), "{rows:?}");
    }

    let listing = Listing::new(
        vec![listed("goose", &["1.0.0"], "Apache-2.0", &[])],
        false,
        None,
        None,
    );
    let mut renderer = Renderer::new(crucible_tui::Recording::new(80, 24));
    printed(&mut renderer, &listing, Glyphs::Ascii).expect("the terminal to be written");
    let rows = renderer.terminal().picture().said();
    assert_eq!(
        rows.first().map(String::as_str),
        Some("goose 1.0.0 - Apache-2.0 - not installed")
    );
}
