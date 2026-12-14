use enigma_demo::crack::{Search, SearchResult, crack};
use enigma_demo::enigma::{
    Machine, Plugboard, Reflector, display_letters, display_order, letters, rotor_order, triplet,
};
use std::{collections::HashMap, process::ExitCode};

const MESSAGE: &str = "WETTERBERICHT FUER MORGEN SONNIG MIT SCHWACHEM WIND AUS WESTEN ENDE";
const HELP: &str = "Enigma I: simulator and known-plaintext cracking demo

USAGE
  enigma-demo demo [options]       Encrypt a message, recover settings, show plaintext
  enigma-demo encrypt --text TEXT [options]
  enigma-demo crack --text CIPHER --crib PHRASE [options]
  enigma-demo bench [--runs 7] [--threads N] [--csv]

MACHINE OPTIONS (encrypt and demo)
  --rotors I-II-III    Three distinct rotors, left to right
  --positions AAA     Window letters before the first keypress

KNOWN SETTINGS (encrypt, demo and crack)
  --rings AAA         Ring letters, left to right; A means 01
  --reflector B       B or C
  --plugboard 'AV BS' Up to 10 pairs; default: no swaps

SEARCH OPTIONS (demo and crack)
  --crib PHRASE       Known plaintext; demo default: WETTERBERICHT
  --offset 0          Crib position in letters after removing whitespace
  --threads N         Workers, 1 to 60; default: available logical CPUs, capped at 60
  --text TEXT         Plaintext for demo; ciphertext for crack

Demo defaults: rotors V-II-IV, positions MCK, rings AAA, reflector B, no plugs.
Encrypt defaults: rotors I-II-III, positions AAA, rings AAA, reflector B, no plugs.
Only ASCII letters and whitespace are accepted; output omits whitespace.
Encryption and decryption use the same command and initial settings.

The search tests all 1,054,560 rotor orders and starting positions.
Rings, reflector, plugboard and crib offset are KNOWN, not searched.
This measures a constrained attack, not a complete wartime Enigma break.
Use cargo run --release -- demo for meaningful timings.
";

struct Options {
    command: String,
    values: HashMap<String, String>,
    csv: bool,
}

impl Options {
    fn parse() -> Result<Self, String> {
        let mut args = std::env::args().skip(1);
        let command = args.next().unwrap_or_else(|| "demo".into());
        if ["help", "--help", "-h"].contains(&command.as_str()) {
            return Ok(Self {
                command: "help".into(),
                values: HashMap::new(),
                csv: false,
            });
        }
        let allowed: &[&str] = match command.as_str() {
            "encrypt" => &[
                "text",
                "rotors",
                "positions",
                "rings",
                "reflector",
                "plugboard",
            ],
            "demo" => &[
                "text",
                "rotors",
                "positions",
                "rings",
                "reflector",
                "plugboard",
                "crib",
                "offset",
                "threads",
            ],
            "crack" => &[
                "text",
                "rings",
                "reflector",
                "plugboard",
                "crib",
                "offset",
                "threads",
            ],
            "bench" => &["runs", "threads"],
            _ => {
                return Err(format!(
                    "Unknown command {command}. Run enigma-demo --help."
                ));
            }
        };
        let mut options = Self {
            command,
            values: HashMap::new(),
            csv: false,
        };
        while let Some(arg) = args.next() {
            if arg == "--help" || arg == "-h" {
                options.command = "help".into();
                return Ok(options);
            }
            if arg == "--csv" && options.command == "bench" {
                if options.csv {
                    return Err("Duplicate option --csv.".into());
                }
                options.csv = true;
                continue;
            }
            let name = arg
                .strip_prefix("--")
                .filter(|name| allowed.contains(name))
                .ok_or_else(|| format!("Unknown option {arg}. Run enigma-demo --help."))?;
            let value = args
                .next()
                .filter(|v| !v.starts_with("--"))
                .ok_or_else(|| format!("Missing value for {arg}."))?;
            if options.values.insert(name.into(), value).is_some() {
                return Err(format!("Duplicate option {arg}."));
            }
        }
        Ok(options)
    }

    fn get<'a>(&'a self, name: &str, default: &'a str) -> &'a str {
        self.values.get(name).map(String::as_str).unwrap_or(default)
    }

