//! `MiniMax`'s dialect, held to the example its API reference prints.

use crucible_models::{Delta, ProviderError};
use crucible_types::StopReason;
use serde_json::{Value, json};

use crate::completions::testing::{asking, at, field, framed, question, read, sent};

use super::{MiniMax, MiniMaxChat};

/// The streamed example of the Chat Completions reference, named "Stream",
/// read 2026-10-01: the chunks it prints, in order, as JSON. The page prints
/// no framing, so the test frames them as this wire does.
const CHUNKS: &str = include_str!("fixtures/stream-chunks.json");

fn stream() -> String {
    let chunks: Vec<Value> = serde_json::from_str(CHUNKS).expect("the example is JSON");
    framed(&chunks)
}

#[test]
fn a_request_goes_to_the_site_of_the_key_and_asks_for_reasoning_apart() {
    for (site, address) in [
        (MiniMax::IO, "https://api.minimax.io/v1/chat/completions"),
        (MiniMax::CN, "https://api.minimax.cn/v1/chat/completions"),
    ] {
        let (provider, replay) = at::<MiniMaxChat>(site, 200, &stream());

        read(&provider, asking("MiniMax-M3", question(), true, None)).expect("the answer reads");

        assert_eq!(replay.sent().url, address);
        let body = sent(&replay);
        assert_eq!(field(&body, "/max_completion_tokens"), json!(512));
        assert_eq!(body.get("max_tokens"), None);
        assert_eq!(
            field(&body, "/stream_options"),
            json!({"include_usage": true})
        );
        assert_eq!(field(&body, "/reasoning_split"), json!(true));
        assert_eq!(body.get("tool_choice"), None);
    }
}

#[test]
fn the_documented_stream_reads_its_answer_and_keeps_its_reasoning_out_of_it() {
    let (provider, _) = at::<MiniMaxChat>(MiniMax::IO, 200, &stream());

    let deltas =
        read(&provider, asking("MiniMax-M3", question(), false, None)).expect("the answer reads");

    let said: String = deltas
        .iter()
        .filter_map(|delta| match delta {
            Delta::Text(text) => Some(&**text),
            _ => None,
        })
        .collect();
    assert!(
        said.starts_with("This image is a close-up portrait"),
        "{said}"
    );
    assert!(!said.contains("The user"), "{said}");
    let at = deltas
        .iter()
        .position(|delta| matches!(delta, Delta::Continuation(_)))
        .expect("the reasoning is kept");
    assert_eq!(
        deltas.get(at + 1),
        Some(&Delta::Stopped(StopReason::Yielded))
    );
}

#[test]
fn a_failure_minimax_reports_in_its_own_status_ends_the_turn_in_its_words() {
    let body = framed(&[json!({
        "choices": [],
        "base_resp": {"status_code": 1008, "status_msg": "insufficient balance"}
    })]);
    let (provider, _) = at::<MiniMaxChat>(MiniMax::IO, 200, &body);

    let failed = read(&provider, asking("MiniMax-M3", question(), false, None));

    assert!(
        matches!(
            &failed,
            Err(ProviderError::Upstream { provider: "minimax", kind, message })
                if &**kind == "1008" && &**message == "insufficient balance"
        ),
        "{failed:?}"
    );
}

#[test]
fn a_status_of_success_is_no_failure() {
    let body = framed(&[json!({
        "choices": [{"index": 0, "delta": {"content": "Hi."}, "finish_reason": "stop"}],
        "base_resp": {"status_code": 0, "status_msg": ""}
    })]);
    let (provider, _) = at::<MiniMaxChat>(MiniMax::IO, 200, &body);

    let deltas = read(
        &provider,
        asking("MiniMax-M3.1-Flash", question(), false, None),
    )
    .expect("the answer reads");

    assert_eq!(deltas.first(), Some(&Delta::Text("Hi.".into())));
}

