use crucible_client_api::{Context, Cost, Limits, Model, Percent, Used};
use crucible_tui::{Glyphs, Key, Pressed, Recording, Renderer, Row};

use super::*;
use crate::cli::converse::tests::{asking_plan, keeping, plain};
use crate::cli::sample::Sample;

/// A session that has used nothing yet.
fn counted() -> Counted {
    Counted {
        usage: api::Usage {
            used: Used {
                cost: Cost::NotPriced,
                api_ms: 0,
                wall_ms: 0,
                added: 0,
                removed: 0,
                input: 0,
                output: 0,
                cache_read: 0,
                cache_write: 0,
                cache_write_extended: 0,
            },
            context: Context {
                model: Model::new("gpt-6-sol"),
                window: Some(872_000),
                left: Percent::new(100),
                system: 0,
                instructions: 0,
                tools: 0,
                mcp: 0,
                messages: 0,
                reserve: 0,
                free: 872_000,
                external: None,
            },
            limits: Limits::default(),
        },
        serving: None,
        execution: api::Execution::Native,
        mode: Mode::Ask,
        session: None,
    }
}

fn text(rows: &[Row]) -> Vec<String> {
    rows.iter().map(Row::text).collect()
}

/// What the panel draws at `columns` by `room`, as text.
fn drawn(panel: &mut Panel, columns: usize, room: usize) -> Vec<String> {
    text(&panel.laid(columns, room, Glyphs::Unicode).0)
}

fn key(panel: &mut Panel, pressed: Pressed) -> Moved {
    panel.walked(pressed)
}

fn typed(panel: &mut Panel, word: &str) {
    for letter in word.chars() {
        key(panel, Pressed::Key(Key::Char(letter)));
    }
}

/// Walks the mark to the row labelled `label`, from the top.
fn walk_to(panel: &mut Panel, label: &str) {
    for _ in 0..crucible_config::rows().len() {
        key(panel, Pressed::Up);
    }
    for _ in 0..crucible_config::rows().len() {
        if panel.marked_label() == Some(label) {
            return;
        }
        key(panel, Pressed::Down);
    }
    panic!("no row is labelled {label}");
}

/// An environment the launch was given holding exactly these variables.
fn launched(pairs: &[(&str, &str)]) -> crucible_app::providers::Lookup {
    let held: Vec<(String, String)> = pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();
    Box::new(move |wanted| {
        held.iter()
            .find(|(name, _)| name == wanted)
            .map(|(_, value)| value.clone())
    })
}

/// The row labelled `label`, as the panel draws it.
fn row_of(rows: &[String], label: &str) -> String {
    rows.iter()
        .find(|row| row.contains(label))
        .cloned()
        .unwrap_or_else(|| panic!("no {label} row in {rows:#?}"))
}

/// Where the pictures row is in `panel`.
fn images_at(panel: &Panel) -> usize {
    panel
        .lines
        .iter()
        .position(|line| line.row.id() == crucible_config::RowId::Images)
        .expect("a pictures row")
}

/// Where the math row is in `panel`.
fn math_at(panel: &Panel) -> usize {
    panel
        .lines
        .iter()
        .position(|line| line.row.id() == crucible_config::RowId::Math)
        .expect("a math row")
}

/// Where the diagrams row is in `panel`.
fn diagrams_at(panel: &Panel) -> usize {
    panel
        .lines
        .iter()
        .position(|line| line.row.id() == crucible_config::RowId::Diagrams)
        .expect("a diagrams row")
}

/// A style read as though the session ran on Linux, where the support table's
/// cells were judged, so a test about a drawn cell holds on every host.
fn on_linux() -> Style {
    Style::plain().running_on(crucible_tui::graphics::Platform::Linux)
}

#[test]
fn settings_tabs_switch_with_tab_shift_tab_and_the_arrows() {
    let terms = plain();
    let counted = counted();
    let mut panel = Panel::new(&terms, &counted);

    let tabs = |panel: &mut Panel| drawn(panel, 80, 40).get(2).cloned().unwrap_or_default();
    assert!(
        tabs(&mut panel).contains("‹ Config ›"),
        "{:?}",
        tabs(&mut panel)
    );

    assert_eq!(key(&mut panel, Pressed::Tab), Moved::Redraw);
    assert!(tabs(&mut panel).contains("‹ Usage ›"));
    assert!(
        drawn(&mut panel, 80, 40)
            .iter()
            .any(|row| row.starts_with("Usage"))
    );

    key(&mut panel, Pressed::Tab);
    assert!(tabs(&mut panel).contains("‹ Status ›"));
    let status = drawn(&mut panel, 80, 40);
    assert!(
        status.iter().any(|row| row.contains("Permission mode")),
        "{status:#?}"
    );
    assert!(
        status.iter().any(|row| row.contains("gpt-6-sol")),
        "{status:#?}"
    );

    key(&mut panel, Pressed::Cycle);
    assert!(tabs(&mut panel).contains("‹ Usage ›"));
    key(&mut panel, Pressed::Key(Key::Left));
    assert!(tabs(&mut panel).contains("‹ Config ›"));
    key(&mut panel, Pressed::Key(Key::Right));
    assert!(tabs(&mut panel).contains("‹ Usage ›"));

    assert_eq!(key(&mut panel, Pressed::Escape), Moved::Left);
}

#[test]
fn settings_search_filters_the_rows_by_label() {
    let terms = plain();
    let counted = counted();
    let mut panel = Panel::new(&terms, &counted);

    key(&mut panel, Pressed::Key(Key::Char('/')));
    typed(&mut panel, "them");
    let rows = drawn(&mut panel, 80, 40);
    assert!(rows.iter().any(|row| row.contains("│ them")), "{rows:#?}");
    assert!(rows.iter().any(|row| row.contains("Theme")), "{rows:#?}");
    assert!(
        rows.iter().any(|row| row.contains("Syntax theme")),
        "{rows:#?}"
    );
    assert!(!rows.iter().any(|row| row.contains("Glyphs")), "{rows:#?}");

    // Escape in the search clears it, and a second closes the panel.
    assert_eq!(key(&mut panel, Pressed::Escape), Moved::Redraw);
    let rows = drawn(&mut panel, 80, 40);
    assert!(rows.iter().any(|row| row.contains("Glyphs")), "{rows:#?}");
    assert_eq!(key(&mut panel, Pressed::Escape), Moved::Left);
}

