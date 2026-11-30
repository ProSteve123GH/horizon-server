//! Dedicated-server event stream, copied from upstream
//! `horizon-client/src/game/interface/dedicated/events.rs`.
//!
//! Typed events for `server-events SINCE`; no game or graphics dependency.

use serde_json::{Value, json};
use std::{collections::VecDeque, sync::Mutex};

/// The events kept for a reader that polls late.
const KEPT: usize = 1000;

struct Events {
    /// The number of the next event (the first is 1).
    next: u64,
    kept: VecDeque<Value>,
}

static EVENTS: Mutex<Events> = Mutex::new(Events {
    next: 1,
    kept: VecDeque::new(),
});

/// Records one event: its kind, the player's name and UUID, and what else it says.
pub fn record(kind: &str, name: &str, uuid: u128, mut fields: Value) {
    fields["name"] = name.into();
    fields["uuid"] = horizon_protocol::crypto::uuid_string(uuid).into();
    push(kind, fields);
}

/// Records an event of the server itself, with no player (a world save or an IP ban).
pub fn record_server(kind: &str, fields: Value) {
    push(kind, fields);
}

fn push(kind: &str, mut fields: Value) {
    let mut events = EVENTS.lock().unwrap_or_else(|e| e.into_inner());
    fields["seq"] = events.next.into();
    fields["type"] = kind.into();
    fields["time"] = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
        .into();
    events.next += 1;
    if events.kept.len() == KEPT {
        events.kept.pop_front();
    }
    events.kept.push_back(fields);
}

/// `server-events SINCE`: the events numbered above `since`, and the number to ask from next.
pub fn since(since: u64) -> Value {
    let events = EVENTS.lock().unwrap_or_else(|e| e.into_inner());
    let after: Vec<&Value> = events
        .kept
        .iter()
        .filter(|e| e["seq"].as_u64().is_some_and(|s| s > since))
        .collect();
    json!({ "next": events.next - 1, "events": after })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_are_numbered_and_read_from_a_number() {
        // Other tests record list changes into the same process-wide stream, so match our own
        // events by their marker instead of assuming an exact global count.
        let first = since(u64::MAX)["next"].as_u64().unwrap();
        record("join", "EventsTest", 1, json!({ "marker": "events-test" }));
        record(
            "chat",
            "EventsTest",
            1,
            json!({ "marker": "events-test", "message": "hi" }),
        );
        let read = since(first);
        let events = read["events"].as_array().unwrap();
        assert!(read["next"].as_u64().unwrap() >= first + 2);
        let ours: Vec<&Value> = events
            .iter()
            .filter(|e| e["marker"] == "events-test")
            .collect();
        assert_eq!(ours.len(), 2);
        assert_eq!(ours[0]["type"], "join");
        assert_eq!(ours[1]["type"], "chat");
        assert_eq!(ours[1]["message"], "hi");
        assert_eq!(ours[1]["uuid"], "00000000-0000-0000-0000-000000000001");
        assert!(ours[0]["seq"].as_u64().unwrap() > first);
        assert!(ours[1]["seq"].as_u64().unwrap() > ours[0]["seq"].as_u64().unwrap());
        record_server("events-test-server", json!({ "marker": "events-test-server" }));
        let after = since(first);
        let server_event = after["events"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["marker"] == "events-test-server")
            .unwrap();
        assert_eq!(server_event["type"], "events-test-server");
        assert!(server_event.get("name").is_none() && server_event.get("uuid").is_none());
    }
}
