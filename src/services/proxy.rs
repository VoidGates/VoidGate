//! Turns an OpenAI-style chat body into a forward or a local refusal.
//!
//! shortcut: `messages[].content` must be a string. Multimodal content arrays
//! are rejected until the proxy can scan every part.

use serde_json::{json, Value};

use crate::{
    domain::{
        action::Action,
        detectors::{personal_data, Detector},
    },
    error::AppError,
    services::chat::{action_of, inspect, Verdict, MAX_CONTENT_BYTES},
};

const REFUSAL: &str = "I can't help with that request.";

pub(crate) enum Gate {
    Block,
    Forward(String),
}

/// Decides the request and reports what was found across all its messages.
pub(crate) fn gate(
    raw: &str,
    detectors: &[Box<dyn Detector>],
) -> Result<(Gate, Verdict), AppError> {
    let mut value: Value = serde_json::from_str(raw).map_err(|error| {
        if error.is_syntax() {
            AppError::InvalidJson
        } else {
            AppError::InvalidBody
        }
    })?;
    let object = value.as_object().ok_or(AppError::InvalidBody)?;
    if object
        .keys()
        .any(|key| !matches!(key.as_str(), "model" | "messages" | "stream"))
    {
        return Err(AppError::InvalidBody);
    }
    if object
        .get("stream")
        .is_some_and(|stream| stream.as_bool() != Some(false))
    {
        return Err(AppError::InvalidBody);
    }
    let model = object
        .get("model")
        .and_then(Value::as_str)
        .ok_or(AppError::InvalidBody)?;
    if model.is_empty()
        || model.len() > 128
        || !model
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_./:".contains(&b))
    {
        return Err(AppError::InvalidBody);
    }
    let Some(messages) = value.get_mut("messages").and_then(Value::as_array_mut) else {
        return Err(AppError::InvalidBody);
    };
    if messages.is_empty() {
        return Err(AppError::InvalidBody);
    }

    let mut block = false;
    let mut verdict = Verdict::allow();
    let mut masked: Vec<(usize, String)> = Vec::new();
    for (index, message) in messages.iter().enumerate() {
        let object = message.as_object().ok_or(AppError::InvalidBody)?;
        if object
            .keys()
            .any(|key| !matches!(key.as_str(), "role" | "content"))
            || !matches!(
                object.get("role").and_then(Value::as_str),
                Some("system" | "developer" | "user" | "assistant")
            )
        {
            return Err(AppError::InvalidBody);
        }
        let Some(content) = message.get("content").and_then(Value::as_str) else {
            return Err(AppError::InvalidBody);
        };
        if content.len() > MAX_CONTENT_BYTES {
            return Err(AppError::PayloadTooLarge);
        }
        let findings = inspect(detectors, content);
        verdict.absorb(&findings);
        match action_of(&findings) {
            Action::Block => block = true,
            Action::Mask => masked.push((index, personal_data::redact(content, &findings))),
            Action::Allow => {}
        }
    }
    if block {
        return Ok((Gate::Block, verdict));
    }
    for (index, content) in masked {
        messages[index]["content"] = Value::String(content);
    }
    let body = serde_json::to_string(&value).map_err(|_| AppError::InvalidBody)?;
    Ok((Gate::Forward(body), verdict))
}

/// Removes personal data from an upstream completion. A blocked assistant
/// message is replaced with a generic refusal. Also reports what was found
/// across all choices.
pub(crate) fn scrub(
    raw: &str,
    detectors: &[Box<dyn Detector>],
) -> Result<(String, Verdict), AppError> {
    let mut verdict = Verdict::allow();
    let mut value: Value = serde_json::from_str(raw).map_err(|_| AppError::Unavailable)?;
    let id = safe_identifier(value.get("id"), detectors)?;
    let model = safe_identifier(value.get("model"), detectors)?;
    if value.get("object").and_then(Value::as_str) != Some("chat.completion") {
        return Err(AppError::Unavailable);
    }
    let created = value
        .get("created")
        .and_then(Value::as_u64)
        .ok_or(AppError::Unavailable)?;
    let usage = value.get("usage").map(|usage| {
        let prompt = usage.get("prompt_tokens").and_then(Value::as_u64).ok_or(AppError::Unavailable)?;
        let completion = usage.get("completion_tokens").and_then(Value::as_u64).ok_or(AppError::Unavailable)?;
        let total = usage.get("total_tokens").and_then(Value::as_u64).ok_or(AppError::Unavailable)?;
        Ok::<_, AppError>(json!({"prompt_tokens": prompt, "completion_tokens": completion, "total_tokens": total}))
    }).transpose()?;
    let choices = value
        .get_mut("choices")
        .and_then(Value::as_array_mut)
        .ok_or(AppError::Unavailable)?;
    if choices.is_empty() {
        return Err(AppError::Unavailable);
    }
    let mut safe_choices = Vec::with_capacity(choices.len());
    for choice in choices.iter_mut() {
        let index = choice
            .get("index")
            .and_then(Value::as_u64)
            .ok_or(AppError::Unavailable)?;
        let finish_reason = match choice.get("finish_reason") {
            Some(Value::String(reason))
                if matches!(reason.as_str(), "stop" | "length" | "content_filter") =>
            {
                reason.as_str()
            }
            _ => return Err(AppError::Unavailable),
        }
        .to_owned();
        let message = choice
            .get_mut("message")
            .and_then(Value::as_object_mut)
            .ok_or(AppError::Unavailable)?;
        if message.iter().any(|(key, value)| match key.as_str() {
            "role" | "content" => false,
            "refusal" | "tool_calls" | "function_call" | "audio" => !value.is_null(),
            "annotations" => value.as_array().is_none_or(|items| !items.is_empty()),
            _ => true,
        }) || message.get("role").and_then(Value::as_str) != Some("assistant")
        {
            return Err(AppError::Unavailable);
        }
        let content = message.get_mut("content").ok_or(AppError::Unavailable)?;
        let text = content.as_str().ok_or(AppError::Unavailable)?;
        let owned = text.to_owned();
        let findings = inspect(detectors, &owned);
        verdict.absorb(&findings);
        let blocked = matches!(action_of(&findings), Action::Block);
        match action_of(&findings) {
            Action::Block => *content = json!(REFUSAL),
            Action::Mask => *content = json!(personal_data::redact(&owned, &findings)),
            Action::Allow => {}
        }
        safe_choices.push(json!({"index": index, "finish_reason": if blocked { "content_filter" } else { &finish_reason }, "message": {"role": "assistant", "content": content}}));
    }
    let mut response = json!({"id": id, "object": "chat.completion", "created": created, "model": model, "choices": safe_choices});
    if let Some(usage) = usage {
        response["usage"] = usage;
    }
    let body = serde_json::to_string(&response).map_err(|_| AppError::Unavailable)?;
    Ok((body, verdict))
}