#[test]
fn settings_enter_flips_a_flag_cycles_a_short_choice_and_steps_the_number() {
    let terms = plain();
    let counted = counted();
    let mut panel = Panel::new(&terms, &counted);

    walk_to(&mut panel, "Scroll rail");
    assert_eq!(key(&mut panel, Pressed::Key(Key::Enter)), Moved::Took);
    assert_eq!(panel.asked_word(), Some("false"));

    walk_to(&mut panel, "Glyphs");
    assert_eq!(key(&mut panel, Pressed::Key(Key::Char(' '))), Moved::Took);
    assert_eq!(panel.asked_word(), Some("ascii"));

    walk_to(&mut panel, "Mouse scroll speed");
    assert_eq!(key(&mut panel, Pressed::Key(Key::Right)), Moved::Took);
    let stepped = panel.asked_word().map(str::to_owned);
    let usual: u16 = crucible_config::row("env.CRUCIBLE_CODE_MOUSE_SCROLL_SPEED")
        .and_then(crucible_config::Row::usual)
        .and_then(|word| word.parse().ok())
        .expect("the speed has a default");
    assert_eq!(stepped, Some((usual + 1).to_string()));

    // A choice of more than three opens its options under the row.
    walk_to(&mut panel, "Theme");
    assert_eq!(key(&mut panel, Pressed::Key(Key::Enter)), Moved::Redraw);
    let rows = drawn(&mut panel, 80, 40);
    assert!(
        rows.iter().any(|row| row.trim() == "colourblind-dark"),
        "{rows:#?}"
    );
    key(&mut panel, Pressed::Down);
    assert_eq!(key(&mut panel, Pressed::Key(Key::Enter)), Moved::Took);
    assert_eq!(panel.asked_word(), Some("dark"));
}

#[test]
fn a_settings_toggle_changes_the_running_value_and_the_file() {
    let sample = Sample::new("settings-toggle");
    let terms = keeping(&sample);
    let counted = counted();
    let mut renderer = Renderer::new(Recording::new(80, 24));
    renderer.rails(true);
    let before = renderer.transcript_columns();
    let mut panel = Panel::new(&terms, &counted);

    walk_to(&mut panel, "Scroll rail");
    assert_eq!(key(&mut panel, Pressed::Key(Key::Enter)), Moved::Took);
    settle(&mut renderer, &terms, &mut panel);

    assert_eq!(
        renderer.transcript_columns(),
        before + 1,
        "the rail is gone now"
    );
    let written = std::fs::read_to_string(sample.user_file()).expect("the file was written");
    assert!(written.contains("\"scrollRail\": false"), "{written}");
    let rows = drawn(&mut panel, 80, 40);
    assert!(
        rows.iter()
            .any(|row| row.contains("Scroll rail") && row.ends_with("off")),
        "{rows:#?}"
    );

    walk_to(&mut panel, "Theme");
    key(&mut panel, Pressed::Key(Key::Enter));
    key(&mut panel, Pressed::Down);
    key(&mut panel, Pressed::Key(Key::Enter));
    settle(&mut renderer, &terms, &mut panel);
    assert_eq!(terms.chosen.get(), Some(crucible_config::ThemeChoice::Dark));
    let written = std::fs::read_to_string(sample.user_file()).expect("the file was written");
    assert!(written.contains("\"theme\": \"dark\""), "{written}");

    // A row that only a new start reads is written and says so.
    walk_to(&mut panel, "Tone");
    key(&mut panel, Pressed::Key(Key::Enter));
    settle(&mut renderer, &terms, &mut panel);
    let rows = drawn(&mut panel, 80, 40);
    assert!(
        rows.iter()
            .any(|row| row.contains("explanatory · applies at next start")),
        "{rows:#?}"
    );

    // And a panel opened again shows what was taken, not what the start read.
    let again = Panel::new(&terms, &counted);
    let mut again = again;
    let rows = drawn(&mut again, 80, 40);
    assert!(
        rows.iter()
            .any(|row| row.contains("Tone") && row.ends_with("explanatory · applies at next start")),
        "{rows:#?}"
    );
}

