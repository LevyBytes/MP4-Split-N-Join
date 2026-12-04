//! Cancellations read in time: the messages that came in together are handed on only after the
//! cancellations among them are recorded, so a request sent with its cancellation is cancelled
//! before it starts (and an export then never starts: [`super::run_command`]).

use std::io::{BufReader, Read};

use craft_mcp_server::{Incoming, read_message};
use serde_json::Value;

use super::Stop;

/// The next messages from `input`: the one waited for and the others already read with it, without
/// the cancellations among them, which are recorded in `stop` first. None once the input closes.
pub(super) fn next_messages<R: Read>(input: &mut BufReader<R>, stop: &Stop) -> Option<Vec<Incoming>> {
    let mut batch = vec![read_message(input, crate::pipe::MAX_LINE).ok()??];
    // a whole line already read waits for nothing more
    while input.buffer().contains(&b'\n') {
        match read_message(input, crate::pipe::MAX_LINE) {
            Ok(Some(next)) => batch.push(next),
            _ => break,
        }
    }
    batch.retain(|incoming| {
        if let Incoming::Line(line) = incoming
            && let Ok(v) = serde_json::from_str::<Value>(line)
            && v["method"] == "notifications/cancelled"
        {
            stop.cancel(&v["params"]["requestId"]);
            return false;
        }
        true
    });
    Some(batch)
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use serde_json::json;

    use super::*;
    use crate::mcp::{Host, run_command};

    fn line(v: &Value) -> String {
        format!("{v}\n")
    }

    #[test]
    fn a_cancellation_read_with_its_request_is_recorded_before_the_request_is_handed_on() {
        let request = json!({"jsonrpc": "2.0", "id": 23, "method": "tools/call", "params": {}});
        let cancel = json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": 23}});
        let other = json!({"jsonrpc": "2.0", "id": 24, "method": "tools/list"});
        let stop = Stop::default();
        let mut input = BufReader::new(Cursor::new(line(&request) + &line(&cancel) + &line(&other)));
        let batch = next_messages(&mut input, &stop).expect("messages");
        assert!(stop.wanted(Some(&json!(23))), "cancelled before the request is handed on");
        assert!(!stop.wanted(Some(&json!(24))));
        let ids: Vec<Value> = batch.iter().map(|m| if let Incoming::Line(l) = m { serde_json::from_str::<Value>(l).expect("JSON")["id"].clone() } else { Value::Null }).collect();
        assert_eq!(ids, [json!(23), json!(24)], "the others in order, without the cancellation");
        assert!(next_messages(&mut input, &stop).is_none(), "then the input is closed");
    }

    /// Records what it is asked.
    struct Asked(Vec<String>);

    impl Host for Asked {
        fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
            self.0.push(format!("{method} {}", params["id"]));
            Ok(json!({}))
        }
        fn window(&self) -> bool {
            false
        }
    }

    #[test]
    fn an_export_cancelled_before_it_begins_never_starts() {
        let mut host = Asked(Vec::new());
        let reply = run_command(&mut host, "export.join", json!({"path": "joined.mp4"}), &mut || true, &mut |_, _, _| {});
        assert!(reply.as_ref().is_err_and(|e| e.contains("cancelled")), "{reply:?}");
        assert!(host.0.is_empty(), "nothing asked of the app: {:?}", host.0);
        let other = run_command(&mut host, "split.here", json!({}), &mut || true, &mut |_, _, _| {});
        assert!(other.is_ok() && host.0 == ["run \"split.here\""], "a command that is not an export runs: {:?}", host.0);
    }
}
