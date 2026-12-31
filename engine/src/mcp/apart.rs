//! The server that has every program computed in a process of its own. What a program takes, such as all
//! time or all memory, it takes from its own call and not from the server or from what plays beside it.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration;

use super::Server;
use super::request::Request;

/// The longest line that a process may answer: eight of the largest pictures and their data fit.
const LONGEST: u64 = 64 << 20;

/// A [`Server`] whose tools run in other processes: each `run` in a new one, and what plays in one that
/// lives on.
#[derive(Debug)]
pub struct Apart {
    /// It answers what needs no program.
    server: Server,
    command: Command,
    patience: Duration,
    /// Where a program plays, or has played.
    player: Option<Process>,
}

impl Apart {
    /// The server answers what needs no program; it computes none. The command starts a process that does with each line on its standard input what
    /// [`Server::answer`] does, and that ends with this input, also amid a tick. One that has not
    /// answered when the patience is over is ended.
    pub fn new(server: Server, command: Command, patience: Duration) -> Apart {
        Apart {
            server,
            command,
            patience,
            player: None,
        }
    }

    /// The answer to one line of the client, as [`Server::answer`] gives it.
    pub fn answer(&mut self, line: &str) -> Option<String> {
        let request = match Request::read(line) {
            Ok(request) => request,
            Err(answer) => return answer,
        };
        let answer = match request.tool() {
            Some("run") => self.run(line),
            Some("play") => self.play(line),
            Some("swap" | "send" | "look" | "nodes" | "stop") if self.player.is_some() => {
                self.play(line)
            }
            _ => return Some(self.server.answered(&request)),
        };
        Some(answer.unwrap_or_else(|problem| request.given(&self.server, Err(problem))))
    }

    fn run(&mut self, line: &str) -> Result<String, String> {
        Process::begin(&mut self.command)?.answer(line, self.patience)
    }

    /// Asks the process where a program plays, or a new one where there is none.
    fn play(&mut self, line: &str) -> Result<String, String> {
        let mut player = match self.player.take() {
            Some(player) => player,
            None => Process::begin(&mut self.command)?,
        };
        let answer = player.answer(line, self.patience);
        let answer = answer.map_err(|problem| format!("{problem}; no program plays any more"))?;
        self.player = Some(player);
        Ok(answer)
    }
}

#[derive(Debug)]
struct Process {
    child: Child,
    asks: ChildStdin,
    answers: Receiver<io::Result<Vec<u8>>>,
}

impl Process {
    fn begin(command: &mut Command) -> Result<Process, String> {
        // What it says on standard error goes where that of the server goes.
        let command = command.stdin(Stdio::piped()).stdout(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // CREATE_NO_WINDOW: a server without a console would open one for each process.
            command.creation_flags(0x0800_0000);
        }
        let child = command.spawn();
        let mut child = child.map_err(|e| format!("the engine did not start: {e}"))?;
        let asks = child.stdin.take().expect("it is piped");
        let out = child.stdout.take().expect("it is piped");
        let (send, answers) = channel();
        std::thread::spawn(move || {
            let mut out = BufReader::new(out);
            loop {
                let line = line_of(&mut out, LONGEST);
                let is_last = !line.as_ref().is_ok_and(|line| line.ends_with(b"\n"));
                if send.send(line).is_err() || is_last {
                    return;
                }
            }
        });
        Ok(Process {
            child,
            asks,
            answers,
        })
    }

    /// Its answer to this line; the error says why there is none, and that it is of no more use.
    fn answer(&mut self, line: &str, patience: Duration) -> Result<String, String> {
        // Where it has ended, no answer comes either.
        let _ = writeln!(self.asks, "{}", line.trim_end());
        let answer = read(self.answers.recv_timeout(patience), patience);
        answer.unwrap_or_else(|| {
            Err(match self.child.wait() {
                Ok(status) => format!("the engine broke down ({status}), maybe for want of memory"),
                Err(e) => format!("the engine broke down: {e}"),
            })
        })
    }
}

/// What a line of a process says, or why there is none; nothing where the process has ended.
fn read(
    line: Result<io::Result<Vec<u8>>, RecvTimeoutError>,
    patience: Duration,
) -> Option<Result<String, String>> {
    match line {
        Ok(Ok(mut line)) if line.ends_with(b"\n") => {
            line.pop();
            let line = String::from_utf8(line);
            Some(line.map_err(|e| format!("the engine answered no text: {e}")))
        }
        Ok(Ok(line)) if !line.is_empty() => Some(Err(
            "the answer is too long: ask for fewer ticks or pictures".to_string(),
        )),
        Err(RecvTimeoutError::Timeout) => Some(Err(format!(
            "no answer within {} seconds: try fewer ticks or a smaller program",
            patience.as_secs_f64()
        ))),
        _ => None,
    }
}

/// It ends, whatever it is at.
impl Drop for Process {
    fn drop(&mut self) {
        // It may have ended already.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The next line with its end; without one where the input ends, or where the line is longer.
fn line_of(input: &mut impl BufRead, longest: u64) -> io::Result<Vec<u8>> {
    let mut line = Vec::new();
    input.take(longest).read_until(b'\n', &mut line)?;
    Ok(line)
}

#[cfg(test)]
mod tests {
    use super::{Duration, RecvTimeoutError, line_of, read};

    #[test]
    fn a_line_has_a_longest_length() {
        let mut input = &b"abc\nabcd\nab"[..];
        let lines = [(); 5].map(|()| line_of(&mut input, 4).unwrap());
        assert_eq!(lines, [&b"abc\n"[..], b"abcd", b"\n", b"ab", b""]);
    }

    #[test]
    fn a_line_is_an_answer_only_as_a_whole() {
        let said = |line: &[u8]| read(Ok(Ok(line.to_vec())), Duration::ZERO);
        assert_eq!(said(b"abc\n"), Some(Ok("abc".to_string())));
        assert!(said(b"\xff\n").unwrap().is_err());
        assert!(said(b"abc").unwrap().unwrap_err().contains("too long"));
        assert_eq!(said(b""), None);
        let late = read(Err(RecvTimeoutError::Timeout), Duration::from_secs(3));
        assert!(late.unwrap().unwrap_err().contains("within 3 seconds"));
        assert_eq!(
            read(Err(RecvTimeoutError::Disconnected), Duration::ZERO),
            None
        );
    }
}
