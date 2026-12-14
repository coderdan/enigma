//! Enigma I, with rotors ordered left to right as seen by the operator.

const WIRINGS: [&[u8; 26]; 5] = [
    b"EKMFLGDQVZNTOWYHXUSPAIBRCJ",
    b"AJDKSIRUXBLHWTMCQGZNPYFVOE",
    b"BDFHJLCPRTXVZNYEIWGAKMUSQO",
    b"ESOVPZJAYQUIRHXLNFTGKDCMWB",
    b"VZBRGITYUPSDNHLXAWMJQOFECK",
];
const NOTCHES: [u8; 5] = [16, 4, 21, 9, 25];
pub const ROTOR_NAMES: [&str; 5] = ["I", "II", "III", "IV", "V"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reflector {
    B,
    C,
}

impl Reflector {
    fn wiring(self) -> [u8; 26] {
        let bytes = match self {
            Self::B => b"YRUHQSLDPXNGOKMIEBFZCWVJAT",
            Self::C => b"FVPJIAOYEDRZXWGCTKUQSBNMHL",
        };
        bytes.map(|b| b - b'A')
    }
}

#[derive(Clone, Debug)]
pub struct Plugboard([u8; 26]);

impl Default for Plugboard {
    fn default() -> Self {
        Self(std::array::from_fn(|i| i as u8))
    }
}

impl Plugboard {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut board = Self::default();
        let mut used = [false; 26];
        let pairs: Vec<_> = text.split_whitespace().collect();
        if pairs.len() > 10 {
            return Err("Use at most 10 plugboard pairs.".into());
        }
        for pair in pairs {
            let p = pair.to_ascii_uppercase();
            let p = p.as_bytes();
            if p.len() != 2 || !p.iter().all(u8::is_ascii_uppercase) {
                return Err("Each plugboard pair must have two letters, for example AV BS.".into());
            }
            let (a, b) = ((p[0] - b'A') as usize, (p[1] - b'A') as usize);
            if a == b || used[a] || used[b] {
                return Err(
                    "Plugboard letters must be distinct and appear in only one pair.".into(),
                );
            }
            used[a] = true;
            used[b] = true;
            board.0[a] = b as u8;
            board.0[b] = a as u8;
        }
        Ok(board)
    }
}

pub fn letters(text: &str) -> Result<Vec<u8>, String> {
    let mut result = Vec::new();
    for b in text.bytes() {
        if b.is_ascii_alphabetic() {
            result.push(b.to_ascii_uppercase() - b'A');
        } else if !b.is_ascii_whitespace() {
            return Err(
                "Use only ASCII letters A-Z and whitespace; spell out numbers and punctuation."
                    .into(),
            );
        }
    }
    if result.is_empty() {
        return Err("Enter at least one letter.".into());
    }
    Ok(result)
}

pub fn triplet(text: &str) -> Result<[u8; 3], String> {
    let s = text.to_ascii_uppercase();
    if s.len() != 3 || !s.bytes().all(|b| b.is_ascii_uppercase()) {
        return Err("Positions and rings must be exactly three letters, such as AAA.".into());
    }
    Ok([
        s.as_bytes()[0] - b'A',
        s.as_bytes()[1] - b'A',
        s.as_bytes()[2] - b'A',
    ])
}

pub fn display_letters(letters: &[u8]) -> String {
    letters.iter().map(|b| (b'A' + b) as char).collect()
}

pub fn rotor_order(text: &str) -> Result<[usize; 3], String> {
    let values: Vec<_> = text.split('-').collect();
    if values.len() != 3 {
        return Err("Use three distinct rotors, left to right, for example I-II-III.".into());
    }
    let mut order = [0; 3];
    for (i, value) in values.iter().enumerate() {
        order[i] = ROTOR_NAMES
            .iter()
            .position(|r| r.eq_ignore_ascii_case(value))
            .ok_or_else(|| format!("Unknown rotor {value}; choose I, II, III, IV or V."))?;
    }
    if order[0] == order[1] || order[0] == order[2] || order[1] == order[2] {
        return Err("Each rotor can appear only once.".into());
    }
    Ok(order)
}

pub fn display_order(order: [usize; 3]) -> String {
    order.map(|i| ROTOR_NAMES[i]).join("-")
}

#[derive(Clone)]
pub struct Machine {
    forward: [[u8; 26]; 3],
    reverse: [[u8; 26]; 3],
    notches: [u8; 3],
    positions: [u8; 3],
    rings: [u8; 3],
    reflector: [u8; 26],
    plugs: Plugboard,
}

impl Machine {
    pub fn new(
        order: [usize; 3],
        positions: [u8; 3],
        rings: [u8; 3],
        reflector: Reflector,
        plugs: Plugboard,
    ) -> Result<Self, String> {
        if order.iter().any(|&i| i >= 5)
            || order[0] == order[1]
            || order[0] == order[2]
            || order[1] == order[2]
        {
            return Err("Choose three distinct rotors from I-V.".into());
        }
        if positions.iter().chain(rings.iter()).any(|&v| v >= 26) {
            return Err("Positions and rings must be in 0..26.".into());
        }
        let forward = order.map(|i| WIRINGS[i].map(|b| b - b'A'));
        let reverse = forward.map(|w| {
            let mut inverse = [0; 26];
            for (i, &b) in w.iter().enumerate() {
                inverse[b as usize] = i as u8;
            }
            inverse
        });
        Ok(Self {
            forward,
            reverse,
            notches: order.map(|i| NOTCHES[i]),
            positions,
            rings,
            reflector: reflector.wiring(),
            plugs,
        })
    }

    pub fn positions(&self) -> [u8; 3] {
        self.positions
    }

    pub(crate) fn reset(&mut self, positions: [u8; 3]) {
        self.positions = positions;
    }

    pub fn step(&mut self) {
        // Notches are attached to the alphabet rings: compare window letters,
        // without subtracting the ring setting. Step before the signal passes.
        let middle = self.positions[1] == self.notches[1];
        let right = self.positions[2] == self.notches[2];
        if middle {
            self.positions[0] = (self.positions[0] + 1) % 26;
        }
        if middle || right {
            self.positions[1] = (self.positions[1] + 1) % 26;
        }
        self.positions[2] = (self.positions[2] + 1) % 26;
    }

    #[inline]
    fn through(wiring: &[u8; 26], input: u8, position: u8, ring: u8) -> u8 {
        let offset = (position + 26 - ring) % 26;
        let wired = wiring[((input + offset) % 26) as usize];
        (wired + 26 - offset) % 26
    }

    /// Encipher one letter represented by an integer from 0 to 25.
    /// Panics if the input is outside this range.
    #[inline]
    pub fn encipher(&mut self, input: u8) -> u8 {
        assert!(input < 26, "letter must be in 0..26");
        self.step();
        let mut x = self.plugs.0[input as usize];
        for i in (0..3).rev() {
            x = Self::through(&self.forward[i], x, self.positions[i], self.rings[i]);
        }
        x = self.reflector[x as usize];
        for i in 0..3 {
            x = Self::through(&self.reverse[i], x, self.positions[i], self.rings[i]);
        }
        self.plugs.0[x as usize]
    }

    pub fn process(&mut self, text: &[u8]) -> Vec<u8> {
        text.iter().map(|&b| self.encipher(b)).collect()
    }
}
