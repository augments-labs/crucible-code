//! Claude Fable 5.2, Claude Opus 5.5, Claude Sonnet 5.5 and Claude Haiku 5.5:
//! asked the way Fable 5.1 is, since their thinking is bound to the conversation as its is,
//! and cached and priced at their own reviewed figures, Haiku 5.5's at two,
//! split by the length of the prompt.

use super::*;
use crate::transport::Replay;
use crucible_credentials::{ApiKey, Header, HeaderKey};
use crucible_models::{Delta, FastForm, RequestPurpose};
use crucible_types::{Message, PricingDate, StopReason, Transcript};
use serde_json::{Value, json};
use std::fmt::Write as _;
use std::sync::Arc;

const NEWER: [&str; 4] = [
    "claude-fable-5-2",
    "claude-opus-5-5",
    "claude-sonnet-5-5",
    "claude-haiku-5-5",
];

/// A signed answer with a call in it, as the stream sends one.
fn answering() -> String {
    let blocks = [
        json!({"type":"thinking","thinking":"","signature":"first-private-signature"}),
        json!({"type":"text","text":"before"}),
        json!({"type":"tool_use","id":"call-1","name":"read","input":{"path":"a"}}),
    ];
    let mut events = vec![json!({"type":"message_start","message":{"id":"msg-fixture"}})];
    for (index, block) in blocks.iter().enumerate() {
        events.push(json!({"type":"content_block_start","index":index,"content_block":block}));
        events.push(json!({"type":"content_block_stop","index":index}));
    }
    events.push(json!({"type":"message_delta","delta":{"stop_reason":"tool_use"}}));
    events.push(json!({"type":"message_stop"}));
    let mut payload = String::new();
    for event in &events {
        let _ = write!(
            payload,
            "event: {}\ndata: {event}\n\n",
            event
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or_default()
        );
    }
    payload
}

fn provider(body: &str) -> (Anthropic, Arc<Replay>) {
    let replay = Arc::new(Replay::new(200, body));
    let credential = HeaderKey::new(
        ApiKey::new("synthetic-newer-key"),
        Header::bare("x-api-key"),
    );
    (
        Anthropic::at(VENDOR, Box::new(credential), Box::new(Arc::clone(&replay))),
        replay,
    )
}

fn request<'a>(model: &'a str, transcript: &'a Transcript) -> Request<'a> {
    Request {
        model,
        purpose: RequestPurpose::Turn,
        transcript,
        tools: &[],
        system: None,
        max_tokens: 8192,
        effort: None,
        attached: &[],
        prompt_cache: None,
    }
}

#[test]
fn the_5_5_models_are_asked_with_the_binding_fable_5_1_is_asked_with() {
    for model in NEWER {
        let (provider, replay) = provider(&answering());
        let mut history = Transcript::new();
        history.push(Message::said("read a")).unwrap();

        crucible_runtime::answered!(provider.stream(request(model, &history), &Cancel::new()))
            .unwrap();

        let sent = replay.sent();
        let beta = sent
            .headers
            .iter()
            .find(|(name, _)| name == "anthropic-beta")
            .map(|(_, value)| value.clone())
            .unwrap_or_default();
        assert!(
            beta.contains("thinking-binding-controls-2026-08-01"),
            "{model}: {beta}"
        );
        let body: Value = serde_json::from_str(&sent.body).unwrap();
        assert_eq!(
            body.pointer("/thinking/block_binding/prefix_mismatch_behavior"),
            Some(&json!("drop_block")),
            "{model}"
        );
    }
}