/// A status as `MiniMax` reports one, under `base_resp`.
fn status(code: i64, said: &str) -> Value {
    json!({"base_resp": {"status_code": code, "status_msg": said}})
}

/// The refusal of a request too large for the model, as constructed here. No
/// page of the vendor's prints it: the code is the table's `2013`, "invalid
/// params", the words are the ones another client matches for this refusal,
/// unconfirmed, and the closing code in brackets follows the documented
/// thinking refusal.
const OVERLONG: &str = "invalid params, context window exceeds limit (2013)";

/// What `MiniMax-M3` answered with `code` and `body` fails with.
fn failed(code: u16, body: &str) -> ProviderError {
    let (provider, _) = at::<MiniMaxChat>(MiniMax::IO, code, body);
    match read(&provider, asking("MiniMax-M3", question(), false, None)) {
        Err(problem) => problem,
        Ok(deltas) => panic!("{deltas:?}"),
    }
}

#[test]
fn a_request_too_large_for_the_model_is_compacted_for_and_never_sent_again() {
    // Refused outright, and inside an answer that otherwise succeeded: the
    // vendor uses both.
    for (code, body) in [
        (400, status(2013, OVERLONG).to_string()),
        (200, framed(&[status(2013, OVERLONG)])),
    ] {
        let problem = failed(code, &body);

        assert!(
            matches!(
                problem,
                ProviderError::WindowExceeded {
                    provider: "minimax"
                }
            ),
            "{code}: {problem:?}"
        );
        assert!(
            !problem.transient(),
            "{code}: the same request will not fit again"
        );
    }
}

#[test]
fn every_other_status_stays_the_failure_it_was() {
    // The documented refusal of thinking switched off, which is a `2013` too,
    // and the limit on tokens over time, which says to try again later.
    let thinking = include_str!("fixtures/error-thinking-disabled-2013.txt").trim_end();
    for (code, said) in [
        (2013, thinking),
        (1039, "token limit"),
        // The words with a status that is not about the request's parameters.
        (1002, OVERLONG),
        // The code with the words in another case.
        (2013, "invalid params, Context window exceeds limit (2013)"),
    ] {
        let inside = failed(200, &framed(&[status(code, said)]));
        assert!(
            matches!(
                &inside,
                ProviderError::Upstream { kind, message, .. }
                    if **kind == *code.to_string() && &**message == said
            ),
            "{code} {said}: {inside:?}"
        );

        let refused = failed(400, &status(code, said).to_string());
        assert!(
            matches!(refused, ProviderError::Refused { status: 400, .. }),
            "{code} {said}: {refused:?}"
        );
    }
}

#[test]
fn the_words_echoed_inside_another_refusal_are_not_a_request_too_large() {
    // A `2013` that quotes the words back from what was sent, rather than
    // saying them as its own sentence.
    let said =
        "invalid params, messages[0].name: 'context window exceeds limit' is not allowed (2013)";

    let inside = failed(200, &framed(&[status(2013, said)]));
    assert!(
        matches!(&inside, ProviderError::Upstream { message, .. } if &**message == said),
        "{inside:?}"
    );

    let refused = failed(400, &status(2013, said).to_string());
    assert!(
        matches!(refused, ProviderError::Refused { status: 400, .. }),
        "{refused:?}"
    );
}

/// Both models the registry offers have a reviewed cache record; a name it
/// does not offer has none.
#[test]
fn each_model_offered_has_a_reviewed_prompt_cache_record() {
    use crate::completions::Dialect;
    use crucible_models::PromptCacheCapabilities;

    let unreviewed = PromptCacheCapabilities::unknown("unreviewed model");
    for model in ["MiniMax-M4", "MiniMax-M3.1-Flash", "MiniMax-M3"] {
        assert_ne!(MiniMaxChat::prompt_cache(model), unreviewed, "{model}");
    }
    assert_eq!(MiniMaxChat::prompt_cache("MiniMax-M2.7"), unreviewed);
}