#[test]
fn a_settings_row_the_project_forces_is_locked_and_cannot_change() {
    let sample = Sample::new("settings-forced");
    let terms = Terms {
        settings: sample.settings(r#"{"output": {"glyphs": "ascii"}}"#),
        ..keeping(&sample)
    };
    let counted = counted();
    let mut panel = Panel::new(&terms, &counted);

    let rows = drawn(&mut panel, 80, 40);
    assert!(
        rows.iter()
            .any(|row| row.contains("Glyphs") && row.ends_with("ascii · set by project config")),
        "{rows:#?}"
    );

    walk_to(&mut panel, "Glyphs");
    assert_eq!(key(&mut panel, Pressed::Key(Key::Enter)), Moved::Redraw);
    assert_eq!(panel.asked_word(), None);
    let rows = drawn(&mut panel, 80, 40);
    assert_eq!(
        rows.last().map(String::as_str),
        Some("this value is set by the project config"),
        "{rows:#?}"
    );
    assert!(!sample.user_file().exists(), "nothing was written");
}

#[test]
fn every_settings_row_is_listed_on_the_config_tab() {
    let terms = plain();
    let counted = counted();
    let mut panel = Panel::new(&terms, &counted);

    let rows = drawn(&mut panel, 80, 200);
    for row in crucible_config::rows() {
        assert!(
            rows.iter().any(|drawn| drawn.contains(row.label())),
            "{} has no row: {rows:#?}",
            row.label()
        );
    }
}

#[test]
fn the_settings_panel_fits_every_width_and_height_or_draws_nothing() {
    let terms = plain();
    let counted = counted();

    // Every view a reader can reach: each tab, a search, an opened choice.
    let views: [&dyn Fn(&mut Panel); 5] = [
        &|_| {},
        &|panel| {
            key(panel, Pressed::Tab);
        },
        &|panel| {
            key(panel, Pressed::Cycle);
        },
        &|panel| {
            key(panel, Pressed::Key(Key::Char('/')));
            typed(panel, "cache");
        },
        &|panel| {
            walk_to(panel, "Syntax theme");
            key(panel, Pressed::Key(Key::Enter));
        },
    ];

    let mut drew_narrow = false;
    for glyphs in [Glyphs::Unicode, Glyphs::Ascii] {
        for view in &views {
            let mut panel = Panel::new(&terms, &counted);
            view(&mut panel);
            let initial_scrolled = panel.scrolled;
            let initial_furthest = panel.furthest;
            for columns in 1..=200 {
                for room in [1, 4, 8, 12, 16, 24, 60] {
                    panel.scrolled = initial_scrolled;
                    panel.furthest = initial_furthest;
                    let (rows, caret) = panel.laid(columns, room, glyphs);
                    assert!(rows.len() <= room, "{columns}x{room}: {:#?}", text(&rows));
                    for row in &rows {
                        assert!(
                            row.columns() <= columns,
                            "{columns}x{room}: {:?} is too wide",
                            row.text()
                        );
                    }
                    if let Some(caret) = caret {
                        assert!(caret.row < rows.len() && caret.column <= columns);
                    }
                    drew_narrow |= columns == NARROWEST && room == 24 && !rows.is_empty();
                }
            }
        }
    }
    assert!(drew_narrow, "the narrowest width the panel names draws it");
}

#[test]
fn a_settings_panel_in_a_window_too_small_lists_the_values_instead() {
    let mut renderer = Renderer::new(Recording::new(80, 24));
    let terms = plain();

    listed(&mut renderer, &terms).expect("the listing to be written");

    let written = renderer.terminal().picture().said().join("\n");
    assert!(written.contains("Scroll rail"), "{written}");
    assert!(written.contains("Theme"), "{written}");
}

#[test]
fn the_settings_tab_row_shows_the_open_tab_whole_at_the_narrowest_width() {
    let terms = plain();
    let counted = counted();
    let mut panel = Panel::new(&terms, &counted);

    for open in ["‹ Config ›", "‹ Usage ›", "‹ Status ›"] {
        let tabs = drawn(&mut panel, NARROWEST, 24)
            .get(2)
            .cloned()
            .unwrap_or_default();
        assert!(tabs.contains(open), "{open} is cut from {tabs:?}");
        key(&mut panel, Pressed::Tab);
    }
}

/// What the running session has for `id`, read back from where it lives,
/// where the running session reads it at all.
fn running(
    id: crucible_config::RowId,
    renderer: &Renderer<Recording>,
    terms: &Terms,
) -> Option<String> {
    use crucible_config::RowId;
    match id {
        RowId::Theme => theme::worn(terms).map(str::to_owned),
        RowId::SyntaxTheme => terms.reading.borrow().clone(),
        RowId::ScrollRail => Some(renderer.transcript_columns().to_string()),
        RowId::ScrollSpeed => Some(renderer.scroll_rows().to_string()),
        RowId::Glyphs => Some(format!("{:?}", terms.style().glyphs())),
        RowId::TranscriptColours => Some(format!("{:?}", terms.style().palette().design())),
        // The detail is how wide a call's arguments may run in a wide window.
        RowId::ToolDetail => Some(terms.style().args(1000).to_string()),
        RowId::Send => Some(format!("{:?}", terms.sending.get())),
        RowId::PinAfter => Some(terms.pinning.get().as_secs().to_string()),
        RowId::Images => Some(format!("{:?}", renderer.capability())),
        RowId::Math => Some(format!("{:?}", renderer.math_mode())),
        RowId::Diagrams => Some(format!("{:?}", renderer.diagrams_mode())),
        RowId::Colour
        | RowId::ScreenMode
        | RowId::Tone
        | RowId::Compaction
        | RowId::UpdateCheck
        | RowId::CacheMode
        | RowId::CacheIsolation
        | RowId::CacheRetention
        | RowId::CachePersistent => None,
    }
}

/// A value `line`'s row takes that is not the one it has.
fn other(line: &Line) -> String {
    match line.row.values() {
        Values::Flag => Some(
            if line.value == "true" {
                "false"
            } else {
                "true"
            }
            .to_owned(),
        ),
        Values::Choice(words) => words
            .iter()
            .copied()
            .find(|word| *word != line.value)
            .map(str::to_owned),
        Values::Whole { least, most } => Some(
            if line.value == least.to_string() {
                most
            } else {
                least
            }
            .to_string(),
        ),
        Values::Named => crucible_tui::syntax::every_theme()
            .into_iter()
            .find(|name| *name != line.value),
    }
    .unwrap_or_else(|| panic!("{} offers one value", line.row.label()))
}

#[test]
fn every_settings_row_that_applies_at_once_changes_the_running_value() {
    let sample = Sample::new("settings-live");
    // In Kitty, where a protocol named is drawn at once.
    let terms = Terms {
        style: std::cell::Cell::new(on_linux()),
        environment: launched(&[("KITTY_WINDOW_ID", "1")]),
        ..keeping(&sample)
    };
    let counted = counted();
    let mut renderer = Renderer::new(Recording::new(80, 24));
    // As the start leaves it, where no file says otherwise: the rail on and
    // the wheel at its usual speed.
    renderer.rails(true);
    let speed = crucible_config::row("env.CRUCIBLE_CODE_MOUSE_SCROLL_SPEED")
        .and_then(crucible_config::Row::usual)
        .and_then(|word| word.parse().ok())
        .expect("the speed has a default");
    renderer.rolls(speed);
    let mut panel = Panel::new(&terms, &counted);

    for at in 0..panel.lines.len() {
        let line = panel.lines.get(at).expect("a row is there");
        let (id, label) = (line.row.id(), line.row.label());
        let word = other(line);
        if takes(id, &word) != Takes::Now {
            continue;
        }
        let before = running(id, &renderer, &terms);
        panel.asked = Some((at, word.clone()));
        settle(&mut renderer, &terms, &mut panel);
        let after = running(id, &renderer, &terms);
        assert!(
            after.is_some(),
            "{label} is read again but nothing shows it"
        );
        assert_ne!(
            before, after,
            "{label} set to {word} left the running value"
        );
        assert!(
            panel.lines.get(at).is_some_and(|line| !line.later),
            "{label} says it waits for a start"
        );
    }
}

#[test]
fn the_settings_rows_that_apply_at_once_are_these() {
    let live: Vec<&str> = crucible_config::rows()
        .iter()
        // As a row first stands: pictures at `auto` wait for a start.
        .filter(|row| takes(row.id(), row.usual().unwrap_or_default()) == Takes::Now)
        .map(crucible_config::Row::label)
        .collect();
    assert_eq!(
        live,
        [
            "Theme",
            "Syntax theme",
            "Glyphs",
            "Transcript colours",
            "Tool detail",
            "Scroll rail",
            "Seconds before a call pins",
            "Mouse scroll speed",
            "Send with",
            "Math",
            "Diagrams"
        ]
    );
}

#[test]
fn a_settings_row_only_a_new_start_reads_says_so_before_it_is_changed() {
    let terms = plain();
    let counted = counted();
    let mut panel = Panel::new(&terms, &counted);
    let rows = drawn(&mut panel, 100, 40);
    let row = |label: &str| {
        rows.iter()
            .find(|row| row.contains(label))
            .cloned()
            .unwrap_or_else(|| panic!("no {label} row in {rows:#?}"))
    };

    for label in [
        "Colour",
        "Tone",
        "Compaction",
        "Prompt caching",
        "Cache isolation",
        "Cache retention",
        "Persistent cache",
        "Screen mode",
    ] {
        assert!(
            row(label).ends_with("· applies at next start"),
            "{label}: {rows:#?}"
        );
    }
    // Read again by the running session, or only when it is next used: bare.
    for label in [
        "Theme",
        "Glyphs",
        "Tool detail",
        "Scroll rail",
        "Send with",
        "Check for updates",
    ] {
        assert!(!row(label).contains("applies"), "{label}: {rows:#?}");
    }
}

#[test]
fn a_settings_change_the_user_file_cannot_take_is_still_in_force_and_says_so() {
    let sample = Sample::new("settings-unwritable");
    let terms = keeping(&sample);
    // Something that is not a file stands where the file goes, so no write
    // can land there whoever runs the test.
    std::fs::create_dir_all(sample.user_file()).expect("a directory in the file's place");
    let counted = counted();
    let mut renderer = Renderer::new(Recording::new(80, 24));
    renderer.rails(true);
    let before = renderer.transcript_columns();
    let mut panel = Panel::new(&terms, &counted);

    walk_to(&mut panel, "Scroll rail");
    assert_eq!(key(&mut panel, Pressed::Key(Key::Enter)), Moved::Took);
    let left = settle(&mut renderer, &terms, &mut panel);

    assert_eq!(left, None, "nothing is left in the transcript");
    assert_eq!(
        renderer.transcript_columns(),
        before + 1,
        "the rail is gone"
    );
    let note = panel.note.clone().unwrap_or_default();
    assert!(note.starts_with("! not written: "), "{note}");
    assert!(
        note.ends_with(" · in force for this session only"),
        "{note}"
    );
    let rows = drawn(&mut panel, 80, 40);
    assert!(
        rows.iter()
            .any(|row| row.contains("Scroll rail") && row.ends_with("off")),
        "{rows:#?}"
    );
}

#[test]
fn the_settings_status_tab_shows_a_session_by_the_first_eight_of_its_id() {
    let terms = plain();
    let id: crucible_types::SessionId = "0198f2a4-7c3e-7b21-9d4f-3a6c5e8b1f20"
        .parse()
        .expect("a session id");
    let counted = Counted {
        session: Some(id),
        ..counted()
    };
    let mut panel = Panel::new(&terms, &counted);
    key(&mut panel, Pressed::Tab);
    key(&mut panel, Pressed::Tab);

    let status = drawn(&mut panel, 40, 40);
    let session = status
        .iter()
        .find(|row| row.contains("Session"))
        .cloned()
        .unwrap_or_default();
    assert!(
        session.ends_with("Session              0198f2a4"),
        "{status:#?}"
    );
    assert!(
        !status.iter().any(|row| row.contains("7c3e")),
        "{status:#?}"
    );
}

#[test]
fn a_glyph_set_chosen_in_settings_is_the_one_the_next_answer_is_drawn_in() {
    let sample = Sample::new("settings-glyphs");
    let terms = keeping(&sample);
    let counted = counted();
    let mut renderer = Renderer::new(Recording::new(80, 24));
    // In colour, where the markdown reader puts its own bullet in place of
    // the model's dash rather than keeping the dash.
    renderer.wears(crucible_tui::Palette::resolve(
        true,
        crucible_tui::Theme::Dark,
        None,
        &|name| (name == "COLORTERM").then(|| "truecolor".to_owned()),
    ));
    let mut panel = Panel::new(&terms, &counted);
    let at = panel
        .lines
        .iter()
        .position(|line| line.row.id() == crucible_config::RowId::Glyphs)
        .expect("a Glyphs row");
    panel.asked = Some((at, "ascii".to_owned()));
    settle(&mut renderer, &terms, &mut panel);

    renderer.stream("- next\n").expect("streamed");
    renderer.settle().expect("settled");
    let said = renderer.terminal().picture().said();
    assert!(
        said.iter().any(|row| row == "- next"),
        "the answer is not in the set chosen: {said:#?}"
    );
    assert!(
        !said
            .iter()
            .any(|row| row.contains(Glyphs::Unicode.bullet())),
        "{said:#?}"
    );
}

#[test]
fn every_settings_view_follows_the_colour_rule() {
    /// What brings the panel to one of the views checked.
    type Opening = fn(&mut Panel);

    // The marked row is the one line allowed its caret and its value both in
    // the accent; every other row, on every tab, in a search and in an opened
    // choice, lands the eye on one thing at most.
    let terms = plain();
    let counted = counted();
    let views: [(&str, Opening); 5] = [
        ("config", |_| {}),
        ("usage", |panel| {
            key(panel, Pressed::Tab);
        }),
        ("status", |panel| {
            key(panel, Pressed::Cycle);
        }),
        ("search", |panel| {
            key(panel, Pressed::Key(Key::Char('/')));
            typed(panel, "the");
        }),
        ("choice", |panel| {
            walk_to(panel, "Theme");
            key(panel, Pressed::Key(Key::Enter));
        }),
    ];

    for (name, view) in views {
        for (columns, glyphs) in [(80, Glyphs::Unicode), (40, Glyphs::Ascii)] {
            let mut panel = Panel::new(&terms, &counted);
            view(&mut panel);
            let rows = panel.laid(columns, 40, glyphs).0;

            crate::cli::colour_rule::holds(
                &format!("settings {name} at {columns}"),
                &rows,
                crate::cli::colour_rule::marked,
            );
        }
    }
}

#[test]
fn usage_tab_asks_the_plan_when_turned_to_and_draws_its_answer() {
    let (mut conversation, asked) = asking_plan();
    let terms = plain();
    let counted = counted();
    let mut panel = Panel::new(&terms, &counted);

    // Nothing is asked while another tab is shown.
    assert_eq!(panel.watched(&terms, &mut conversation), Moved::Still);
    assert_eq!(asked.load(std::sync::atomic::Ordering::Relaxed), 0);

    panel.turn(Tab::Usage);
    assert_eq!(panel.watched(&terms, &mut conversation), Moved::Redraw);
    let drawn_now = drawn(&mut panel, 80, 40);
    assert!(
        drawn_now
            .iter()
            .any(|row| row.ends_with("asking anthropic…")),
        "{drawn_now:#?}"
    );

    // The answer comes off the drawing thread, and the next look draws it.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while !panel
        .out
        .as_ref()
        .is_some_and(crate::cli::client::Out::ended)
    {
        assert!(
            std::time::Instant::now() < deadline,
            "the plan never answered"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(panel.watched(&terms, &mut conversation), Moved::Redraw);
    let answered = drawn(&mut panel, 80, 40);
    assert!(
        answered.iter().any(|row| row == "  gpt-5.3-codex-spark"),
        "{answered:#?}"
    );
    assert!(
        !answered.iter().any(|row| row.contains("asking")),
        "{answered:#?}"
    );

    // Turned away and back within the minute, it is not asked again.
    panel.turn(Tab::Config);
    panel.watched(&terms, &mut conversation);
    panel.turn(Tab::Usage);
    panel.watched(&terms, &mut conversation);
    assert!(panel.out.is_none());
    assert_eq!(asked.load(std::sync::atomic::Ordering::Relaxed), 1);
}

#[test]
fn usage_tab_on_an_agents_route_heads_its_figures_as_the_agents_report() {
    let terms = plain();
    let mut counted = counted();
    counted.serving = Some("deepseek");
    counted.execution = api::Execution::Instance(api::Name::new("work").unwrap());
    let mut panel = Panel::new(&terms, &counted);
    panel.turn(Tab::Usage);

    let rows = drawn(&mut panel, 80, 40);
    for wanted in [
        "Usage · work",
        "Session · as work reported it",
        "  not reported by agents",
    ] {
        assert!(
            rows.iter().any(|row| row.contains(wanted)),
            "{wanted}: {rows:#?}"
        );
    }
    assert!(
        !rows
            .iter()
            .any(|row| row.contains("API time") || row.contains("Lines changed")),
        "{rows:#?}"
    );
}

#[test]
fn usage_tab_closed_with_the_question_out_answers_it_and_the_next_opening_asks_nothing() {
    let mut conversation = crate::cli::converse::tests::stalled_plan();
    let (client, journal) = crate::cli::client::Client::noting();
    let mut terms = plain();
    terms.client = client;
    let counted = counted();
    let mut panel = Panel::new(&terms, &counted);
    panel.turn(Tab::Usage);
    assert_eq!(panel.watched(&terms, &mut conversation), Moved::Redraw);
    assert!(panel.out.is_some(), "the plan was not asked");

    usage::closed(panel.out.take(), &terms, &mut conversation);

    // The request is answered, with what was known, as the panel closes.
    assert!(
        matches!(
            journal.noted().as_slice(),
            [crate::cli::client::tests::Noted::Answered {
                asked: api::Command::AskLimits,
                outcome: api::Outcome::Usage(_),
                ..
            }]
        ),
        "{:#?}",
        journal.noted()
    );
    // The question was out, so it counts toward the minute: the tab opened
    // again at once asks nothing.
    let mut again = Panel::new(&terms, &counted);
    again.turn(Tab::Usage);
    again.watched(&terms, &mut conversation);
    assert!(
        again.out.is_none(),
        "the plan was asked again within the minute"
    );
}

#[test]
fn in_native_mode_the_rows_only_a_screen_of_its_own_draws_are_off_and_locked() {
    let sample = Sample::new("settings-native");
    let terms = Terms {
        settings: sample.user(r#"{"output": {"screen": "native", "scrollRail": true}}"#),
        ..keeping(&sample)
    };
    let counted = counted();
    let before = std::fs::read_to_string(sample.user_file()).expect("the user file");
    let mut panel = Panel::new(&terms, &counted);

    let rows = drawn(&mut panel, 80, 40);
    let row = |label: &str| {
        rows.iter()
            .find(|row| row.contains(label))
            .cloned()
            .unwrap_or_else(|| panic!("no {label} row in {rows:#?}"))
    };
    assert!(
        row("Scroll rail").ends_with("off · fullscreen mode only"),
        "{rows:#?}"
    );
    assert!(
        row("Mouse scroll speed").ends_with("· fullscreen mode only"),
        "{rows:#?}"
    );
    assert!(
        row("Screen mode").ends_with("native · applies at next start"),
        "{rows:#?}"
    );

    for label in ["Scroll rail", "Mouse scroll speed"] {
        walk_to(&mut panel, label);
        assert_eq!(key(&mut panel, Pressed::Key(Key::Enter)), Moved::Redraw);
        assert_eq!(panel.asked_word(), None, "{label} asked for a change");
        let rows = drawn(&mut panel, 80, 40);
        assert_eq!(
            rows.last().map(String::as_str),
            Some("this setting applies only in fullscreen mode"),
            "{rows:#?}"
        );
    }
    walk_to(&mut panel, "Mouse scroll speed");
    assert_eq!(key(&mut panel, Pressed::Key(Key::Right)), Moved::Redraw);
    assert_eq!(panel.asked_word(), None);
    assert_eq!(
        std::fs::read_to_string(sample.user_file()).ok(),
        Some(before),
        "nothing was written"
    );
}

#[test]
fn in_fullscreen_mode_the_scroll_rail_row_is_neither_locked_nor_said_to_be_native() {
    let terms = plain();
    let counted = counted();
    let mut panel = Panel::new(&terms, &counted);

    let rows = drawn(&mut panel, 80, 40);
    assert!(
        rows.iter()
            .any(|row| row.contains("Scroll rail") && row.ends_with("on")),
        "{rows:#?}"
    );
    assert!(
        rows.iter().any(|row| row.contains("Screen mode")
            && row.ends_with("fullscreen · applies at next start")),
        "{rows:#?}"
    );
    assert!(
        !rows.iter().any(|row| row.contains("fullscreen mode only")),
        "{rows:#?}"
    );
}

#[test]
fn the_images_row_at_auto_says_it_applies_at_next_start() {
    let terms = plain();
    let counted = counted();
    let mut panel = Panel::new(&terms, &counted);

    let rows = drawn(&mut panel, 100, 40);
    assert!(
        row_of(&rows, "Images").ends_with("auto · applies at next start"),
        "{rows:#?}"
    );
}

#[test]
fn a_protocol_named_on_the_images_row_is_drawn_at_once_and_off_is_text_at_once() {
    let sample = Sample::new("settings-images-at-once");
    let terms = Terms {
        style: std::cell::Cell::new(on_linux()),
        environment: launched(&[("TERM", "xterm-kitty"), ("KITTY_WINDOW_ID", "1")]),
        ..keeping(&sample)
    };
    let counted = counted();
    let mut terminal = Recording::new(80, 24);
    let cell = crucible_tui::graphics::Cell {
        width: 9,
        height: 18,
    };
    terminal.measures(Some(cell));
    let mut renderer = Renderer::new(terminal);
    let mut panel = Panel::new(&terms, &counted);
    let at = images_at(&panel);

    panel.asked = Some((at, "kitty".to_owned()));
    let left = settle(&mut renderer, &terms, &mut panel);
    assert_eq!(
        renderer.capability(),
        crucible_tui::graphics::Capability::Graphics {
            protocol: crucible_tui::graphics::Protocol::Kitty,
            cell
        }
    );
    assert_eq!(left.as_deref(), Some("Images set to kitty"));
    let rows = drawn(&mut panel, 100, 40);
    assert!(row_of(&rows, "Images").ends_with("kitty"), "{rows:#?}");

    panel.asked = Some((at, "off".to_owned()));
    let left = settle(&mut renderer, &terms, &mut panel);
    assert_eq!(
        renderer.capability(),
        crucible_tui::graphics::Capability::Text
    );
    assert_eq!(left.as_deref(), Some("Images set to off"));
    let rows = drawn(&mut panel, 100, 40);
    assert!(row_of(&rows, "Images").ends_with("off"), "{rows:#?}");
}

#[test]
fn a_protocol_named_where_input_is_not_a_terminal_draws_text() {
    let sample = Sample::new("settings-images-no-input");
    // Started with its input redirected, where a start asks nothing.
    let terms = Terms {
        style: std::cell::Cell::new(on_linux().reading_from(false)),
        environment: launched(&[("TERM", "xterm-kitty"), ("KITTY_WINDOW_ID", "1")]),
        ..keeping(&sample)
    };
    let counted = counted();
    let mut terminal = Recording::new(80, 24);
    terminal.measures(Some(crucible_tui::graphics::Cell {
        width: 9,
        height: 18,
    }));
    let mut renderer = Renderer::new(terminal);
    let mut panel = Panel::new(&terms, &counted);
    let at = images_at(&panel);

    panel.asked = Some((at, "kitty".to_owned()));
    settle(&mut renderer, &terms, &mut panel);
    assert_eq!(
        renderer.capability(),
        crucible_tui::graphics::Capability::Text
    );
}

#[test]
fn an_images_auto_the_file_cannot_take_leaves_what_is_drawn() {
    let sample = Sample::new("settings-images-auto-unwritable");
    let terms = Terms {
        environment: launched(&[("TERM", "xterm-kitty"), ("KITTY_WINDOW_ID", "1")]),
        ..keeping(&sample)
    };
    // Something that is not a file stands where the file goes, so no write
    // can land there whoever runs the test.
    std::fs::create_dir_all(sample.user_file()).expect("a directory in the file's place");
    let counted = counted();
    let mut renderer = Renderer::new(Recording::new(80, 24));
    // As a start leaves it where Kitty answered its question.
    let drawn_with = crucible_tui::graphics::Capability::Graphics {
        protocol: crucible_tui::graphics::Protocol::Kitty,
        cell: crucible_tui::graphics::Cell {
            width: 9,
            height: 18,
        },
    };
    renderer.images(drawn_with);
    let mut panel = Panel::new(&terms, &counted);
    let at = images_at(&panel);

    panel.asked = Some((at, "auto".to_owned()));
    settle(&mut renderer, &terms, &mut panel);
    assert_eq!(renderer.capability(), drawn_with);
    let note = panel.note.clone().unwrap_or_default();
    assert!(note.starts_with("! not written: "), "{note}");
    assert!(!note.contains("in force"), "{note}");
}

#[test]
fn a_protocol_only_fullscreen_draws_says_it_is_not_available_in_native_mode() {
    let sample = Sample::new("settings-images-native");
    // WezTerm, drawn on directly: iTerm2's pictures drew right on a screen of
    // crucible's own and lost their top after a resize in the terminal's.
    let terms = Terms {
        style: std::cell::Cell::new(on_linux()),
        settings: sample.user(r#"{"output": {"screen": "native", "images": "iterm2"}}"#),
        environment: launched(&[("TERM", "xterm-256color"), ("TERM_PROGRAM", "WezTerm")]),
        ..keeping(&sample)
    };
    let counted = counted();
    let mut panel = Panel::new(&terms, &counted);

    let rows = drawn(&mut panel, 100, 40);
    assert!(
        row_of(&rows, "Images").ends_with("iterm2 · not available in native mode"),
        "{rows:#?}"
    );
}

#[test]
fn a_protocol_only_native_draws_says_it_is_not_available_in_fullscreen_mode() {
    let sample = Sample::new("settings-images-fullscreen");
    // Kitty behind tmux that passes sequences through, which drew right only
    // in the terminal's own buffer.
    let terms = Terms {
        style: std::cell::Cell::new(on_linux().passing(crucible_tui::graphics::Passthrough::On)),
        settings: sample.user(r#"{"output": {"screen": "fullscreen", "images": "kitty"}}"#),
        environment: launched(&[
            ("TERM", "tmux-256color"),
            ("TMUX", "/tmp/tmux-1000/default,1234,0"),
            ("KITTY_WINDOW_ID", "1"),
        ]),
        ..keeping(&sample)
    };
    let counted = counted();
    let mut panel = Panel::new(&terms, &counted);

    let rows = drawn(&mut panel, 100, 40);
    assert!(
        row_of(&rows, "Images").ends_with("kitty · not available in fullscreen mode"),
        "{rows:#?}"
    );
}

#[test]
fn a_protocol_neither_mode_draws_says_it_is_not_available() {
    let sample = Sample::new("settings-images-nowhere");
    // Windows draws text this release, in either mode, whatever the terminal.
    let terms = Terms {
        style: std::cell::Cell::new(
            Style::plain().running_on(crucible_tui::graphics::Platform::Windows),
        ),
        settings: sample.user(r#"{"output": {"images": "kitty"}}"#),
        environment: launched(&[("TERM", "xterm-kitty"), ("KITTY_WINDOW_ID", "1")]),
        ..keeping(&sample)
    };
    let counted = counted();
    let mut panel = Panel::new(&terms, &counted);

    let rows = drawn(&mut panel, 100, 40);
    let row = row_of(&rows, "Images");
    assert!(row.ends_with("kitty · not available"), "{rows:#?}");
    assert!(!row.contains(" mode"), "{rows:#?}");
}

#[test]
fn a_math_drawing_chosen_in_settings_lays_math_already_drawn_out_again_at_once() {
    let sample = Sample::new("settings-math-at-once");
    let terms = keeping(&sample);
    let counted = counted();
    let mut renderer = Renderer::new(Recording::new(80, 24));
    // In colour, where the markdown reader reads what the model wrote rather
    // than leaving every marker where it is.
    renderer.wears(crucible_tui::Palette::resolve(
        true,
        crucible_tui::Theme::Dark,
        None,
        &|name| (name == "COLORTERM").then(|| "truecolor".to_owned()),
    ));
    renderer.drawers(crate::cli::draw::drawers());
    renderer
        .stream("So $\\alpha$ here.\n\n$$\\beta^2$$\n")
        .expect("streamed");
    renderer.settle().expect("settled");
    let said = |renderer: &Renderer<Recording>| renderer.terminal().picture().said();
    let shows = |renderer: &Renderer<Recording>, wanted: &str| {
        said(renderer).iter().any(|row| row.contains(wanted))
    };
    assert!(shows(&renderer, "So α here."), "{:#?}", said(&renderer));
    assert!(shows(&renderer, "β²"), "{:#?}", said(&renderer));
    let mut panel = Panel::new(&terms, &counted);
    let at = math_at(&panel);

    panel.asked = Some((at, "written".to_owned()));
    let left = settle(&mut renderer, &terms, &mut panel);
    assert_eq!(left.as_deref(), Some("Math set to written"));
    renderer.settle().expect("settled");
    assert!(shows(&renderer, "$$\\beta^2$$"), "{:#?}", said(&renderer));
    // A span already said keeps what it was drawn as; the next is written.
    renderer.stream("\nThen $\\gamma$.\n").expect("streamed");
    renderer.settle().expect("settled");
    assert!(
        shows(&renderer, "Then $\\gamma$."),
        "{:#?}",
        said(&renderer)
    );

    // An image cannot be shown in a line of text, so `image` is text, as
    // `text` is.
    for word in ["text", "image"] {
        panel.asked = Some((at, word.to_owned()));
        let left = settle(&mut renderer, &terms, &mut panel);
        assert_eq!(left, Some(format!("Math set to {word}")));
        renderer.settle().expect("settled");
        assert!(shows(&renderer, "β²"), "{word}: {:#?}", said(&renderer));
        assert!(
            !shows(&renderer, "$$\\beta^2$$"),
            "{word}: {:#?}",
            said(&renderer)
        );
    }
}

#[test]
fn the_math_row_shows_each_answer_bare_since_each_is_drawn_at_once() {
    let sample = Sample::new("settings-math-bare");
    let terms = keeping(&sample);
    let counted = counted();
    let mut renderer = Renderer::new(Recording::new(80, 24));
    let mut panel = Panel::new(&terms, &counted);
    // An image falls back to text where none can be shown, which is no
    // refusal: the row says nothing after it but what the check has said of
    // math pictures.
    let bare = |word: &str| {
        format!(
            "{word} {} math pictures not checked yet",
            Glyphs::Unicode.dot()
        )
    };
    let rows = drawn(&mut panel, 100, 40);
    assert!(row_of(&rows, "Math").ends_with(&bare("image")), "{rows:#?}");
    let at = math_at(&panel);
    for word in ["written", "text", "image"] {
        panel.asked = Some((at, word.to_owned()));
        settle(&mut renderer, &terms, &mut panel);
        let rows = drawn(&mut panel, 100, 40);
        let row = row_of(&rows, "Math");
        assert!(row.ends_with(&bare(word)), "{word}: {rows:#?}");
        assert_eq!(
            row.matches(Glyphs::Unicode.dot()).count(),
            1,
            "{word}: {rows:#?}"
        );
        // A preview draws on a renderer of its own, from the style: the two
        // say the same.
        assert_eq!(terms.style().math(), renderer.math_mode(), "{word}");
    }
}

#[test]
fn a_diagram_drawing_chosen_in_settings_lays_diagrams_already_drawn_out_again_at_once() {
    let sample = Sample::new("settings-diagrams-at-once");
    let terms = keeping(&sample);
    let counted = counted();
    let mut renderer = Renderer::new(Recording::new(80, 24));
    // In colour, where the markdown reader reads what the model wrote rather
    // than leaving every marker where it is.
    renderer.wears(crucible_tui::Palette::resolve(
        true,
        crucible_tui::Theme::Dark,
        None,
        &|name| (name == "COLORTERM").then(|| "truecolor".to_owned()),
    ));
    renderer.drawers(crate::cli::draw::drawers());
    renderer
        .stream("A graph:\n\n```mermaid\ngraph TD\nA --> B\n```\n")
        .expect("streamed");
    renderer.settle().expect("settled");
    let said = |renderer: &Renderer<Recording>| renderer.terminal().picture().said();
    let shows = |renderer: &Renderer<Recording>, wanted: &str| {
        said(renderer).iter().any(|row| row.contains(wanted))
    };
    // Drawn, the frame names the kind and the line is no longer written.
    assert!(
        shows(&renderer, "mermaid · flowchart"),
        "{:#?}",
        said(&renderer)
    );
    assert!(!shows(&renderer, "A --> B"), "{:#?}", said(&renderer));
    let mut panel = Panel::new(&terms, &counted);
    let at = diagrams_at(&panel);

    panel.asked = Some((at, "written".to_owned()));
    let left = settle(&mut renderer, &terms, &mut panel);
    assert_eq!(left.as_deref(), Some("Diagrams set to written"));
    renderer.settle().expect("settled");
    assert!(shows(&renderer, "A --> B"), "{:#?}", said(&renderer));
    assert!(
        !shows(&renderer, "mermaid · flowchart"),
        "{:#?}",
        said(&renderer)
    );

    // An image cannot be shown yet, so `image` is text, as `text` is.
    for word in ["text", "image"] {
        panel.asked = Some((at, word.to_owned()));
        let left = settle(&mut renderer, &terms, &mut panel);
        assert_eq!(left, Some(format!("Diagrams set to {word}")));
        renderer.settle().expect("settled");
        assert!(
            shows(&renderer, "mermaid · flowchart"),
            "{word}: {:#?}",
            said(&renderer)
        );
        assert!(
            !shows(&renderer, "A --> B"),
            "{word}: {:#?}",
            said(&renderer)
        );
    }
}

#[test]
fn the_diagrams_row_shows_each_answer_bare_since_each_is_drawn_at_once() {
    let sample = Sample::new("settings-diagrams-bare");
    let terms = keeping(&sample);
    let counted = counted();
    let mut renderer = Renderer::new(Recording::new(80, 24));
    let mut panel = Panel::new(&terms, &counted);
    // An image falls back to text where none can be shown, which is no
    // refusal: the row says nothing after it.
    let rows = drawn(&mut panel, 100, 40);
    assert!(row_of(&rows, "Diagrams").ends_with("image"), "{rows:#?}");
    let at = diagrams_at(&panel);
    for word in ["written", "text", "image"] {
        panel.asked = Some((at, word.to_owned()));
        settle(&mut renderer, &terms, &mut panel);
        let rows = drawn(&mut panel, 100, 40);
        let row = row_of(&rows, "Diagrams");
        assert!(row.ends_with(word), "{word}: {rows:#?}");
        assert!(!row.contains(Glyphs::Unicode.dot()), "{word}: {rows:#?}");
        // A preview draws on a renderer of its own, from the style: the two
        // say the same.
        assert_eq!(terms.style().diagrams(), renderer.diagrams_mode(), "{word}");
    }
}

#[test]
fn the_math_row_says_what_the_check_found_of_math_pictures_each_time_it_is_drawn() {
    use crate::cli::math_engine::Said;
    use crucible_app::math::Unavailable;
    let sample = Sample::new("settings-math-pictures");
    let terms = keeping(&sample);
    let counted = counted();
    // Opened once, and drawn again as the check moves on.
    let mut panel = Panel::new(&terms, &counted);
    let found = "pdfTeX 3.141592653-2.6-1.40.27 (TeX Live 2025/Debian); dvisvgm 3.6";
    let mut told = vec![
        (Said::NotAsked, "math pictures not checked yet".to_owned()),
        (Said::Asking, "checking for math pictures".to_owned()),
        (
            Said::Available(found.into()),
            format!("math pictures by {found}"),
        ),
    ];
    for reason in [
        Unavailable::NoBackend,
        Unavailable::Refused(crucible_storage::sandbox::SandboxFeature::Filesystem),
        Unavailable::SandboxRefused,
        Unavailable::Unconfined,
        Unavailable::ProgramMissing,
        Unavailable::TimedOut,
        Unavailable::NotReached,
    ] {
        told.push((
            Said::Unavailable(reason),
            format!("no math pictures: {reason}"),
        ));
    }
    for (said, words) in told {
        terms.math.now_says(said.clone());
        // Wide enough that nothing is cut.
        let rows = drawn(&mut panel, 200, 40);
        let row = row_of(&rows, "Math");
        assert!(
            row.ends_with(&format!("image {} {words}", Glyphs::Unicode.dot())),
            "{said:?}: {row:?}"
        );
        // No other row says it.
        assert_eq!(
            rows.iter().filter(|row| row.contains(&words)).count(),
            1,
            "{said:?}: {rows:#?}"
        );
    }
}

#[test]
fn the_syntax_theme_row_says_which_one_the_table_in_force_draws_code_in() {
    // Nothing named one, so the files state no default: the row shows the one
    // in force, and that follows the ground the table is drawn for.
    for theme in [crucible_tui::Theme::Dark, crucible_tui::Theme::Light] {
        let terms = Terms {
            style: std::cell::Cell::new(Style::plain().wearing(theme)),
            ..plain()
        };
        let counted = counted();
        let panel = Panel::new(&terms, &counted);
        let line = panel
            .lines
            .iter()
            .find(|line| line.row.id() == RowId::SyntaxTheme)
            .expect("a syntax theme row");

        assert_eq!(
            line.value,
            crucible_tui::syntax::theme_unless_said(theme, None),
            "{theme:?}"
        );
    }
}

#[test]
fn a_new_theme_moves_the_syntax_theme_row_with_it_and_its_old_default_can_be_taken() {
    // Nothing named a syntax theme, so the row shows the one the table draws
    // code in: changing the table changes it, and the one it showed before is
    // then a change like any other.
    let sample = Sample::new("settings-code-follows");
    let terms = keeping(&sample);
    terms.style.set(Style::resolve(
        crate::cli::style::Output::default(),
        true,
        None,
        None,
        &|name| (name == "COLORTERM").then(|| "truecolor".to_owned()),
    ));
    let dark = crucible_tui::syntax::theme_unless_said(crucible_tui::Theme::Dark, None);
    let light = crucible_tui::syntax::theme_unless_said(crucible_tui::Theme::Light, None);
    let string = |style: Style| {
        style
            .palette()
            .open(crucible_tui::Slot::Str)
            .as_str()
            .to_owned()
    };
    let dark_string = string(terms.style());
    let counted = counted();
    let mut renderer = Renderer::new(Recording::new(80, 24));
    let mut panel = Panel::new(&terms, &counted);
    let at = |panel: &Panel, id: RowId| {
        panel
            .lines
            .iter()
            .position(|line| line.row.id() == id)
            .expect("the row is offered")
    };
    let code = at(&panel, RowId::SyntaxTheme);
    assert_eq!(
        panel.lines.get(code).map(|line| line.value.as_str()),
        Some(dark)
    );

    panel.asked = Some((at(&panel, RowId::Theme), "light".to_owned()));
    settle(&mut renderer, &terms, &mut panel);
    assert_eq!(
        panel.lines.get(code).map(|line| line.value.as_str()),
        Some(light)
    );
    assert_ne!(string(terms.style()), dark_string);

    // Picked from the row's own list, as a reader would.
    panel.marked = panel
        .shown()
        .iter()
        .position(|shown| *shown == code)
        .expect("the row is shown");
    key(&mut panel, Pressed::Key(Key::Enter));
    let opened = panel.opened.as_mut().expect("the list opened");
    opened.at = opened
        .options
        .iter()
        .position(|named| named == dark)
        .expect("the dark default is offered");
    assert_eq!(key(&mut panel, Pressed::Key(Key::Enter)), Moved::Took);
    settle(&mut renderer, &terms, &mut panel);

    assert_eq!(terms.reading.borrow().as_deref(), Some(dark));
    assert_eq!(string(terms.style()), dark_string);
}
