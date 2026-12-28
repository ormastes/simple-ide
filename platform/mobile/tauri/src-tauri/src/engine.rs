//! The Simple engine (`src/office/pocket`), linked in as machine code.
//!
//! One thread owns it. `pocket_step(state, message)` returns the next state
//! and the reply and keeps nothing, so every object an event creates dies with
//! the runtime scope around the call, and memory stays flat.

use std::sync::mpsc::{channel, Sender};

/// The unit, record and group separators frame the protocol, so no field may
/// contain one. NUL cannot be stored in a text document.
fn clean(field: &str) -> String {
    field.chars().filter(|c| !matches!(c, '\0' | '\u{1d}'..='\u{1f}')).collect()
}

type Job = (String, Sender<Vec<String>>);

pub struct Engine(Sender<Job>);

impl Engine {
    pub fn start(folder: String) -> std::io::Result<Self> {
        let (jobs, queue) = channel::<Job>();
        std::thread::Builder::new()
            .name("simple-office".into())
            // Formula evaluation recurses once per dependent cell.
            .stack_size(64 << 20)
            .spawn(move || {
                let mut state = String::new();
                native::init();
                for (message, reply) in queue {
                    let message = if state.is_empty() { format!("start\u{1f}{folder}") } else { message };
                    let out = native::step(&state, &message);
                    let fields = match out.split_once('\u{1d}') {
                        Some((next, answer)) => {
                            state = next.to_string();
                            answer.split('\u{1f}').map(String::from).collect()
                        }
                        None => vec!["error".into(), "The office engine gave no answer".into()],
                    };
                    let _ = reply.send(fields);
                }
            })?;
        Ok(Self(jobs))
    }

    /// Runs one event. The first one opens the library, whatever it asks.
    pub fn send(&self, fields: &[String]) -> Result<Vec<String>, String> {
        let message = fields.iter().map(|f| clean(f)).collect::<Vec<_>>().join("\u{1f}");
        let (reply, answer) = channel();
        self.0.send((message, reply)).map_err(|_| "The office engine stopped".to_string())?;
        answer.recv().map_err(|_| "The office engine stopped".to_string())
    }
}

#[cfg(simple_engine)]
mod native {
    extern "C" {
        fn __simple_runtime_init();
        #[link_name = "office.pocket.main.pocket_step"]
        fn pocket_step(state: i64, message: i64) -> i64;
        fn rt_string_new(bytes: *const u8, len: u64) -> i64;
        fn rt_string_data(value: i64) -> *const u8;
        fn rt_string_len(value: i64) -> i64;
        fn rt_transient_array_scope_begin() -> i8;
        fn rt_transient_array_scope_pause() -> i8;
        fn rt_transient_array_scope_end() -> i8;
    }

    pub fn init() {
        unsafe { __simple_runtime_init() }
    }

    pub fn step(state: &str, message: &str) -> String {
        // SAFETY: only the engine thread calls this; both inputs are copied
        // by rt_string_new, and the result is copied out before the scope that
        // owns it ends.
        unsafe {
            let scoped = rt_transient_array_scope_begin() == 1;
            let out = pocket_step(
                rt_string_new(state.as_ptr(), state.len() as u64),
                rt_string_new(message.as_ptr(), message.len() as u64),
            );
            let (data, len) = (rt_string_data(out), rt_string_len(out));
            let text = if data.is_null() || len < 0 {
                String::new()
            } else {
                String::from_utf8_lossy(std::slice::from_raw_parts(data, len as usize)).into_owned()
            };
            if scoped {
                rt_transient_array_scope_pause();
                rt_transient_array_scope_end();
            }
            text
        }
    }
}

/// Desktop development builds without the engine archives still open a window.
/// `build.rs` refuses this for Android and iOS.
#[cfg(not(simple_engine))]
mod native {
    pub fn init() {}
    pub fn step(_: &str, _: &str) -> String {
        "-\u{1d}error\u{1f}This build has no office engine. Run scripts/build-engine.shs first.".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separators_and_nul_never_reach_the_engine() {
        assert_eq!(clean("a\u{1f}b\u{1e}c\u{1d}d\0e\n\t가"), "abcde\n\t가");
    }

    #[cfg(simple_engine)]
    mod linked {
        use super::*;

        fn open(name: &str, wipe: bool) -> (Engine, std::path::PathBuf) {
            let dir = std::env::temp_dir().join(format!("simple-office-{}-{name}", std::process::id()));
            if wipe {
                let _ = std::fs::remove_dir_all(&dir);
            }
            std::fs::create_dir_all(&dir).unwrap();
            (Engine::start(dir.to_string_lossy().into_owned()).unwrap(), dir)
        }

        fn send(engine: &Engine, fields: &[&str]) -> Vec<String> {
            engine.send(&fields.iter().map(|f| f.to_string()).collect::<Vec<_>>()).unwrap()
        }

        #[test]
        fn an_edit_survives_the_death_of_the_process() {
            let (engine, dir) = open("recover", true);
            send(&engine, &["start"]);
            send(&engine, &["new", "doc"]);
            assert_eq!(send(&engine, &["text", "초안 draft"])[0], "status");
            drop(engine); // no save, no close
            let (engine, _) = open("recover", false);
            let screen = send(&engine, &["start"]);
            assert_eq!(screen[0], "render");
            assert!(screen[1].contains("초안 draft</textarea>"), "{}", screen[1]);
            let _ = std::fs::remove_dir_all(dir);
        }

        #[test]
        fn formulas_and_errors_come_back_as_fields() {
            let (engine, dir) = open("sheet", true);
            send(&engine, &["start"]);
            send(&engine, &["new", "sheet"]);
            send(&engine, &["set", "A1", "5", "A2"]);
            let screen = send(&engine, &["set", "A2", "=A1*3", "A3"]);
            assert!(screen[1].contains("class='num'>15<"), "{}", screen[1]);
            assert_eq!(send(&engine, &["open", "../../etc/passwd"])[0], "error");
            let _ = std::fs::remove_dir_all(dir);
        }

        /// Every kind of event many times over: a value that outlives its
        /// scope would crash here or change an answer.
        #[test]
        fn repeated_events_stay_stable() {
            let (engine, dir) = open("soak", true);
            send(&engine, &["start"]);
            let mut first: Vec<Vec<String>> = Vec::new();
            for round in 0..150 {
                let mut answers = Vec::new();
                for step in [
                    &["new", "doc"][..], &["text", "# T\n\n**b** *i*\n- [x] c\n| a | b |\n| - | - |\n| 1 | 2 |"],
                    &["mode", "read"], &["export", "docx"], &["export", "md"], &["rename", "Soak"], &["delete", "Soak.md"],
                    &["new", "sheet"], &["set", "A1", "2", "A2"], &["set", "A2", "=SUM(A1:A1)*ROUND(2.345;2)", "B1"],
                    &["undo"], &["redo"], &["export", "xlsx"], &["export", "csv"], &["delete", "Untitled.csv"],
                    &["new", "slides"], &["slide_add"], &["slide", "0"], &["slide_del"], &["delete", "Untitled.slides"],
                    &["search", "wel"], &["search", ""], &["nonsense"],
                ] {
                    answers.push(send(&engine, step));
                }
                if round == 0 {
                    first = answers;
                } else {
                    assert!(answers == first, "round {round} answered differently");
                }
            }
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}
