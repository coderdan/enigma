use enigma_demo::crack::{CANDIDATES, Search, crack};
use enigma_demo::enigma::*;

fn configured(order: &str, positions: &str, rings: &str, plugs: &str) -> Machine {
    Machine::new(
        rotor_order(order).unwrap(),
        triplet(positions).unwrap(),
        triplet(rings).unwrap(),
        Reflector::B,
        Plugboard::parse(plugs).unwrap(),
    )
    .unwrap()
}

#[test]
fn published_vectors() {
    // Independent examples and source links are in docs/research.md.
    for (plain, cipher) in [("AAAAA", "BDZGO"), ("HELLOWORLD", "ILBDAAMTAZ")] {
        assert_eq!(
            display_letters(
                &configured("I-II-III", "AAA", "AAA", "").process(&letters(plain).unwrap())
            ),
            cipher
        );
    }
    let mut m = configured("II-IV-V", "WXC", "BUL", "AV BS CG DL FU HZ IN KM OW RX");
    let start = display_letters(&m.process(&letters("KCH").unwrap()));
    let mut m = configured("II-IV-V", &start, "BUL", "AV BS CG DL FU HZ IN KM OW RX");
    assert_eq!(
        display_letters(&m.process(&letters("EDPUDNRGYSZRCXNUYTPO").unwrap())),
        "AUFKLXABTEILUNGXVONX"
    );
}

#[test]
fn double_step_uses_window_letters_even_with_nondefault_rings() {
    for rings in ["AAA", "BUL"] {
        let mut m = configured("III-II-I", "KDO", rings, "");
        for expected in ["KDP", "KDQ", "KER", "LFS", "LFT", "LFU"] {
            m.step();
            assert_eq!(display_letters(&m.positions()), expected);
        }
    }
}

#[test]
fn reciprocal_and_no_self_encryption_across_turnovers() {
    let text: Vec<u8> = (0..4096).map(|i| (i % 26) as u8).collect();
    for reflector in [Reflector::B, Reflector::C] {
        for order in [[0, 1, 2], [4, 3, 1], [2, 0, 4]] {
            let m = Machine::new(
                order,
                [25, 3, 20],
                [12, 2, 19],
                reflector,
                Plugboard::parse("AB CD EF GH IJ KL MN OP QR ST").unwrap(),
            )
            .unwrap();
            let cipher = m.clone().process(&text);
            assert!(text.iter().zip(&cipher).all(|(a, b)| a != b));
            assert_eq!(m.clone().process(&cipher), text);
        }
    }
}

#[test]
fn invalid_inputs_are_rejected() {
    for input in ["", "123", "café", "hello!"] {
        assert!(letters(input).is_err());
    }
    assert_eq!(
        letters("Hello world\n").unwrap(),
        letters("HELLOWORLD").unwrap()
    );
    for input in [
        "AA",
        "AB AC",
        "ABC",
        "12",
        "AB CD EF GH IJ KL MN OP QR ST UV",
    ] {
        assert!(Plugboard::parse(input).is_err());
    }
    for input in ["I-I-II", "VI-II-III", "I-II"] {
        assert!(rotor_order(input).is_err());
    }
    for input in ["AA", "AAAA", "A A", "ÄA"] {
        assert!(triplet(input).is_err());
    }
    assert!(
        Machine::new(
            [0, 1, 5],
            [0; 3],
            [0; 3],
            Reflector::B,
            Plugboard::default()
        )
        .is_err()
    );
}

#[test]
fn exhaustive_search_recovers_nondefault_settings_at_offset() {
    let plain = letters("ANFANG WETTERBERICHT FUER MORGEN SONNIG").unwrap();
    let crib = letters("WETTERBERICHT").unwrap();
    let cipher =
        configured("V-II-IV", "MCK", "BUL", "AV BS CG DL FU HZ IN KM OW RX").process(&plain);
    let mut search = Search {
        ciphertext: &cipher,
        crib: &crib,
        offset: 6,
        rings: triplet("BUL").unwrap(),
        reflector: Reflector::B,
        plugs: Plugboard::parse("AV BS CG DL FU HZ IN KM OW RX").unwrap(),
        threads: 1,
    };
    let serial = crack(&search).unwrap();
    search.threads = 4;
    let parallel = crack(&search).unwrap();
    assert_eq!(serial.tested, CANDIDATES);
    assert_eq!(parallel.tested, CANDIDATES);
    assert_eq!(serial.matches, parallel.matches);
    assert_eq!(serial.matches.len(), 1);
    assert_eq!(serial.matches[0].order, rotor_order("V-II-IV").unwrap());
    assert_eq!(serial.matches[0].positions, triplet("MCK").unwrap());
    search.offset = usize::MAX;
    assert!(crack(&search).is_err());
    search.offset = 0;
    search.threads = 0;
    assert!(crack(&search).is_err());
    search.threads = 1;
    search.crib = &cipher[..1];
    assert!(crack(&search).is_err());
}

#[test]
fn search_reports_ambiguity_and_no_matches() {
    let mut search = Search {
        ciphertext: &[1],
        crib: &[0],
        offset: 0,
        rings: [0; 3],
        reflector: Reflector::C,
        plugs: Plugboard::default(),
        threads: 2,
    };
    let ambiguous = crack(&search).unwrap();
    assert!(ambiguous.matches.len() > 1);
    assert_eq!(ambiguous.tested, CANDIDATES);
    search.ciphertext = &[1; 32];
    search.crib = &[0; 32];
    let no_match = crack(&search).unwrap();
    assert!(no_match.matches.is_empty());
    assert_eq!(no_match.tested, CANDIDATES);
}
