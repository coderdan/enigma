//! Exhaustive search with known rings, reflector, plugboard and crib offset.
use crate::enigma::{Machine, Plugboard, Reflector};
use std::time::{Duration, Instant};

pub const CANDIDATES: usize = 60 * 26 * 26 * 26;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Candidate {
    pub order: [usize; 3],
    pub positions: [u8; 3],
}

pub struct Search<'a> {
    pub ciphertext: &'a [u8],
    pub crib: &'a [u8],
    pub offset: usize,
    pub rings: [u8; 3],
    pub reflector: Reflector,
    pub plugs: Plugboard,
    pub threads: usize,
}

pub struct SearchResult {
    pub matches: Vec<Candidate>,
    pub tested: usize,
    pub elapsed: Duration,
    pub threads: usize,
}

pub fn crack(search: &Search<'_>) -> Result<SearchResult, String> {
    if !(1..=60).contains(&search.threads) {
        return Err("Choose between 1 and 60 threads.".into());
    }
    if search.crib.is_empty()
        || search
            .offset
            .checked_add(search.crib.len())
            .is_none_or(|end| end > search.ciphertext.len())
    {
        return Err(
            "The crib must be nonempty and fit within the ciphertext at the given offset.".into(),
        );
    }
    if search
        .ciphertext
        .iter()
        .chain(search.crib)
        .chain(&search.rings)
        .any(|&b| b >= 26)
    {
        return Err("Letters and ring settings must be in 0..26.".into());
    }
    let target = &search.ciphertext[search.offset..search.offset + search.crib.len()];
    if search.crib.iter().zip(target).any(|(p, c)| p == c) {
        return Err("Impossible crib placement: Enigma cannot encrypt a letter as itself.".into());
    }
    let start = Instant::now();
    let mut orders = Vec::with_capacity(60);
    for a in 0..5 {
        for b in 0..5 {
            for c in 0..5 {
                if a != b && a != c && b != c {
                    orders.push([a, b, c]);
                }
            }
        }
    }
    let mut matches = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..search.threads)
            .map(|worker| {
                let orders = &orders;
                scope.spawn(move || {
                    let mut matches = Vec::new();
                    for &order in orders.iter().skip(worker).step_by(search.threads) {
                        let mut machine = Machine::new(
                            order,
                            [0; 3],
                            search.rings,
                            search.reflector,
                            search.plugs.clone(),
                        )
                        .expect("validated settings");
                        for n in 0..26_usize.pow(3) {
                            let positions =
                                [(n / 676) as u8, ((n / 26) % 26) as u8, (n % 26) as u8];
                            machine.reset(positions);
                            for _ in 0..search.offset {
                                machine.step();
                            }
                            if search
                                .crib
                                .iter()
                                .zip(target)
                                .all(|(&p, &c)| machine.encipher(p) == c)
                            {
                                matches.push(Candidate { order, positions });
                            }
                        }
                    }
                    matches
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().expect("search worker panicked"))
            .collect::<Vec<_>>()
    });
    matches.sort();
    Ok(SearchResult {
        matches,
        tested: CANDIDATES,
        elapsed: start.elapsed(),
        threads: search.threads,
    })
}