#[test]
fn a_signed_answer_goes_back_to_the_model_that_signed_it_and_to_no_other() {
    for signer in NEWER {
        let (provider, replay) = provider(&answering());
        let mut history = Transcript::new();
        history.push(Message::said("read a")).unwrap();
        let cancel = Cancel::new();
        let mut stream =
            crucible_runtime::answered!(provider.stream(request(signer, &history), &cancel))
                .unwrap();
        let mut kept = None;
        while let Some(delta) = crucible_runtime::answered!(stream.next()) {
            if let Delta::Continuation(state) = delta.unwrap() {
                kept = Some(state);
            }
        }
        let state = kept
            .unwrap_or_else(|| panic!("{signer}: a signed answer is kept"))
            .finish("before", 1, Some(StopReason::WantsTools))
            .unwrap();
        history
            .push(Message::Agent {
                text: "before".into(),
                calls: vec![crucible_types::ToolCall {
                    id: crucible_types::ToolId::new("call-1"),
                    name: "read".into(),
                    args: crucible_types::ToolArgs::new(r#"{"path":"a"}"#),
                }],
                stop: Some(StopReason::WantsTools),
                continuation: Some(state),
            })
            .unwrap();
        history
            .push(Message::ToolResults(vec![crucible_types::ToolResult {
                id: crucible_types::ToolId::new("call-1"),
                output: crucible_types::RecordedToolOutput::ok("contents"),
            }]))
            .unwrap();

        crucible_runtime::answered!(provider.stream(request(signer, &history), &cancel)).unwrap();
        assert!(
            replay.sent().body.contains("first-private-signature"),
            "{signer}"
        );

        for other in NEWER.into_iter().filter(|other| *other != signer) {
            crucible_runtime::answered!(provider.stream(request(other, &history), &cancel))
                .unwrap();
            assert!(
                !replay.sent().body.contains("private"),
                "{signer} to {other}"
            );
        }
    }
}

#[test]
fn the_5_5_models_cache_from_512_tokens_at_their_own_prices() {
    let (provider, _) = provider("");
    for model in NEWER {
        let record = provider.prompt_cache_capabilities(model);
        assert_eq!(record.model_revision(), Some(model));
        assert!(
            record
                .mechanisms()
                .iter()
                .all(|one| one.minimum_prefix_tokens() == 512),
            "{model}"
        );
    }
    let priced = |model, at| {
        provider
            .prompt_cache_pricing(
                model,
                Some(model),
                Some(64_000),
                crucible_models::PromptCachePricedRetention::NotSelected(
                    PromptCacheRetentionClass::Ephemeral,
                ),
                at,
            )
            .unwrap()
            .map(PromptCachePricing::rates)
    };
    assert_eq!(
        priced("claude-opus-5-5", PricingDate::new(2026, 10, 1)),
        Some(anthropic_rates(
            4_000_000_000,
            200_000_000,
            5_000_000_000,
            20_000_000_000
        ))
    );
    // A cache hit on either is 0.05x its input price, which for Sonnet 5.5
    // was first read right on 2026-10-17.
    assert_eq!(
        priced("claude-sonnet-5-5", PricingDate::new(2026, 10, 17)),
        Some(anthropic_rates(
            2_000_000_000,
            100_000_000,
            2_500_000_000,
            10_000_000_000
        ))
    );
    assert_eq!(
        priced("claude-sonnet-5-5", PricingDate::new(2026, 10, 16)),
        None
    );
}

#[test]
fn haiku_5_5_pays_its_long_prices_once_its_prompt_is_over_100_000_tokens() {
    // The vendor counts cache reads and writes into a prompt's length, which is
    // the input total a usage report is priced with.
    use PromptCacheRetentionClass::{Ephemeral, Extended};
    let (provider, _) = provider("");
    let haiku = "claude-haiku-5-5";
    let priced = |tokens, retention, at| {
        provider
            .prompt_cache_pricing(
                haiku,
                Some(haiku),
                Some(tokens),
                crucible_models::PromptCachePricedRetention::NotSelected(retention),
                at,
            )
            .unwrap()
            .map(|price| {
                (
                    price.minimum_input_tokens(),
                    price.maximum_input_tokens(),
                    price.rates(),
                )
            })
    };
    let reviewed = PricingDate::new(2026, 10, 16);

    assert_eq!(
        priced(100_000, Ephemeral, reviewed),
        Some((
            0,
            Some(100_000),
            anthropic_rates(100_000_000, 10_000_000, 125_000_000, 500_000_000)
        ))
    );
    assert_eq!(
        priced(100_000, Extended, reviewed),
        Some((
            0,
            Some(100_000),
            anthropic_rates(100_000_000, 10_000_000, 200_000_000, 500_000_000)
        ))
    );
    assert_eq!(
        priced(100_001, Ephemeral, reviewed),
        Some((
            100_001,
            None,
            anthropic_rates(500_000_000, 50_000_000, 625_000_000, 2_500_000_000)
        ))
    );
    assert_eq!(
        priced(100_001, Extended, reviewed),
        Some((
            100_001,
            None,
            anthropic_rates(500_000_000, 50_000_000, 1_000_000_000, 2_500_000_000)
        ))
    );
    assert_eq!(
        priced(64_000, Ephemeral, PricingDate::new(2026, 10, 15)),
        None
    );
}

#[test]
fn fable_5_2_is_priced_and_fast_at_its_own_rates_from_the_day_its_pages_were_read() {
    use PromptCacheRetentionClass::{Ephemeral, Extended};
    let (provider, _) = provider("");
    let fable = "claude-fable-5-2";
    let priced = |retention, at| {
        provider
            .prompt_cache_pricing(
                fable,
                Some(fable),
                Some(400_000),
                crucible_models::PromptCachePricedRetention::NotSelected(retention),
                at,
            )
            .unwrap()
            .map(|price| (price.version().to_owned(), price.rates()))
    };
    let reviewed = PricingDate::new(2026, 12, 7);

    assert_eq!(
        priced(Ephemeral, reviewed),
        Some((
            "anthropic-direct-5m-2026-12-07".to_owned(),
            anthropic_rates(8_000_000_000, 200_000_000, 10_000_000_000, 40_000_000_000)
        ))
    );
    assert_eq!(
        priced(Extended, reviewed),
        Some((
            "anthropic-direct-1h-2026-12-07".to_owned(),
            anthropic_rates(8_000_000_000, 200_000_000, 16_000_000_000, 40_000_000_000)
        ))
    );
    assert_eq!(priced(Ephemeral, PricingDate::new(2026, 12, 6)), None);
    assert_eq!(
        provider.prompt_cache_capabilities(fable).support(),
        crucible_types::PromptCacheSupport::Supported
    );
    let FastForm::Field(cost) = Anthropic::fast_at_vendor(fable) else {
        panic!("Fable 5.2 has a fast form")
    };
    assert_eq!(cost.price, "$16 / $80 per million input / output tokens");
}

#[test]
fn opus_5_5_is_fast_at_its_own_price() {
    let FastForm::Field(cost) = Anthropic::fast_at_vendor("claude-opus-5-5") else {
        panic!("Opus 5.5 has a fast form")
    };
    assert_eq!(cost.price, "$8 / $40 per million input / output tokens");
    assert_eq!(
        Anthropic::fast_at_vendor("claude-sonnet-5-5"),
        FastForm::None
    );
}
