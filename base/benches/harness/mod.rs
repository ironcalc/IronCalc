//! What the benchmarks share: timing, a filter, and a comparison with an
//! earlier run. No dependencies; see `README.md` next to this folder.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

/// How many times each benchmark is timed. The fastest run is reported: the
/// others were slowed down by something else on the machine.
const RUNS: usize = 5;

pub struct Bench {
    /// The name of the benchmark binary, which is the name of its file.
    binary: &'static str,
    /// Only benchmarks whose name contains this are run.
    filter: String,
    /// False under `cargo test --benches`: a quick check that they still run.
    full: bool,
    save: Option<String>,
    /// Name -> (milliseconds, checksum) of the run compared against.
    baseline: Option<HashMap<String, (f64, String)>>,
    results: Vec<(String, f64, String)>,
}

fn file(binary: &str, name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("benchmarks")
        .join(name)
        .join(format!("{binary}.tsv"))
}

impl Bench {
    /// Reads the arguments: `[filter] [--save NAME] [--baseline NAME]`.
    pub fn from_args(binary: &'static str) -> Bench {
        let mut bench = Bench {
            binary,
            filter: String::new(),
            full: false,
            save: None,
            baseline: None,
            results: Vec::new(),
        };
        let mut args = std::env::args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                // `cargo bench` passes it; `cargo test --benches` does not.
                "--bench" => bench.full = true,
                "--save" => bench.save = args.next(),
                "--baseline" => {
                    let name = args.next().unwrap_or_default();
                    let path = file(binary, &name);
                    let text = fs::read_to_string(&path).unwrap_or_else(|_| {
                        panic!("no saved run '{name}' ({})", path.display());
                    });
                    bench.baseline = Some(
                        text.lines()
                            .filter_map(|line| {
                                let mut fields = line.split('\t');
                                let name = fields.next()?.to_string();
                                let ms = fields.next()?.parse().ok()?;
                                Some((name, (ms, fields.next()?.to_string())))
                            })
                            .collect(),
                    );
                }
                flag if flag.starts_with('-') => {}
                filter => bench.filter = filter.to_string(),
            }
        }
        bench
    }

    /// `full` when the benchmarks are being measured, `smoke` when they are
    /// only being checked. For the sizes of what a benchmark builds.
    pub fn size(&self, full: usize, smoke: usize) -> usize {
        if self.full {
            full
        } else {
            smoke
        }
    }

    /// Times `work` on what `setup` built. `check` turns the outcome into a
    /// checksum, outside the timing: two builds that disagree on it do not
    /// compute the same thing, and their times are not to be compared.
    pub fn run<T>(
        &mut self,
        name: &str,
        setup: impl FnOnce() -> T,
        mut work: impl FnMut(&mut T),
        check: impl FnOnce(&T) -> u64,
    ) {
        if !name.contains(&self.filter) {
            return;
        }
        let mut state = setup();
        let mut best = f64::MAX;
        for _ in 0..self.size(RUNS, 1) {
            let start = Instant::now();
            work(&mut state);
            best = best.min(start.elapsed().as_secs_f64() * 1000.0);
        }
        let checksum = format!("{:016x}", check(&state));
        let against = match self.baseline.as_ref().map(|baseline| baseline.get(name)) {
            None => String::new(),
            Some(None) => "   (new)".to_string(),
            Some(Some((_, old))) if *old != checksum => "   RESULT CHANGED".to_string(),
            Some(Some((ms, _))) => format!("   {:>6.2}x   was {ms:.1} ms", best / ms),
        };
        println!("{name:<48} {best:>10.1} ms{against}");
        self.results.push((name.to_string(), best, checksum));
    }

    /// Writes the run down if it was asked for.
    pub fn finish(self) {
        let Some(name) = self.save else {
            return;
        };
        let path = file(self.binary, &name);
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).unwrap();
        }
        let text: String = self
            .results
            .iter()
            .map(|(name, ms, checksum)| format!("{name}\t{ms}\t{checksum}\n"))
            .collect();
        fs::write(&path, text).unwrap();
        println!("saved as '{name}' ({})", path.display());
    }
}

/// A checksum of some texts (FNV-1a), the same on every machine and compiler.
pub fn checksum(texts: impl IntoIterator<Item = String>) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for text in texts {
        for byte in text.bytes().chain([0xff]) {
            hash = (hash ^ byte as u64).wrapping_mul(0x0100_0000_01b3);
        }
    }
    hash
}
