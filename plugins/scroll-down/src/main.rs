mod word_wrap;

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use serde_json::{Value, json};
use winc_plugin::{Call, Fault, Handler, Host, Messages, Reply};

const SCROLL_ACTION: &str = "toggle-scroll-bottom";
const WRAP_ACTION: &str = "toggle-word-wrap";
const LAST_LINE: u64 = 9_007_199_254_740_991;

#[derive(Default)]
struct State {
    active: Option<u64>,
    enabled: HashSet<u64>,
    revisions: HashMap<u64, u64>,
}

impl State {
    fn activate(&mut self, document: Option<u64>) -> bool {
        self.active = document;
        document.is_some_and(|id| self.enabled.contains(&id))
    }

    fn toggle(&mut self) -> Option<(u64, bool)> {
        let document = self.active?;
        let enabled = if self.enabled.remove(&document) {
            false
        } else {
            self.enabled.insert(document);
            true
        };
        Some((document, enabled))
    }

    fn enabled(&self, document: u64) -> bool {
        self.enabled.contains(&document)
    }

    fn revision_changed(&mut self, document: u64, revision: u64) -> bool {
        self.revisions.insert(document, revision) != Some(revision)
    }
}

#[derive(Default)]
struct ScrollDown {
    state: Mutex<State>,
}

impl ScrollDown {
    fn toggle_word_wrap(&self, host: &Host) {
        match word_wrap::toggle() {
            Ok(on) => {
                let message = if on {
                    "自动换行已开启（若未立即生效，切换一下窗口焦点即可）/ Word wrap on"
                } else {
                    "自动换行已关闭（若未立即生效，切换一下窗口焦点即可）/ Word wrap off"
                };
                host.notify("winc/notify", json!({"message": message}));
            }
            Err(error) => {
                host.notify(
                    "winc/notify",
                    json!({"message": format!("无法切换自动换行 / Failed to toggle word wrap: {error}"), "level": "error"}),
                );
            }
        }
    }

    fn scroll_to_end(host: &Host, document: u64) {
        host.request_then(
            "winc/scrollEditor",
            json!({"document": document, "line": LAST_LINE}),
            |_, _| {},
        );
    }

    fn active_changed(&self, host: &Host, document: Option<u64>) {
        let enabled = self.state.lock().unwrap().activate(document);
        if enabled && let Some(document) = document {
            Self::scroll_to_end(host, document);
        }
    }

    fn toggle_scroll(&self, host: &Host) {
        let Some((document, enabled)) = self.state.lock().unwrap().toggle() else {
            host.notify(
                "winc/notify",
                json!({"message": "请先聚焦一个文本编辑标签 / Focus a text editor tab first"}),
            );
            return;
        };
        let message = if enabled {
            "当前标签自动滚动已开启 / Auto-scroll on for this tab"
        } else {
            "当前标签自动滚动已关闭 / Auto-scroll off for this tab"
        };
        host.notify("winc/notify", json!({"message": message}));
        if enabled {
            Self::scroll_to_end(host, document);
        }
    }

    fn selection_changed(&self, host: &Host, params: &Value) {
        let Some(document) = params.get("document").and_then(Value::as_u64) else {
            return;
        };
        let Some(revision) = params.get("revision").and_then(Value::as_u64) else {
            return;
        };
        let should_scroll = {
            let mut state = self.state.lock().unwrap();
            if state.active != Some(document) {
                state.active = Some(document);
            }
            state.enabled(document) && state.revision_changed(document, revision)
        };
        if should_scroll {
            Self::scroll_to_end(host, document);
        }
    }
}

impl Handler for ScrollDown {
    fn notify(&self, host: &Host, method: &str, params: Value) {
        match method {
            "winc/initialize" => {
                host.notify("winc/watchSelection", json!({"enabled": true}));
            }
            "winc/activeEditorChanged" => {
                self.active_changed(host, params.get("document").and_then(Value::as_u64));
            }
            "winc/action" => match params.get("action").and_then(Value::as_str) {
                Some(SCROLL_ACTION) => self.toggle_scroll(host),
                Some(WRAP_ACTION) => self.toggle_word_wrap(host),
                _ => {}
            },
            "winc/selectionChanged" => self.selection_changed(host, &params),
            _ => {}
        }
    }

