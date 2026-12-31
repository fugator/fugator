//! What someone sees who asks from outside what the expressions of a program that performs give and cost. What a program
//! gives is not stated here (AGENTS.md rule 30), only that what is said fits together, and to whom it is said.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Sender, channel};
use std::thread::JoinHandle;
use std::time::Duration;

use fugator::command::{Performance, Told, Watches, in_short, perform_and_look};
use fugator::json::Json;
use fugator::mcp::Server;
use fugator::play::Seen;
use fugator::project::{File, Project};
use fugator::sight::beside::{Offer, asks};
use fugator::sight::{By, Question, Sight};

const TEXT: &str =
    "(defop slow [(x Float) (k Int)] -> Float (fold x (range k) (fn [a i] (sin (+ a 0.1)))))
(let [n (+ (prev n 0.0) 1.0)
      all (for-each [x (range 3000)] (* n (float x)))]
  (+ (slow n 4000) (slow n 3) (float (count all))))
";

fn called(server: &mut Server, tool: &str, arguments: Json) -> Result<Json, String> {
    let params = Json::object([("name", tool.into()), ("arguments", arguments)]);
    let line =
        format!(r#"{{"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {params}}}"#);
    let answer = Json::read(&server.answer(&line).expect("an answer")).expect("JSON");
    let result = answer.get("result").expect("a result");
    if let Some(data) = result.get("structuredContent") {
        return Ok(data.clone());
    }
    let content = result
        .get("content")
        .and_then(Json::items)
        .expect("a problem");
    Err(content[0]
        .get("text")
        .and_then(Json::text)
        .expect("a text")
        .to_string())
}

fn number(of: &Json, name: &str) -> f64 {
    match of.get(name) {
        Some(Json::Number(text)) => text.parse().expect("a number"),
        Some(Json::Int(n)) => *n as f64,
        None => 0.0,
        other => panic!("{name}: {other:?}"),
    }
}

fn nodes(of: &Json) -> &[Json] {
    of.get("nodes").and_then(Json::items).expect("nodes")
}

fn text<'t>(of: &'t Json, name: &str) -> &'t str {
    of.get(name).and_then(Json::text).unwrap_or_default()
}

/// Who plays a program over MCP learns which expression takes longest, where it stands and what it gives; and a question for
/// one line gets no other.
#[test]
fn a_client_learns_what_takes_long() {
    let mut server = Server::default();
    let none = called(&mut server, "nodes", Json::object([])).unwrap_err();
    assert!(none.contains("begin with play"), "{none}");
    called(
        &mut server,
        "play",
        Json::object([("program", TEXT.into())]),
    )
    .expect("it plays");
    // A computer that does something else meanwhile makes any time longer.
    let all_given = std::iter::repeat_with(|| {
        called(&mut server, "nodes", Json::object([])).expect("it is known")
    });
    let is_first = |given: &Json| {
        let place = |expression: &str| {
            let mut all = nodes(given).iter();
            all.position(|of| text(of, "text") == expression)
        };
        // What it costs can be known before the first look at what it gives.
        let is_seen = |k: usize| !text(&nodes(given)[k], "gives").is_empty();
        place("(slow n 4000)").is_some_and(|long| {
            long <= 2 && is_seen(long) && place("(slow n 3)").is_none_or(|short| long < short)
        })
    };
    let all_given = all_given.inspect(|_| std::thread::sleep(Duration::from_millis(20)));
    let given = all_given.take(3000).find(is_first);
    let given = given.expect("it takes long");
    let tick = given.get("tick").expect("a tick");
    assert!((number(tick, "may_take_ms") - 1000.0 / 60.0).abs() < 0.01);
    assert!(number(tick, "cpu_ms") > 0.0);
    let all = nodes(&given);
    let place = |expression: &str| all.iter().position(|of| text(of, "text") == expression);
    let long = &all[place("(slow n 4000)").expect("it is there")];
    assert_eq!(number(long, "line"), 4.0, "{given}");
    assert!(!text(long, "gives").is_empty());
    let of_the_tick = 100.0 * number(tick, "cpu_ms") / number(tick, "may_take_ms");
    assert!((0.0..of_the_tick + 1.0).contains(&number(long, "percent")));
    let own = |of: &Json| number(of, "cpu_ms");
    assert!(
        all.windows(2).all(|two| own(&two[0]) >= own(&two[1])),
        "{given}"
    );

    let line = Json::object([("line", Json::Int(3)), ("by", "text".into())]);
    let given = called(&mut server, "nodes", line).expect("it is known");
    assert!(!nodes(&given).is_empty());
    assert!(
        nodes(&given).iter().all(|of| number(of, "line") == 3.0),
        "{given}"
    );
    let bytes = Json::object([("most", Json::Int(1)), ("by", "bytes".into())]);
    let given = called(&mut server, "nodes", bytes).expect("it is known");
    assert_eq!(nodes(&given).len(), 1);
    assert_eq!(
        text(&nodes(&given)[0], "text"),
        "(for-each [x (range 3000)] (* n (float x)))"
    );
    assert!(number(&given, "left_out") > 0.0);

    for (name, wrong) in [
        ("by", Json::from("time")),
        ("most", Json::Int(0)),
        ("line", "3".into()),
    ] {
        let problem = called(&mut server, "nodes", Json::object([(name, wrong)])).unwrap_err();
        assert!(problem.contains(name), "{problem}");
    }
    called(&mut server, "stop", Json::object([])).expect("it ends");
}

