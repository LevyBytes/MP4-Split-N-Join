//! A client bound to the app, as an agent's app is to the Android app's service: MCP `2026-07-28`
//! only, each request carrying its version and capabilities, with no `initialize` handshake (as My
//! Service Planner's binding has it). A request's id is a string or an integer; anything else is
//! refused.

use serde_json::{Value, json};

use super::{Agent, MODERN, VERSION_KEY, error, modern};

/// One message of a bound client: at most one reply. A response, or a notification, gets none;
/// `notifications/cancelled` stops the request it names (the caller sees it first, while another
/// request may still run).
pub fn handle_bound(agent: &mut Agent, line: &str) -> Option<String> {
    let Ok(msg) = serde_json::from_str::<Value>(line) else { return Some(error(Value::Null, -32700, "Parse error", None).to_string()) };
    let Some(o) = msg.as_object() else { return Some(error(Value::Null, -32600, "Invalid Request: one JSON-RPC message, not a batch", None).to_string()) };
    let method = o.get("method").and_then(Value::as_str)?;
    let Some(id) = o.get("id").cloned() else {
        if method == "notifications/cancelled" {
            agent.stop.cancel(&msg["params"]["requestId"]);
        }
        return None;
    };
    if !(id.is_string() || id.is_i64() || id.is_u64()) {
        return Some(error(Value::Null, -32600, "Invalid Request: an id is a string or an integer", None).to_string());
    }
    let params = o.get("params").cloned().unwrap_or(Value::Null);
    let reply = if method == "initialize" {
        error(id, -32601, &format!("initialize is not used here: each request carries _meta `{VERSION_KEY}` {MODERN}"), Some(json!({"supported": [MODERN]})))
    } else if let Some(version) = params["_meta"][VERSION_KEY].as_str() {
        let token = params["_meta"]["progressToken"].clone();
        agent.current = Some((id.clone(), (!token.is_null()).then_some(token)));
        let reply = modern(agent, id, method, &params, version, &[MODERN]);
        agent.current = None;
        reply
    } else {
        error(id, -32602, &format!("missing _meta `{VERSION_KEY}`"), Some(json!({"supported": [MODERN]})))
    };
    Some(reply.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{App, Decoding};
    use crate::mcp::{Local, Stop};
    use crate::settings::Settings;

    fn agent() -> Agent {
        Agent::new(Box::new(Local(App::headless(Settings::default(), Decoding::Software("test".into())))), Stop::default())
    }

    fn ask(agent: &mut Agent, id: Value, method: &str, params: Value) -> Value {
        let mut params = params;
        params["_meta"] = json!({"io.modelcontextprotocol/protocolVersion": MODERN, "io.modelcontextprotocol/clientCapabilities": {}});
        let line = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string();
        serde_json::from_str(&handle_bound(agent, &line).expect("a reply")).expect("JSON")
    }

    #[test]
    fn modern_requests_are_answered() {
        let mut a = agent();
        let found = ask(&mut a, json!(1), "server/discover", json!({}));
        assert_eq!(found["id"], 1);
        assert_eq!(found["result"]["supportedVersions"], json!([MODERN]));
        let tools = ask(&mut a, json!("t"), "tools/list", json!({}));
        let names: Vec<&str> = tools["result"]["tools"].as_array().expect("tools").iter().filter_map(|t| t["name"].as_str()).collect();
        assert!(names.contains(&"command_run") && names.contains(&"render_frame"));
        assert!(!names.iter().any(|n| n.starts_with("ui_")), "no window, so none of its tools: {names:?}");
        let listed = ask(&mut a, json!(u64::MAX), "tools/call", json!({"name": "command_list", "arguments": {}}));
        assert_eq!(listed["id"], json!(u64::MAX), "a large id comes back as it went");
        assert!(listed["result"]["structuredContent"].is_object());
        let missing = ask(&mut a, json!(2), "tools/call", json!({"name": "command_run", "arguments": {"id": "file.open", "args": {"path": "relative.mp4"}}}));
        assert_eq!(missing["result"]["isError"], true);
    }

    #[test]
    fn what_is_not_a_bound_request_is_refused_or_ignored() {
        let mut a = agent();
        let reply = |a: &mut Agent, line: &str| handle_bound(a, line).map(|r| serde_json::from_str::<Value>(&r).expect("JSON"));
        assert_eq!(reply(&mut a, "{").expect("refused")["error"]["code"], -32700);
        assert_eq!(reply(&mut a, "[]").expect("refused")["error"]["code"], -32600);
        for id in [json!(null), json!(1.5), json!(true), json!({"a": 1})] {
            let r = reply(&mut a, &json!({"jsonrpc": "2.0", "id": id, "method": "tools/list"}).to_string()).expect("refused");
            assert_eq!((r["id"].clone(), r["error"]["code"].clone()), (Value::Null, json!(-32600)), "id {id}");
        }
        let init = reply(&mut a, r#"{"jsonrpc":"2.0","id":3,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}"#).expect("refused");
        assert_eq!((init["error"]["code"].clone(), init["error"]["data"]["supported"].clone()), (json!(-32601), json!([MODERN])));
        let bare = reply(&mut a, r#"{"jsonrpc":"2.0","id":4,"method":"tools/list"}"#).expect("refused");
        assert_eq!(bare["error"]["code"], -32602);
        let old = reply(&mut a, &json!({"jsonrpc": "2.0", "id": 5, "method": "tools/list", "params": {"_meta": {VERSION_KEY: "2025-11-25", "io.modelcontextprotocol/clientCapabilities": {}}}}).to_string()).expect("refused");
        assert_eq!(old["error"]["code"], -32022);
        assert!(reply(&mut a, r#"{"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":9}}"#).is_none());
        assert!(reply(&mut a, r#"{"jsonrpc":"2.0","id":7,"result":{}}"#).is_none(), "a response asks nothing");
    }
}
