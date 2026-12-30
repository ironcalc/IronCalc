//! The order of texts.
//!
//! A spreadsheet does not order texts by code point: accents go next to their
//! letter, punctuation goes before digits and digits before letters, and
//! hyphens and apostrophes hardly count. This is the "word sort" of Windows,
//! that Excel uses to sort and to compare with `<`, `>` and so on:
//!
//! 1. The letters decide first, without case, accents, hyphens or apostrophes:
//!    `az` < `ña` < `nz` < `oa`.
//! 2. If they are the same, the accents: `resume` < `resumé` < `résume`.
//! 3. If those are the same too, the hyphens and apostrophes: `coop` < `co-op`.
//!
//! The tables cover ASCII, Latin-1 and Latin Extended-A, in the order that
//! `=SORT(UNICHAR(SEQUENCE(1,350,33)),,1,TRUE)` gives in Excel. All the other
//! characters go after them by code point.

use std::cmp::Ordering;
use std::sync::OnceLock;

/// Characters that only count when everything else is the same.
const IGNORED: &str = "\u{ad}'-–—";

/// Punctuation and symbols, in order.
const SYMBOLS: &str = " \u{a0}!\"#$%&()*,./:;?@[\\]^_`{|}~¡¦¨¯´¸¿‘’“”¢£¤¥€+<=>±«»×÷§©¬®°µ¶·…•";

/// Digits and letters. Each group has the same letter with different accents.
const LETTERS: [&str; 39] = [
    "0",
    "¼",
    "½",
    "¾",
    "1¹",
    "2²",
    "3³",
    "4",
    "5",
    "6",
    "7",
    "8",
    "9",
    "aªáàâäăāãåą",
    "b",
    "cćċĉčç",
    "dďđð",
    "eéèėêëěĕēę",
    "f",
    "gġĝğģ",
    "hĥħ",
    "iıíìİîïĭīĩį",
    "jĵ",
    "kĸķ",
    "lĺŀľļł",
    "m",
    "nńňñņŉŋ",
    "oºóòôöŏōõőø",
    "p",
    "q",
    "rŕřŗ",
    "sśŝšşșſ",
    "tťţțŧ",
    "uúùûüŭūũůųű",
    "v",
    "wŵ",
    "x",
    "yýŷÿ",
    "zźżž",
];

/// Two letters written as one. They equal the two letters.
const PAIRS: [(char, &str); 5] = [
    ('æ', "ae"),
    ('œ', "oe"),
    ('ß', "ss"),
    ('þ', "th"),
    ('ĳ', "ij"),
];

/// Characters below this code point have their weight in a table.
const TABLE_SIZE: usize = 0x180;

/// Characters without a place in the tables go after all the others.
const OTHERS: u32 = 0x1000;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Weight {
    /// The letter. Zero for the characters in `IGNORED`.
    letter: u32,
    /// The accent
    accent: u32,
}

/// The weight of a character, looked up in the lists above.
fn find_weight(c: char) -> Weight {
    if let Some(place) = IGNORED.chars().position(|i| i == c) {
        return Weight {
            letter: 0,
            accent: place as u32,
        };
    }
    if let Some(place) = SYMBOLS.chars().position(|s| s == c) {
        return Weight {
            letter: 0x100 + place as u32,
            accent: 0,
        };
    }
    // The lowercase of İ is an i and a combining dot
    let lower = if c == 'İ' {
        c
    } else {
        c.to_lowercase().next().unwrap_or(c)
    };
    for (place, group) in LETTERS.iter().enumerate() {
        if let Some(accent) = group.chars().position(|l| l == lower) {
            return Weight {
                letter: 0x200 + place as u32,
                accent: accent as u32,
            };
        }
    }
    if c.is_control() {
        // Before the space
        return Weight {
            letter: 1 + (c as u32).min(0xfe),
            accent: 0,
        };
    }
    Weight {
        letter: OTHERS + lower as u32,
        accent: 0,
    }
}

fn weight(c: char) -> Weight {
    static TABLE: OnceLock<Vec<Weight>> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        (0..TABLE_SIZE as u32)
            .map(|code| find_weight(char::from_u32(code).unwrap_or_default()))
            .collect()
    });
    match table.get(c as usize) {
        Some(weight) => *weight,
        None => find_weight(c),
    }
}

/// The two letters of a character that stands for two.
fn pair(c: char) -> Option<&'static str> {
    if c.is_ascii() {
        return None;
    }
    let lower = c.to_lowercase().next().unwrap_or(c);
    PAIRS.iter().find(|(l, _)| *l == lower).map(|(_, two)| *two)
}

/// The weights of a text, in order.
struct Weights<'a> {
    chars: std::str::Chars<'a>,
    /// What is left of a character that stands for two letters
    pending: std::str::Chars<'a>,
}

impl<'a> Weights<'a> {
    fn new(text: &'a str) -> Weights<'a> {
        Weights {
            chars: text.chars(),
            pending: "".chars(),
        }
    }
}

impl Iterator for Weights<'_> {
    type Item = Weight;

    fn next(&mut self) -> Option<Weight> {
        if let Some(c) = self.pending.next() {
            return Some(weight(c));
        }
        let c = self.chars.next()?;
        if let Some(two) = pair(c) {
            self.pending = two.chars();
            return self.next();
        }
        Some(weight(c))
    }
}

/// The ignored characters of a text and how many letters go before each one.
fn ignored(text: &str) -> Vec<(usize, u32)> {
    let mut result = Vec::new();
    let mut letters = 0;
    for w in Weights::new(text) {
        if w.letter == 0 {
            result.push((letters, w.accent));
        } else {
            letters += 1;
        }
    }
    result
}

/// The order of two texts, without case, as Excel sorts them.
pub(crate) fn compare_texts(left: &str, right: &str) -> Ordering {
    if left == right {
        return Ordering::Equal;
    }
    let mut accents = Ordering::Equal;
    let mut left_weights = Weights::new(left).filter(|w| w.letter != 0);
    let mut right_weights = Weights::new(right).filter(|w| w.letter != 0);
    loop {
        match (left_weights.next(), right_weights.next()) {
            (None, None) => break,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(l), Some(r)) => {
                if l.letter != r.letter {
                    return l.letter.cmp(&r.letter);
                }
                if accents == Ordering::Equal {
                    accents = l.accent.cmp(&r.accent);
                }
            }
        }
    }
    if accents != Ordering::Equal {
        return accents;
    }
    let left_ignored = ignored(left);
    let right_ignored = ignored(right);
    for (l, r) in left_ignored.iter().zip(right_ignored.iter()) {
        // The sooner it is, the later the text goes: "ab-" < "a-b"
        let order = r.0.cmp(&l.0).then(l.1.cmp(&r.1));
        if order != Ordering::Equal {
            return order;
        }
    }
    left_ignored.len().cmp(&right_ignored.len())
}