/// A program that performs as in a window, until this is dropped.
struct Window {
    sight: Arc<Sight>,
    lines: Option<Sender<Result<String, String>>>,
    thread: Option<JoinHandle<()>>,
}

impl Window {
    fn of(text: &str) -> Window {
        let file = File {
            name: "show.fuga".to_string(),
            text: text.to_string(),
        };
        let project = Project::new(file, Vec::new())
            .expect("a project")
            .performing();
        let sight = Arc::new(Sight::default());
        let (send, lines) = channel();
        let seen = Arc::clone(&sight);
        let (begins, begun) = channel();
        let thread = std::thread::spawn(move || {
            let performance = Performance {
                size: fugator::Size::Unknown,
                ticks: None,
                lines: &lines,
                writes: false,
                confirm: false,
                changes: None,
                keeps_up: false,
            };
            let mut look = |of: Seen| seen.sees(&of);
            let watches = Watches {
                look: Some(&mut look),
                values: Some(seen.values()),
                costs: Some(seen.costs()),
                ..Watches::default()
            };
            let mut hear = |of: Told| {
                if of == Told::Begins {
                    seen.has(Some(&project));
                    let _ = begins.send(());
                }
                Ok(())
            };
            let ended =
                perform_and_look(&project, &performance, None, in_short, watches, &mut hear);
            assert_eq!(ended, Ok(()));
            seen.has(None);
        });
        begun.recv().expect("it begins");
        Window {
            sight,
            lines: Some(send),
            thread: Some(thread),
        }
    }

    fn ends(&mut self) {
        let lines = self.lines.take().expect("it performs");
        let _ = lines.send(Ok(fugator::command::END.to_string()));
        drop(lines);
        self.thread
            .take()
            .expect("it performs")
            .join()
            .expect("it ends");
    }
}

/// A new folder of this test alone.
fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("fugator-sight-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    folder
}

/// Who looks from another process sees what runs in the window, as long as it is there, and only who can read the file in
/// which it is written how. The program gathers something only while someone has asked.
#[test]
fn a_window_is_seen_from_beside() {
    let folder = folder("beside");
    let question = Question::default();
    assert!(asks(&folder, &question).unwrap_err().contains("no window"));
    let mut window = Window::of(TEXT);
    let sight = Arc::clone(&window.sight);
    let is_gathered =
        |sight: &Sight| [sight.values(), sight.costs()].map(|of| of.load(Ordering::Relaxed));
    let offer = Offer::of(Arc::clone(&sight), &folder).expect("an offer");
    assert_eq!(is_gathered(&sight), [false; 2]);
    let given = asks(&folder, &question).expect("it is known");
    assert_eq!(is_gathered(&sight), [true; 2]);
    assert_eq!(text(&given, "program"), "show.fuga");
    assert!(
        nodes(&given)
            .iter()
            .any(|of| text(of, "text") == "(slow n 4000)")
    );
    // A client of MCP sees the same show, and cannot send it anything.
    let mut server = Server::default().beside(Some(folder.clone()));
    let seen = called(
        &mut server,
        "nodes",
        Json::object([("window", Json::Bool(true))]),
    );
    assert_eq!(text(&seen.expect("it is known"), "program"), "show.fuga");
    let sends = Json::object([("lines", Json::list(["x 1"], Json::from))]);
    assert!(
        called(&mut server, "send", sends)
            .unwrap_err()
            .contains("no program plays")
    );
    is_closed_to_others(&folder);
    window.ends();
    assert!(
        asks(&folder, &question)
            .unwrap_err()
            .contains("no program performs")
    );
    drop(offer);
    assert!(asks(&folder, &question).unwrap_err().contains("no window"));
    assert_eq!(std::fs::read_dir(&folder).expect("a folder").count(), 0);
    let _ = std::fs::remove_dir_all(&folder);
}