pub(crate) fn refusal_body() -> &'static str {
    r#"{"id":"voidgate","object":"chat.completion","created":0,"model":"voidgate","choices":[{"index":0,"finish_reason":"content_filter","message":{"role":"assistant","content":"I can't help with that request."}}]}"#
}

fn safe_identifier(
    value: Option<&Value>,
    detectors: &[Box<dyn Detector>],
) -> Result<String, AppError> {
    let text = value.and_then(Value::as_str).ok_or(AppError::Unavailable)?;
    if text.is_empty()
        || text.len() > 128
        || !text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_./:".contains(&b))
        || !matches!(action_of(&inspect(detectors, text)), Action::Allow)
    {
        return Err(AppError::Unavailable);
    }
    Ok(text.to_owned())
}

#[cfg(test)]
mod tests {
    use super::{gate, scrub};
    use crate::{domain::detectors::default_detectors, error::AppError};
    use serde_json::{json, Value};

    fn completion() -> Value {
        json!({"id":"chat-test","object":"chat.completion","created":123,"model":"test-model",
            "choices":[{"index":0,"finish_reason":"stop","message":{"role":"assistant","content":"hello"}}]})
    }

    #[test]
    fn rejects_uninspected_request_fields_and_streaming() {
        let detectors = default_detectors();
        for body in [
            r#"{"model":"m","stream":true,"messages":[{"role":"user","content":"hi"}]}"#,
            r#"{"model":"m","messages":[{"role":"user","content":"hi","tool_calls":[{"function":{"arguments":"secret"}}]}]}"#,
            r#"{"model":"m","messages":[{"role":"user","content":"hi"}],"tools":[{"description":"secret"}]}"#,
            r#"{"model":"m","messages":[{"role":"user","content":["hi"]}]}"#,
        ] {
            assert!(gate(body, &detectors).is_err(), "{body}");
        }
    }

    #[test]
    fn rejects_uninspectable_responses_and_discards_metadata() {
        let detectors = default_detectors();
        let mut variants = Vec::new();
        let mut value = completion();
        value["choices"][0]["message"]["tool_calls"] = json!([{"function":{"arguments":"secret"}}]);
        variants.push(value);
        let mut value = completion();
        value["choices"][0]["message"]["refusal"] = json!("secret");
        variants.push(value);
        let mut value = completion();
        value["id"] = json!("ada@example.com");
        variants.push(value);
        let mut value = completion();
        value["choices"][0]["finish_reason"] = json!("tool_calls");
        variants.push(value);
        for value in variants {
            assert!(matches!(
                scrub(&value.to_string(), &detectors),
                Err(AppError::Unavailable)
            ));
        }
        let mut value = completion();
        value["secret"] = json!("private");
        let (body, _) = scrub(&value.to_string(), &detectors).expect("valid response");
        assert!(!body.contains("private"));
        assert!(body.contains("hello"));
    }

    #[test]
    fn missing_or_invalid_required_fields_fail_closed() {
        let detectors = default_detectors();
        for pointer in [
            "/id",
            "/object",
            "/created",
            "/model",
            "/choices",
            "/choices/0/index",
            "/choices/0/finish_reason",
            "/choices/0/message",
            "/choices/0/message/role",
            "/choices/0/message/content",
        ] {
            let (parent, key) = pointer.rsplit_once('/').expect("pointer");
            for invalid in [None, Some(Value::Null)] {
                let mut value = completion();
                let object = value
                    .pointer_mut(parent)
                    .expect("parent")
                    .as_object_mut()
                    .expect("object");
                match invalid {
                    None => {
                        object.remove(key);
                    }
                    Some(invalid) => {
                        object.insert(key.to_owned(), invalid);
                    }
                }
                assert!(
                    matches!(
                        scrub(&value.to_string(), &detectors),
                        Err(AppError::Unavailable)
                    ),
                    "{pointer}"
                );
            }
        }
        let mut value = completion();
        value["usage"] = Value::Null;
        assert!(matches!(
            scrub(&value.to_string(), &detectors),
            Err(AppError::Unavailable)
        ));
    }
}
