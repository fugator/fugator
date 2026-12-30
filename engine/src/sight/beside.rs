//! How a program that performs in one process, such as the window, is seen from another one on the same computer, such as
//! the server for an assistant. Nothing can be changed this way: who asks gets what the expressions give and cost, and that
//! is all there is.
//!
//! The one process listens on an address that only this computer reaches, and writes down which one that is, with a word
//! that nobody can guess, in a file that only its user can read. Who does not know the word gets no answer. With the answer
//! comes a second word from that file, so that one is not believed that comes from another program behind the same address.

use std::collections::hash_map::RandomState;
use std::fs::{self, OpenOptions};
use std::hash::BuildHasher;
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant, SystemTime};

use super::{Question, Sight};
use crate::json::Json;

/// How long a question is at most, and an answer.
const QUESTION: usize = 4096;
const ANSWER: usize = 16 << 20;

/// How long it takes at most to reach the other process, to hear its question, and to hear its answer. Windows tries for two
/// seconds to reach an address at which nobody listens.
const REACHES: Duration = Duration::from_secs(3);
const HEARS: Duration = Duration::from_secs(1);
const ANSWERS: Duration = Duration::from_secs(15);

/// How many can ask at the same time.
const MANY: usize = 16;

/// The words of a window: who asks says the one, and who answers the other.
#[derive(Clone)]
struct Words {
    asks: String,
    answers: String,
}

/// As long as it is there, other processes of this user see the program.
#[derive(Debug)]
pub struct Offer {
    file: PathBuf,
    at: SocketAddr,
    is_over: Arc<AtomicBool>,
}

impl Offer {
    /// Other processes that look into this folder see from now on what there is to see here.
    pub fn of(sight: Arc<Sight>, folder: &Path) -> io::Result<Offer> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let at = listener.local_addr()?;
        let words = Words {
            asks: word(),
            answers: word(),
        };
        let file = folder.join(format!("{}-{}.json", std::process::id(), at.port()));
        let says = Json::object([
            ("port", Json::Int(i64::from(at.port()))),
            ("word", words.asks.as_str().into()),
            ("answers", words.answers.as_str().into()),
        ]);
        only_for_its_user(folder, &file, &says.to_string())?;
        let is_over = Arc::new(AtomicBool::new(false));
        let ends = Arc::clone(&is_over);
        std::thread::spawn(move || {
            let many = Arc::new(AtomicUsize::new(0));
            for stream in listener.incoming() {
                if ends.load(Ordering::Relaxed) {
                    return;
                }
                match stream {
                    Ok(stream) if many.load(Ordering::Relaxed) < MANY => {
                        let one = OneMore::of(&many);
                        let (words, sight) = (words.clone(), Arc::clone(&sight));
                        // Each by itself, so that who says nothing holds up nobody.
                        let begun = std::thread::Builder::new().spawn(move || {
                            let _one = one;
                            // Who asks may be gone before it is answered.
                            let _ = answers(stream, &words, &sight);
                        });
                        drop(begun);
                    }
                    Ok(_) => {}
                    Err(_) => std::thread::sleep(Duration::from_millis(100)),
                }
            }
        });
        Ok(Offer { file, at, is_over })
    }
}

/// One more who asks, as long as this is there.
struct OneMore(Arc<AtomicUsize>);

impl OneMore {
    fn of(many: &Arc<AtomicUsize>) -> OneMore {
        many.fetch_add(1, Ordering::Relaxed);
        OneMore(Arc::clone(many))
    }
}

impl Drop for OneMore {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

/// Nobody sees it any more.
impl Drop for Offer {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.file);
        self.is_over.store(true, Ordering::Relaxed);
        // The thread waits for the next one who asks.
        let _ = TcpStream::connect_timeout(&self.at, REACHES);
    }
}

/// Answers one question.
fn answers(mut stream: TcpStream, words: &Words, sight: &Sight) -> io::Result<()> {
    let Some(line) = line(&mut stream, QUESTION, HEARS)? else {
        return Ok(());
    };
    let asked = Json::read(&line).filter(|of| {
        let said = of.get("word").and_then(Json::text);
        said.is_some_and(|said| is_the_same(said, &words.asks))
    });
    let Some(asked) = asked else {
        return Ok(());
    };
    let answer = Question::read(&asked).and_then(|question| sight.asked(&question));
    let answer = match answer {
        Ok(data) => ("data", data),
        Err(problem) => ("problem", Json::Text(problem)),
    };
    let word = ("word", words.answers.as_str().into());
    let answer = Json::object([word, answer]);
    stream.set_write_timeout(Some(HEARS))?;
    writeln!(stream, "{answer}")
}

