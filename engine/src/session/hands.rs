//! Threads that compute islands beside the one that plays, so that a computer with several processors uses them (ISLAND-04).
//! They stay from tick to tick: a thread keeps the memory of its long rows for the next tick ([`crate::row`]).

use std::sync::mpsc::{Sender, channel};
use std::thread::{Builder, Scope};

/// What one of them is to do.
type Work<'s> = Box<dyn FnOnce() + Send + 's>;

/// How much memory it has at most for the calls within calls of a program: as much as the first thread of a program on Linux.
const FOR_CALLS: usize = 8 << 20;

/// Those of a run. Each comes once it is needed, and all go with this.
pub(super) struct Hands<'s, 'e> {
    scope: &'s Scope<'s, 'e>,
    all: Vec<Sender<Work<'s>>>,
}

impl<'s, 'e> Hands<'s, 'e> {
    pub(super) fn new(scope: &'s Scope<'s, 'e>) -> Self {
        let all = Vec::new();
        Hands { scope, all }
    }

    /// Lets the one of this number do this, or does it here where the computer gives no thread for it.
    pub(super) fn does(&mut self, number: usize, work: Work<'s>) {
        while self.all.len() <= number && self.has_another() {}
        let not_done = match self.all.get(number) {
            Some(hand) => hand.send(work).err().map(|of| of.0),
            None => Some(work),
        };
        if let Some(work) = not_done {
            work();
        }
    }

    /// Whether the computer has given one more.
    fn has_another(&mut self) -> bool {
        let (hand, todo) = channel::<Work<'s>>();
        let does_all = move || todo.into_iter().for_each(|work| work());
        let thread = (Builder::new().stack_size(FOR_CALLS)).spawn_scoped(self.scope, does_all);
        let is_there = thread.is_ok();
        if is_there {
            self.all.push(hand);
        }
        is_there
    }
}

#[test]
fn each_does_what_it_is_given_in_its_order() {
    let (says, said) = channel();
    std::thread::scope(|scope| {
        let mut hands = Hands::new(scope);
        for (number, what) in [(1, 'a'), (0, 'b'), (1, 'c'), (1, 'd')] {
            let says = says.clone();
            let work = move || {
                says.send((number, std::thread::current().id(), what))
                    .unwrap()
            };
            hands.does(number, Box::new(work));
        }
    });
    drop(says);
    let mut all: Vec<_> = said.into_iter().collect();
    // Each number is one thread, and that is another one than this.
    all.sort_by_key(|&(number, ..)| number);
    let whats: String = all.iter().map(|&(.., what)| what).collect();
    assert_eq!(whats, "bacd");
    assert!(all[1..].iter().all(|of| of.1 == all[1].1) && all[0].1 != all[1].1);
    let here = std::thread::current().id();
    assert!(all.iter().all(|&(_, thread, _)| thread != here));
}
