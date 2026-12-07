//! Google Interactions requests, serialized into their one final allocation.
//!
//! History is local: no previous-interaction handle and no server-side storage.
//! This module alone translates compatible continuation into native input steps.

mod input;
mod results;

#[cfg(test)]
mod media_tests;
#[cfg(test)]
mod result_tests;

use crate::json::{Json, described};
use crucible_models::{ProviderError, Request};
use crucible_types::ContinuationScope;

#[cfg(test)]
pub(super) fn serialize(
    request: &Request<'_>,
    scope: ContinuationScope,
) -> Result<String, ProviderError> {
    serialize_at(request, scope, false)
}

/// The whole request body, asking for the priority tier where `fast`.
pub(super) fn serialize_at(
    request: &Request<'_>,
    scope: ContinuationScope,
    fast: bool,
) -> Result<String, ProviderError> {
    match request.effort {
        Some(crucible_models::Effort::Max) => {
            return Err(super::protocol(
                "Google thinking level must be low, medium, high or xhigh",
            ));
        }
        Some(crucible_models::Effort::Xhigh) if !xhigh(request.model) => {
            return Err(super::protocol(
                "this Google model's thinking level must be low, medium or high",
            ));
        }
        _ => {}
    }
    let mut json = Json::new();
    let mut outcome = Ok(());
    json.object(|body| {
        body.text("model", request.model);
        if fast {
            body.text("service_tier", super::fast::TIER);
        }
        body.boolean("stream", true);
        body.boolean("store", false);
        if let Some(system) = request.system {
            body.text("system_instruction", system);
        }
        body.object("generation_config", |config| {
            config.number("max_output_tokens", request.max_tokens);
            if let Some(effort) = request.effort {
                config.text("thinking_level", effort.as_str());
            }
        });
        body.array("input", |input| {
            outcome = input::write(input, request, scope);
        });
        if !request.tools.is_empty() {
            body.array("tools", |tools| {
                for schema in request.tools {
                    let (parameters, description) = described(schema.schema);
                    tools.object(|tool| {
                        tool.text("type", "function");
                        tool.text("name", schema.name);
                        tool.text("description", &description);
                        tool.value("parameters", &serde_json::Value::Object(parameters));
                    });
                }
            });
        }
    });
    outcome.map(|()| json.finish())
}