/// What is to be seen of the program that a window in this folder shows, of several the one that began last of those in which
/// one performs.
pub fn asks(folder: &Path, question: &Question) -> Result<Json, String> {
    let none =
        || "no window shows a program on this computer: open it with fugator-window".to_string();
    let mut files: Vec<(SystemTime, PathBuf)> = Vec::new();
    for entry in fs::read_dir(folder).map_err(|_| none())?.flatten() {
        let begun = entry.metadata().and_then(|of| of.modified());
        if entry.path().extension().is_some_and(|of| of == "json") {
            files.push((begun.unwrap_or(SystemTime::UNIX_EPOCH), entry.path()));
        }
    }
    files.sort_unstable();
    // Why a window says nothing, and what stands for one that does not even say that.
    let (mut problem, mut other) = (None, None);
    for (_, file) in files.iter().rev() {
        match asks_one(file, question) {
            Ok(Ok(data)) => return Ok(data),
            Ok(Err(says)) => {
                problem.get_or_insert(says);
            }
            // One that broke down has left it behind, and nobody listens there any more.
            Err(of) if of.kind() == io::ErrorKind::ConnectionRefused => {
                let _ = fs::remove_file(file);
            }
            // One that has just been closed.
            Err(of) if of.kind() == io::ErrorKind::NotFound => {}
            Err(_) => {
                other = Some("a window is there, but it does not answer".to_string());
            }
        }
    }
    Err(problem.or(other).unwrap_or_else(none))
}

/// Asks the window of this file: what it says, or its reason not to.
fn asks_one(file: &Path, question: &Question) -> io::Result<Result<Json, String>> {
    let is_none = || io::Error::from(io::ErrorKind::InvalidData);
    let says = Json::read(&fs::read_to_string(file)?).ok_or_else(is_none)?;
    let port = says.get("port").and_then(Json::int);
    let port = port.and_then(|port| u16::try_from(port).ok());
    let at = SocketAddr::from((Ipv4Addr::LOCALHOST, port.ok_or_else(is_none)?));
    let word = |name: &str| says.get(name).and_then(Json::text).ok_or_else(is_none);
    let mut stream = TcpStream::connect_timeout(&at, REACHES)?;
    stream.set_write_timeout(Some(HEARS))?;
    let Json::Object(mut asked) = question.json() else {
        return Err(is_none());
    };
    asked.push(("word".to_string(), word("word")?.into()));
    writeln!(stream, "{}", Json::Object(asked))?;
    let answer = line(&mut stream, ANSWER, ANSWERS)?;
    let answer = answer.and_then(|line| Json::read(&line));
    let answer = answer.ok_or_else(is_none)?;
    let said = answer.get("word").and_then(Json::text).unwrap_or_default();
    if !is_the_same(said, word("answers")?) {
        return Err(is_none());
    }
    match (answer.get("data"), answer.get("problem")) {
        (Some(data), _) => Ok(Ok(data.clone())),
        (_, Some(Json::Text(problem))) => Ok(Err(problem.clone())),
        _ => Err(is_none()),
    }
}

/// The next line, without its end; none where it is too long, or none comes in this time.
fn line(stream: &mut TcpStream, longest: usize, patience: Duration) -> io::Result<Option<String>> {
    let until = Instant::now() + patience;
    let mut line = Vec::new();
    let mut piece = [0; 4096];
    loop {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(None);
        }
        stream.set_read_timeout(Some(left))?;
        let count = stream.read(&mut piece)?;
        line.extend_from_slice(&piece[..count]);
        if let Some(end) = line.iter().position(|of| *of == b'\n') {
            line.truncate(end);
            return Ok(String::from_utf8(line).ok());
        }
        if count == 0 || line.len() > longest {
            return Ok(None);
        }
    }
}

/// A word that nobody can guess: what the system gives a map as its secret, mixed.
fn word() -> String {
    let secret = RandomState::new();
    let part = |k: u64| format!("{:016x}", secret.hash_one(k));
    part(1) + &part(2)
}

/// Whether both are the same, in a time that does not say how much of them is.
fn is_the_same(a: &str, b: &str) -> bool {
    let differs = a
        .bytes()
        .zip(b.bytes())
        .fold(0, |all, (a, b)| all | (a ^ b));
    a.len() == b.len() && differs == 0
}

/// Writes a new file that nobody but its user can read, where the system knows such a thing.
fn only_for_its_user(folder: &Path, file: &Path, text: &str) -> io::Result<()> {
    let mut opens = OpenOptions::new();
    opens.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(folder)?;
        opens.mode(0o600);
    }
    #[cfg(not(unix))]
    fs::create_dir_all(folder)?;
    // One that a process of this number left behind is of no use any more.
    let _ = fs::remove_file(file);
    opens.open(file)?.write_all(text.as_bytes())
}

/// Where the windows of this user write down how to reach them; none where this computer has no place for it.
pub fn windows() -> Option<PathBuf> {
    let home = std::env::home_dir;
    let folder = |name: &str| {
        let of = std::env::var_os(name).map(PathBuf::from);
        // One that is empty or relative counts as none.
        of.filter(|of| of.is_absolute())
    };
    let own = if cfg!(windows) {
        folder("LOCALAPPDATA")
    } else if cfg!(target_os = "macos") {
        home().map(|of| of.join("Library/Application Support"))
    } else {
        folder("XDG_RUNTIME_DIR").or_else(|| Some(home()?.join(".cache")))
    };
    own.map(|of| of.join("fugator").join("windows"))
}
