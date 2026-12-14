# Enigma demo: mechanics and limits

Checked on 8 December 2026 for developers and readers interpreting the demo's timing.

The demo searches rotor orders and starting positions with supplied ring settings, plugboard connections, reflector, and a known plaintext phrase.
A phrase used to test a possible decryption is called a **crib**.
The measured search covers these assumptions.
The timing does not measure recovery of every unknown wartime setting.

## Rotor wiring and conventions

The following mappings run from input contacts on the right to output contacts on the left, with ring setting A.
The turnover column gives the displayed letter **before** the next press advances the rotor to the left.
The entry wheel maps each letter to itself. Source: [Crypto Museum's wiring measurements](https://www.cryptomuseum.com/crypto/enigma/wiring.htm).

| Rotor | Mapping for inputs A through Z | Turnover display |
|---|---|---|
| I | `EKMFLGDQVZNTOWYHXUSPAIBRCJ` | Q |
| II | `AJDKSIRUXBLHWTMCQGZNPYFVOE` | E |
| III | `BDFHJLCPRTXVZNYEIWGAKMUSQO` | V |
| IV | `ESOVPZJAYQUIRHXLNFTGKDCMWB` | J |
| V | `VZBRGITYUPSDNHLXAWMJQOFECK` | Z |
| Reflector B | `YRUHQSLDPXNGOKMIEBFZCWVJAT` | Fixed |
| Reflector C | `FVPJIAOYEDRZXWGCTKUQSBNMHL` | Fixed |

Use rotor order and displays from left to right.
Letters A through Z correspond to ring numbers 01 through 26.

Changing a ring setting shifts the wiring relative to the displayed alphabet.
The turnover display stays the same because the notch belongs to the alphabet ring.
The rotors advance before the signal passes through them. Source: [Dirk Rijmenants' technical explanation](https://www.ciphermachinesandcryptology.com/en/enigmatech.htm).

Check both turnover conditions before moving any rotor:

1. Advance the left rotor when the middle rotor is at its turnover display.
2. Advance the middle rotor when either the middle or right rotor is at its turnover display.
3. Always advance the right rotor.

The middle rotor can therefore advance on consecutive presses.
David Hamer describes the mechanical cause in [his original double-stepping paper](https://www.cryptomuseum.com/people/hamer/files/double_stepping.pdf).

## Independent test cases

[Py-Enigma's maintained tests](https://github.com/gremmie/enigma/blob/master/enigma/tests/test_enigma.py) provide these cases:

- Rotors `I II III`, reflector B, rings `AAA`, display `AAA`, no plugs: `AAAAA` encrypts to `BDZGO`.
- Rotors `III II I`, rings `AAA`, display `KDO`: successive displays are `KDP`, `KDQ`, `KER`, `LFS`, `LFT`, and `LFU`.
- Rotors `II IV V`, reflector B, rings `BUL`, plugs `AV BS CG DL FU HZ IN KM OW RX`: set display `WXC` and decrypt `KCH`. Reset to the resulting three-letter display. Then `EDPUDNRGYSZRCXNUYTPO` decrypts to `AUFKLXABTEILUNGXVONX`.

The last case checks ring settings and ten plugboard pairs together.
Py-Enigma credits the original message example to Frode Weierud and Geoff Sullivan via Rijmenants' simulator manual.

## Interpreting the timing

Selecting three distinct rotors from five gives `5 * 4 * 3 = 60` orders.
Each order has `26^3 = 17,576` possible starting displays.
Multiplying the counts gives **1,054,560 candidates**.
The calculation assumes fixed rings, plugboard, and reflector.

Unknown plugboard connections change the problem substantially.
Ten paired cables alone allow 150,738,274,937,250 arrangements.
Unknown rings and crib alignment also require additional work. Source: [Rijmenants' security calculation](https://www.ciphermachinesandcryptology.com/en/enigmatech.htm).

A suitable caption states the measured time, candidate count, and supplied information together.
Avoid presenting this restricted search as the time needed to break arbitrary wartime traffic.
Record release builds, thread count, hardware, repeated timings, and whether timing includes setup.
Use the median and range across runs.
Do not extrapolate this rate to a complete historical attack.