    fn number(&self, name: &str, default: usize) -> Result<usize, String> {
        self.values.get(name).map_or(Ok(default), |s| {
            s.parse()
                .map_err(|_| format!("--{name} must be a nonnegative whole number."))
        })
    }

    fn required(&self, name: &str) -> Result<&str, String> {
        self.values
            .get(name)
            .map(String::as_str)
            .ok_or_else(|| format!("--{name} is required."))
    }
}

fn cpu_name() -> String {
    #[cfg(target_os = "macos")]
    if let Ok(output) = std::process::Command::new("sysctl")
        .args(["-n", "machdep.cpu.brand_string"])
        .output()
        && output.status.success()
    {
        return String::from_utf8_lossy(&output.stdout).trim().to_string();
    }
    format!(
        "{} / {} (CPU model unavailable)",
        std::env::consts::ARCH,
        std::env::consts::OS
    )
}

fn default_threads() -> usize {
    std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(60)
}

fn machine(order: [usize; 3], positions: [u8; 3], search: &Search<'_>) -> Machine {
    Machine::new(
        order,
        positions,
        search.rings,
        search.reflector,
        search.plugs.clone(),
    )
    .expect("validated settings")
}

fn report(result: &SearchResult, search: &Search<'_>) {
    println!(
        "\nSearched       {} candidates (all 60 rotor orders, all 26^3 starts)",
        result.tested
    );
    println!(
        "Elapsed        {:.3} ms using {} threads",
        result.elapsed.as_secs_f64() * 1000.0,
        result.threads
    );
    println!(
        "Rate           {:.2} million candidates/second",
        result.tested as f64 / result.elapsed.as_secs_f64() / 1e6
    );
    println!("Matches        {}", result.matches.len());
    for candidate in result.matches.iter().take(10) {
        let plaintext =
            machine(candidate.order, candidate.positions, search).process(search.ciphertext);
        println!("\nRotor order    {}", display_order(candidate.order));
        println!("Starting at    {}", display_letters(&candidate.positions));
        println!("Plaintext      {}", display_letters(&plaintext));
    }
    if result.matches.len() > 10 {
        println!("Showing the first 10 matches. Use a longer crib to narrow the result.");
    }
    if result.matches.len() > 1 {
        println!("Multiple settings match this crib; the search cannot identify a unique answer.");
    }
    if result.matches.is_empty() {
        println!("No matching settings. Check the crib, offset and known settings.");
    }
}