    fn request(&self, _host: &Host, _call: &mut Call) -> Reply {
        Err(Fault::Method.into())
    }
}

fn fault_key(fault: Fault) -> &'static str {
    match fault {
        Fault::Method => "fault.method",
        Fault::Invalid => "fault.invalid",
        Fault::Limit => "fault.limit",
        Fault::Stale => "fault.stale",
        Fault::Readonly => "fault.readonly",
        Fault::Busy => "fault.busy",
        Fault::Target => "fault.target",
        Fault::Failed => "fault.failed",
        Fault::Cancelled => "fault.cancelled",
    }
}

fn main() {
    let messages = Messages::new(
        &[
            ("en-US", include_str!("../locales/en-US.json")),
            ("zh-CN", include_str!("../locales/zh-CN.json")),
        ],
        fault_key,
    );
    winc_plugin::serve(messages, ScrollDown::default());
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Write};
    use std::sync::{Arc, Mutex};

    use serde_json::{Value, json};
    use winc_plugin::{Handler, Host, Messages};

    use super::{Fault, SCROLL_ACTION, ScrollDown, State, fault_key};

    #[derive(Clone, Default)]
    struct Sink(Arc<Mutex<Vec<u8>>>);

    impl Write for Sink {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn outgoing(sink: &Sink) -> Vec<Value> {
        let bytes = sink.0.lock().unwrap().clone();
        let mut input = Cursor::new(bytes);
        std::iter::from_fn(|| winc_plugin::wire::read(&mut input)).collect()
    }

    #[test]
    fn auto_scroll_is_independent_for_each_document() {
        let mut state = State::default();
        assert!(!state.activate(Some(10)));
        assert_eq!(state.toggle(), Some((10, true)));

        assert!(!state.activate(Some(20)));
        assert_eq!(state.toggle(), Some((20, true)));

        assert!(state.activate(Some(10)));
        assert_eq!(state.toggle(), Some((10, false)));
        assert!(state.enabled(20));
        assert!(!state.enabled(10));
    }

    #[test]
    fn selection_updates_scroll_only_when_the_document_revision_changes() {
        let mut state = State::default();
        state.activate(Some(10));
        state.toggle();

        assert!(state.revision_changed(10, 1));
        assert!(!state.revision_changed(10, 1));
        assert!(state.revision_changed(10, 2));
        assert!(state.enabled(10));
    }

    #[test]
    fn action_toggles_scroll_only_for_active_document() {
        let sink = Sink::default();
        let host = Host::new(
            sink.clone(),
            Messages::new(&[("en-US", "{}")], fault_key as fn(Fault) -> &'static str),
        );
        let plugin = ScrollDown::default();
        plugin.notify(&host, "winc/activeEditorChanged", json!({"document": 10}));
        plugin.notify(
            &host,
            "winc/action",
            json!({"action": SCROLL_ACTION, "context": {}}),
        );
        plugin.notify(&host, "winc/activeEditorChanged", json!({"document": 20}));

        let messages = outgoing(&sink);
        assert_eq!(messages[0]["method"], "winc/notify");
        assert_eq!(messages[1]["method"], "winc/scrollEditor");
        assert_eq!(messages[1]["params"]["document"], 10);
        assert_eq!(messages[1]["params"]["line"], super::LAST_LINE);

        plugin.selection_changed(&host, &json!({"document": 10, "revision": 1}));
        plugin.selection_changed(&host, &json!({"document": 10, "revision": 1}));
        plugin.selection_changed(&host, &json!({"document": 10, "revision": 2}));
        plugin.selection_changed(&host, &json!({"document": 20, "revision": 1}));
        let messages = outgoing(&sink);
        assert_eq!(messages.len(), 4);
        assert_eq!(messages[2]["method"], "winc/scrollEditor");
        assert_eq!(messages[2]["params"]["document"], 10);
        assert_eq!(messages[3]["method"], "winc/scrollEditor");
        assert_eq!(messages[3]["params"]["document"], 10);
    }
}