/// A window in which nothing performs hides no other one, what one has left behind that broke down is taken away, and who says
/// nothing holds up nobody.
#[test]
fn of_several_windows_one_that_performs_is_seen() {
    let folder = folder("several");
    let mut window = Window::of(TEXT);
    let _first = Offer::of(Arc::clone(&window.sight), &folder).expect("an offer");
    let idle = Offer::of(Arc::new(Sight::default()), &folder).expect("an offer");
    // Nobody listens there any more.
    let left = std::net::TcpListener::bind(("127.0.0.1", 0)).expect("an address");
    let port = left.local_addr().expect("an address").port();
    drop(left);
    let file = folder.join("1-1.json");
    let says = format!(r#"{{"port": {port}, "word": "a", "answers": "b"}}"#);
    std::fs::write(&file, says).expect("a file");
    // It is asked first, however finely the disk tells times apart.
    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(60);
    let opened = std::fs::File::options().append(true).open(&file);
    opened
        .and_then(|of| of.set_modified(later))
        .expect("a time");
    let ports = std::fs::read_dir(&folder).expect("a folder").map(|of| {
        let text = std::fs::read_to_string(of.expect("a file").path()).expect("a text");
        let says = Json::read(&text).expect("JSON");
        says.get("port").and_then(Json::int).expect("a port") as u16
    });
    let ports: Vec<u16> = ports.filter(|of| *of != port).collect();
    let silent = ports.iter().flat_map(|port| [*port; 5]);
    let silent: Vec<_> = silent
        .map(|port| std::net::TcpStream::connect(("127.0.0.1", port)))
        .collect();
    let given = asks(&folder, &Question::default()).expect("it is known");
    assert_eq!(text(&given, "program"), "show.fuga");
    assert!(!file.exists());
    drop((silent, idle));
    window.ends();
    let _ = std::fs::remove_dir_all(&folder);
}

/// One that listens in the place of a window but does not know what it answers with is not believed.
#[test]
fn an_answer_without_the_word_is_not_believed() {
    use std::io::Write;
    let folder = folder("impostor");
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).expect("an address");
    let port = listener.local_addr().expect("an address").port();
    std::fs::create_dir_all(&folder).expect("a folder");
    let says = format!(r#"{{"port": {port}, "word": "a", "answers": "b"}}"#);
    std::fs::write(folder.join("1-1.json"), says).expect("a file");
    let answers = std::thread::spawn(move || {
        for word in ["c", "b"] {
            let (mut stream, _) = listener.accept().expect("a question");
            writeln!(stream, r#"{{"word": "{word}", "data": 1}}"#).expect("an answer");
            // It is read before the address is given back.
            let _ = std::io::copy(&mut stream, &mut std::io::sink());
        }
    });
    let given = [(); 2].map(|()| asks(&folder, &Question::default()));
    assert!(given[0].as_ref().unwrap_err().contains("does not answer"));
    assert_eq!(given[1], Ok(Json::Int(1)));
    answers.join().expect("it ends");
    let _ = std::fs::remove_dir_all(&folder);
}

/// Without the word nobody gets an answer, and nobody else can read it.
fn is_closed_to_others(folder: &Path) {
    use std::io::{Read, Write};
    let mut files = std::fs::read_dir(folder).expect("a folder");
    let file = files.next().expect("a file").expect("a file").path();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = |of: &Path| {
            std::fs::metadata(of)
                .expect("it is there")
                .permissions()
                .mode()
        };
        assert_eq!([mode(&file) & 0o077, mode(folder) & 0o077], [0; 2]);
    }
    let says = Json::read(&std::fs::read_to_string(&file).expect("a text")).expect("JSON");
    let port = says.get("port").and_then(Json::int).expect("a port") as u16;
    let word = says.get("word").and_then(Json::text).expect("a word");
    assert_eq!(word.len(), 32);
    let wrong = format!(r#"{{"word": "{}"}}"#, "0".repeat(32));
    let half = format!(r#"{{"word": "{}"}}"#, &word[..16]);
    for line in [
        &wrong[..],
        &half,
        "{}",
        "GET / HTTP/1.1",
        "",
        "[",
        &"x".repeat(9000),
    ] {
        let mut stream = std::net::TcpStream::connect(("127.0.0.1", port)).expect("it listens");
        let _ = writeln!(stream, "{line}");
        let mut answer = Vec::new();
        let _ = stream.read_to_end(&mut answer);
        assert!(answer.is_empty(), "{line}: {answer:?}");
    }
}

/// What the graph shows all the time stays on when a question is over, and by which order one asks can be said and read.
#[test]
fn who_shows_it_all_the_time_goes_on() {
    let sight = Sight::default();
    assert!(
        sight
            .asked(&Question::default())
            .unwrap_err()
            .contains("no program")
    );
    sight.shows(false, true);
    assert!(sight.costs().load(Ordering::Relaxed));
    for by in By::NAMES {
        let by = By::read(by).expect("an order");
        let question = Question {
            by,
            line: Some(3),
            ..Question::default()
        };
        assert_eq!(Question::read(&question.json()), Ok(question));
    }
}