fn benchmark(options: &Options) -> Result<(), String> {
    let runs = options.number("runs", 7)?;
    if !(1..=1000).contains(&runs) {
        return Err("--runs must be between 1 and 1000.".into());
    }
    let plain = letters(MESSAGE)?;
    let crib = letters("WETTERBERICHT")?;
    let mut search = Search {
        ciphertext: &[],
        crib: &crib,
        offset: 0,
        rings: [0; 3],
        reflector: Reflector::B,
        plugs: Plugboard::default(),
        threads: options.number("threads", default_threads())?,
    };
    let order = rotor_order("V-II-IV")?;
    let positions = triplet("MCK")?;
    let cipher = machine(order, positions, &search).process(&plain);
    search.ciphertext = &cipher;
    let cpu = cpu_name();
    if !options.csv {
        println!("ENIGMA / REPEATABLE BENCHMARK\nMachine        {cpu}");
        println!("Known settings Rings AAA, reflector B, no plugboard swaps");
        println!("Crib           WETTERBERICHT at offset 0");
        println!("Method         One warm-up, then {runs} full searches; no early stop");
    }
    let verify = |result: &SearchResult| -> Result<(), String> {
        if result.matches.len() != 1
            || result.matches[0].order != order
            || result.matches[0].positions != positions
        {
            return Err("Benchmark failed to recover the unique original settings.".into());
        }
        Ok(())
    };
    verify(&crack(&search)?)?;
    if options.csv {
        println!("cpu,profile,threads,run,candidates,elapsed_ms,matches");
    }
    let mut times = Vec::with_capacity(runs);
    for run in 1..=runs {
        let result = crack(&search)?;
        verify(&result)?;
        let ms = result.elapsed.as_secs_f64() * 1000.0;
        times.push(ms);
        if options.csv {
            println!(
                "\"{}\",{},{},{run},{},{ms:.6},{}",
                cpu.replace('"', "\"\""),
                if cfg!(debug_assertions) {
                    "debug"
                } else {
                    "release"
                },
                result.threads,
                result.tested,
                result.matches.len()
            );
        } else {
            println!("Run {run:>3}        {ms:>10.3} ms");
        }
    }
    times.sort_by(f64::total_cmp);
    let median = if runs.is_multiple_of(2) {
        (times[runs / 2 - 1] + times[runs / 2]) / 2.0
    } else {
        times[runs / 2]
    };
    if !options.csv {
        println!("\nMedian         {median:.3} ms");
        println!(
            "Range          {:.3} to {:.3} ms",
            times[0],
            times[runs - 1]
        );
        println!("\nPost wording: On {cpu}, my Rust demo searched 1,054,560 Enigma rotor");
        println!("orders and starting positions in {median:.1} ms (median of {runs} runs).");
        println!(
            "It used a known 12-letter opening; rings, reflector and plugboard were supplied."
        );
        println!("This is a constrained demonstration, not a complete wartime Enigma break.");
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let options = Options::parse()?;
    if options.command == "help" {
        print!("{HELP}");
        return Ok(());
    }
    if cfg!(debug_assertions) && options.command != "encrypt" {
        eprintln!(
            "Debug build: timings are not representative. Use cargo run --release -- {}.",
            options.command
        );
    }
    if options.command == "bench" {
        return benchmark(&options);
    }
    let demo = options.command == "demo";
    let input = letters(if demo {
        options.get("text", MESSAGE)
    } else {
        options.required("text")?
    })?;
    let rings = triplet(options.get("rings", "AAA"))?;
    let reflector = match options.get("reflector", "B").to_ascii_uppercase().as_str() {
        "B" => Reflector::B,
        "C" => Reflector::C,
        _ => return Err("--reflector must be B or C.".into()),
    };
    let plugs = Plugboard::parse(options.get("plugboard", ""))?;
    let order = rotor_order(options.get("rotors", if demo { "V-II-IV" } else { "I-II-III" }))?;
    let positions = triplet(options.get("positions", if demo { "MCK" } else { "AAA" }))?;
    if options.command == "encrypt" {
        let mut machine = Machine::new(order, positions, rings, reflector, plugs)?;
        println!("{}", display_letters(&machine.process(&input)));
        return Ok(());
    }
    let crib = letters(if demo {
        options.get("crib", "WETTERBERICHT")
    } else {
        options.required("crib")?
    })?;
    let offset = options.number("offset", 0)?;
    if demo && input.get(offset..offset.saturating_add(crib.len())) != Some(crib.as_slice()) {
        return Err(
            "The demo crib must match --text at --offset. For an uncertain crib, use crack.".into(),
        );
    }
    let mut search = Search {
        ciphertext: &input,
        crib: &crib,
        offset,
        rings,
        reflector,
        plugs,
        threads: options.number("threads", default_threads())?,
    };
    let cipher;
    if demo {
        cipher = machine(order, positions, &search).process(&input);
        search.ciphertext = &cipher;
    }
    println!(
        "ENIGMA / {}",
        if demo {
            "ENCRYPT, SEARCH, RECOVER"
        } else {
            "KNOWN-PLAINTEXT SEARCH"
        }
    );
    println!("Machine        {}", cpu_name());
    if demo {
        println!("Original       {}", display_letters(&input));
    }
    println!("Ciphertext     {}", display_letters(search.ciphertext));
    println!(
        "Known phrase   {} at offset {offset}",
        display_letters(&crib)
    );
    println!(
        "Known settings Rings {}, reflector {:?}, plugboard {}",
        display_letters(&rings),
        reflector,
        options.get("plugboard", "none")
    );
    println!("Unknown        Rotor order and starting positions");
    println!("\nSearching every candidate; rejecting each at its first crib mismatch...");
    let result = crack(&search)?;
    report(&result, &search);
    if demo {
        let recovered = result
            .matches
            .iter()
            .any(|c| machine(c.order, c.positions, &search).process(search.ciphertext) == input);
        if !recovered {
            return Err("Demo verification failed: original plaintext was not recovered.".into());
        }
        println!("\nVerified       Recovered the entire original message");
    }
    println!("\nScope: known rings, reflector, plugboard and crib location.");
    println!("This is a constrained demonstration, not a complete wartime Enigma break.");
    if result.matches.is_empty() {
        return Err("No matching candidate.".into());
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}