/// The models whose thinking level goes up to `xhigh`, as Google's thinking
/// page (read 2026-12-07) lists them; every other model it lists stops at
/// `high`, and none takes `max`.
fn xhigh(model: &str) -> bool {
    matches!(model, "gemini-4-neon" | "gemini-4-hydrogen")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crucible_models::{Effort, RequestPurpose};
    use crucible_types::{Message, ToolSchema, Transcript};
    use serde_json::{Value, json};

    #[test]
    fn unsupported_google_efforts_are_rejected_before_serialization() {
        let transcript = Transcript::new();
        let request = |model, effort| Request {
            purpose: RequestPurpose::Turn,
            model,
            transcript: &transcript,
            tools: &[],
            max_tokens: 4096,
            system: None,
            effort: Some(effort),
            attached: &[],
            prompt_cache: None,
        };
        for model in [
            "gemini-4-carbon",
            "gemini-3.8-flash",
            "gemini-3.6-flash",
            "gemini-3.1-pro-preview",
        ] {
            for effort in [Effort::Xhigh, Effort::Max] {
                assert!(
                    serialize(&request(model, effort), scope()).is_err(),
                    "{model}"
                );
            }
        }
        for model in ["gemini-4-neon", "gemini-4-hydrogen"] {
            assert!(serialize(&request(model, Effort::Max), scope()).is_err());
            let body: Value =
                serde_json::from_str(&serialize(&request(model, Effort::Xhigh), scope()).unwrap())
                    .unwrap();
            assert_eq!(
                body.pointer("/generation_config/thinking_level"),
                Some(&json!("xhigh")),
                "{model}"
            );
        }
    }

    #[test]
    fn a_google_request_is_stateless_typed_and_uses_the_exact_generation_fields() {
        let mut transcript = Transcript::new();
        transcript.push(Message::said("hello")).unwrap();
        let request = Request {
            purpose: RequestPurpose::Turn,
            model: "gemini-3.8-flash",
            transcript: &transcript,
            tools: &[ToolSchema {
                name: "lookup",
                schema: r#"{"description":"Look up a file","type":"object","properties":{"path":{"type":"string"}},"required":["path"]}"#,
            }],
            max_tokens: 8192,
            system: Some("Be careful"),
            effort: Some(Effort::Medium),
            attached: &[],
            prompt_cache: None,
        };
        let actual: Value = serde_json::from_str(&serialize(&request, scope()).unwrap()).unwrap();
        assert_eq!(
            actual,
            json!({
                "model": "gemini-3.8-flash", "stream": true, "store": false,
                "system_instruction": "Be careful",
                "generation_config": {"max_output_tokens":8192, "thinking_level":"medium"},
                "input": [{"type":"user_input","content":[{"type":"text","text":"hello"}]}],
                "tools": [{"type":"function","name":"lookup","description":"Look up a file","parameters":{"type":"object","properties":{"path":{"type":"string"}},"required":["path"]}}]
            })
        );
    }

    fn scope() -> ContinuationScope {
        ContinuationScope::from_digest([1; 32])
    }

    fn text_attachment(bytes: &[u8]) -> Result<String, ProviderError> {
        use crucible_models::{Attached, Content};
        use crucible_types::Modality;
        let mut transcript = Transcript::new();
        transcript.push(Message::said("read this")).unwrap();
        serialize(
            &Request {
                purpose: RequestPurpose::Turn,
                model: "gemini-3.8-flash",
                transcript: &transcript,
                tools: &[],
                max_tokens: 4096,
                system: None,
                effort: None,
                attached: &[Attached {
                    message: 0,
                    index: 0,
                    media_type: "text/plain",
                    modality: Modality::Text,
                    content: Content::Bytes(bytes),
                }],
                prompt_cache: None,
            },
            scope(),
        )
    }

    #[test]
    fn text_attachment_bytes_are_utf8_text_not_base64_media() {
        let body = text_attachment("héllo\n\"quoted\"".as_bytes()).unwrap();
        let value: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(
            value.pointer("/input/0/content/1"),
            Some(&json!({
                "type":"text", "text":"héllo\n\"quoted\""
            }))
        );
    }

    #[test]
    fn text_attachment_invalid_utf8_is_refused_without_echoing_bytes() {
        let result = text_attachment(b"private-file-canary\xff");
        assert!(result.is_err());
        assert!(!format!("{result:?}").contains("private-file-canary"));
    }

    #[test]
    fn google_attachments_use_interactions_media_parts_and_recap_omits_bytes() {
        use crucible_models::{Attached, Content};
        use crucible_types::Modality;
        let mut transcript = Transcript::new();
        transcript.push(Message::said("inspect these")).unwrap();
        let attached = [
            Attached {
                message: 0,
                index: 0,
                media_type: "image/png",
                modality: Modality::Image,
                content: Content::Bytes(b"image"),
            },
            Attached {
                message: 0,
                index: 1,
                media_type: "application/pdf",
                modality: Modality::Pdf,
                content: Content::Bytes(b"pdf"),
            },
            Attached {
                message: 0,
                index: 2,
                media_type: "audio/wav",
                modality: Modality::Audio,
                content: Content::Bytes(b"audio"),
            },
            Attached {
                message: 0,
                index: 3,
                media_type: "video/mp4",
                modality: Modality::Video,
                content: Content::Bytes(b"video"),
            },
            Attached {
                message: 0,
                index: 4,
                media_type: "image/png",
                modality: Modality::Image,
                content: Content::Instead("image omitted"),
            },
        ];
        let request = Request {
            purpose: RequestPurpose::Turn,
            model: "gemini-3.8-flash",
            transcript: &transcript,
            tools: &[],
            max_tokens: 4096,
            system: None,
            effort: None,
            attached: &attached,
            prompt_cache: None,
        };
        let value: Value = serde_json::from_str(&serialize(&request, scope()).unwrap()).unwrap();
        assert_eq!(
            value.pointer("/input/0/content").unwrap(),
            &json!([
                {"type":"text","text":"inspect these"},
                {"type":"image","mime_type":"image/png","data":"aW1hZ2U="},
                {"type":"document","mime_type":"application/pdf","data":"cGRm"},
                {"type":"audio","mime_type":"audio/wav","data":"YXVkaW8="},
                {"type":"video","mime_type":"video/mp4","data":"dmlkZW8="},
                {"type":"text","text":"image omitted"},
            ])
        );
        let body = serialize(
            &Request {
                purpose: RequestPurpose::Recap,
                ..request
            },
            scope(),
        )
        .unwrap();
        assert!(!body.contains("aW1hZ2U="));
    }

    #[test]
    fn signed_history_is_replayed_exactly_across_google_model_switch_and_compaction() {
        use crucible_types::{
            Continuation, ContinuationData, ContinuationPart, RecordedToolOutput, StopReason,
            ToolArgs, ToolCall, ToolId, ToolResult,
        };
        let mut state =
            Continuation::new(super::super::PROTOCOL, "gemini-3.6-flash", scope()).unwrap();
        for part in [
            ContinuationPart::Opaque(
                ContinuationData::new(
                    r#"{"type":"thought","signature":"signed-thought","summary":[]}"#,
                )
                .unwrap(),
            ),
            ContinuationPart::Opaque(
                ContinuationData::new(r#"{"output":{"type":"model_output"}}"#).unwrap(),
            ),
            ContinuationPart::Text {
                start: 0,
                end: 2,
                data: ContinuationData::new(r#"{"type":"text","annotations":[]}"#).unwrap(),
            },
            ContinuationPart::Text {
                start: 2,
                end: 3,
                data: ContinuationData::new(r#"{"type":"text"}"#).unwrap(),
            },
            ContinuationPart::Call {
                index: 0,
                data: ContinuationData::new(
                    r#"{"type":"function_call","signature":"signed-call"}"#,
                )
                .unwrap(),
            },
        ] {
            state.push(part).unwrap();
        }
        let mut transcript = Transcript::new();
        transcript.push(Message::said("old")).unwrap();
        transcript.push(Message::said("keep")).unwrap();
        transcript
            .push(Message::Agent {
                text: "é!".into(),
                calls: vec![ToolCall {
                    id: ToolId::new("call-1"),
                    name: "read".into(),
                    args: ToolArgs::new(r#"{"path":"a"}"#),
                }],
                stop: Some(StopReason::WantsTools),
                continuation: Some(state.finish("é!", 1, Some(StopReason::WantsTools)).unwrap()),
            })
            .unwrap();
        transcript
            .push(Message::ToolResults(vec![ToolResult {
                id: ToolId::new("call-1"),
                output: RecordedToolOutput::ok("contents"),
            }]))
            .unwrap();
        transcript.compacted(1, "recap");
        let request = Request {
            purpose: RequestPurpose::Turn,
            model: "gemini-3.1-pro-preview",
            transcript: &transcript,
            tools: &[],
            max_tokens: 4096,
            system: None,
            effort: None,
            attached: &[],
            prompt_cache: None,
        };
        let actual: Value = serde_json::from_str(&serialize(&request, scope()).unwrap()).unwrap();
        let steps = actual.get("input").unwrap().as_array().unwrap();
        assert_eq!(
            steps.get(2..).unwrap(),
            &[
                json!({"type":"thought","signature":"signed-thought","summary":[]}),
                json!({"type":"model_output","content":[{"type":"text","text":"é","annotations":[]},{"type":"text","text":"!"}]}),
                json!({"type":"function_call","id":"call-1","name":"read","arguments":{"path":"a"},"signature":"signed-call"}),
                json!({"type":"function_result","call_id":"call-1","name":"read","result":"contents","is_error":false}),
            ]
        );
        for (purpose, recipient) in [
            (RequestPurpose::Recap, scope()),
            (
                RequestPurpose::Turn,
                ContinuationScope::from_digest([2; 32]),
            ),
        ] {
            let request = Request { purpose, ..request };
            let body = serialize(&request, recipient).unwrap();
            assert!(!body.contains("signed-thought"));
            assert!(!body.contains("signed-call"));
            let value: Value = serde_json::from_str(&body).unwrap();
            assert!(
                value
                    .get("input")
                    .unwrap()
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|step| step.get("type").and_then(Value::as_str) == Some("user_input"))
            );
        }
    }

    #[test]
    fn gemini_4_history_is_native_alone_and_across_the_listed_google_models() {
        use crucible_types::{
            Continuation, ContinuationData, ContinuationPart, RecordedToolOutput, StopReason,
            ToolArgs, ToolCall, ToolId, ToolResult,
        };
        let steps = |recorded: &str, asked: &str| -> Vec<Value> {
            let mut state = Continuation::new(super::super::PROTOCOL, recorded, scope()).unwrap();
            for part in [
                ContinuationPart::Opaque(
                    ContinuationData::new(
                        r#"{"type":"thought","signature":"signed-thought","summary":[]}"#,
                    )
                    .unwrap(),
                ),
                ContinuationPart::Call {
                    index: 0,
                    data: ContinuationData::new(
                        r#"{"type":"function_call","signature":"signed-call"}"#,
                    )
                    .unwrap(),
                },
            ] {
                state.push(part).unwrap();
            }
            let mut transcript = Transcript::new();
            transcript.push(Message::said("go")).unwrap();
            transcript
                .push(Message::Agent {
                    text: "".into(),
                    calls: vec![ToolCall {
                        id: ToolId::new("call-1"),
                        name: "read".into(),
                        args: ToolArgs::new(r#"{"path":"a"}"#),
                    }],
                    stop: Some(StopReason::WantsTools),
                    continuation: Some(state.finish("", 1, Some(StopReason::WantsTools)).unwrap()),
                })
                .unwrap();
            transcript
                .push(Message::ToolResults(vec![ToolResult {
                    id: ToolId::new("call-1"),
                    output: RecordedToolOutput::ok("contents"),
                }]))
                .unwrap();
            let request = Request {
                purpose: RequestPurpose::Turn,
                model: asked,
                transcript: &transcript,
                tools: &[],
                max_tokens: 4096,
                system: None,
                effort: None,
                attached: &[],
                prompt_cache: None,
            };
            let body: Value = serde_json::from_str(&serialize(&request, scope()).unwrap()).unwrap();
            body.get("input").unwrap().as_array().unwrap().clone()
        };
        let native = |steps: &[Value]| {
            steps
                .iter()
                .any(|step| step.get("signature").and_then(Value::as_str) == Some("signed-call"))
                && steps
                    .iter()
                    .any(|step| step.get("type").and_then(Value::as_str) == Some("thought"))
        };
        for (recorded, asked) in [
            ("gemini-4-hydrogen", "gemini-4-hydrogen"),
            ("gemini-4-carbon", "gemini-4-hydrogen"),
            ("gemini-3.8-flash", "gemini-4-neon"),
            ("gemini-4-neon", "gemini-3.1-pro-preview"),
        ] {
            assert!(native(&steps(recorded, asked)), "{recorded} -> {asked}");
        }
        assert!(
            !native(&steps("gemini-4-hydrogen", "gemini-unlisted")),
            "an unlisted recipient gets neutral history"
        );
    }
}
