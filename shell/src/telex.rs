//! Built-in Vietnamese Telex input method engine for Cheip OS virtual keyboard.
//!
//! Pure, allocation-light, zero idle RAM. Supports standard Telex vowel
//! modifiers (aa->â, aw->ă, ee->ê, oo->ô, ow->ơ, uw->ư, dd->đ, uow->ươ),
//! tone marks (s/f/r/x/j, z to clear) placed on the proper Vietnamese vowel,
//! capitalization preservation, and double-key undo so English words work too.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TelexEdit {
    pub backspaces: usize,
    pub insert: String,
}

#[derive(Clone, Default)]
pub struct TelexState {
    word: String,
    /// Last applied transform key (lowercase) to allow double-key undo (e.g. aa+a -> aa)
    last_undo: Option<(char, String)>,
    /// True once double-key undo triggers in the current word (e.g. "class", "coffee"):
    /// prevents Telex from re-triggering on subsequent letters until word reset.
    escaped: bool,
}

/// Base vowel table: (plain, [none, sac, huyen, hoi, nga, nang])
const VOWELS: [(char, [char; 6]); 12] = [
    ('a', ['a', 'á', 'à', 'ả', 'ã', 'ạ']),
    ('ă', ['ă', 'ắ', 'ằ', 'ẳ', 'ẵ', 'ặ']),
    ('â', ['â', 'ấ', 'ầ', 'ẩ', 'ẫ', 'ậ']),
    ('e', ['e', 'é', 'è', 'ẻ', 'ẽ', 'ẹ']),
    ('ê', ['ê', 'ế', 'ề', 'ể', 'ễ', 'ệ']),
    ('i', ['i', 'í', 'ì', 'ỉ', 'ĩ', 'ị']),
    ('o', ['o', 'ó', 'ò', 'ỏ', 'õ', 'ọ']),
    ('ô', ['ô', 'ố', 'ồ', 'ổ', 'ỗ', 'ộ']),
    ('ơ', ['ơ', 'ớ', 'ờ', 'ở', 'ỡ', 'ợ']),
    ('u', ['u', 'ú', 'ù', 'ủ', 'ũ', 'ụ']),
    ('ư', ['ư', 'ứ', 'ừ', 'ử', 'ữ', 'ự']),
    ('y', ['y', 'ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ']),
];

fn decompose_vowel(c: char) -> Option<(char, usize, bool)> {
    let upper = c.is_uppercase();
    let lc = c.to_lowercase().next()?;
    for (base, forms) in VOWELS {
        for (tone, ch) in forms.iter().enumerate() {
            if *ch == lc {
                return Some((base, tone, upper));
            }
        }
    }
    None
}

fn compose_vowel(base: char, tone: usize, upper: bool) -> char {
    let lc = VOWELS
        .iter()
        .find(|(b, _)| *b == base)
        .map(|(_, forms)| forms[tone.min(5)])
        .unwrap_or(base);
    if upper {
        lc.to_uppercase().next().unwrap_or(lc)
    } else {
        lc
    }
}

fn tone_of_key(k: char) -> Option<usize> {
    match k {
        's' => Some(1),
        'f' => Some(2),
        'r' => Some(3),
        'x' => Some(4),
        'j' => Some(5),
        'z' => Some(0),
        _ => None,
    }
}

fn is_shaped_vowel(base: char) -> bool {
    matches!(base, 'ă' | 'â' | 'ê' | 'ô' | 'ơ' | 'ư')
}

/// Choose which vowel index in `chars` receives the Vietnamese tone mark.
fn pick_tone_index(chars: &[char]) -> Option<usize> {
    let mut vowels: Vec<(usize, char)> = Vec::new();
    for (i, &c) in chars.iter().enumerate() {
        if let Some((base, _, _)) = decompose_vowel(c) {
            vowels.push((i, base));
        }
    }
    if vowels.is_empty() {
        return None;
    }
    // Skip 'u' in "qu..." and 'i' in "gi..." when followed by another vowel
    if vowels.len() >= 2 {
        let first_idx = vowels[0].0;
        let first_base = vowels[0].1;
        if first_idx > 0 {
            let prev = chars[first_idx - 1].to_lowercase().next().unwrap_or(' ');
            if (prev == 'q' && first_base == 'u') || (prev == 'g' && first_base == 'i') {
                vowels.remove(0);
            }
        }
    }
    if vowels.len() == 1 {
        return Some(vowels[0].0);
    }
    // Prefer explicitly shaped vowels (ê, ơ, ô, ă, â, ư); for "ươ" prefer 'ơ'
    if let Some(&(idx, _)) = vowels.iter().rev().find(|(_, b)| is_shaped_vowel(*b)) {
        return Some(idx);
    }
    if vowels.len() >= 3 {
        return Some(vowels[1].0);
    }
    // Two plain vowels
    let (i0, b0) = vowels[0];
    let (i1, b1) = vowels[1];
    let has_coda = i1 + 1 < chars.len();
    if has_coda || matches!((b0, b1), ('o', 'a') | ('o', 'e') | ('u', 'y')) {
        Some(i1)
    } else {
        Some(i0)
    }
}

fn strip_tones(chars: &mut [char]) -> usize {
    let mut old_tone = 0;
    for c in chars.iter_mut() {
        if let Some((base, tone, upper)) = decompose_vowel(*c) {
            if tone != 0 {
                old_tone = tone;
                *c = compose_vowel(base, 0, upper);
            }
        }
    }
    old_tone
}

fn diff_word(old: &str, new: &str) -> TelexEdit {
    let o: Vec<char> = old.chars().collect();
    let n: Vec<char> = new.chars().collect();
    let mut common = 0;
    while common < o.len() && common < n.len() && o[common] == n[common] {
        common += 1;
    }
    TelexEdit {
        backspaces: o.len() - common,
        insert: n[common..].iter().collect(),
    }
}

impl TelexState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        self.word.clear();
        self.last_undo = None;
        self.escaped = false;
    }

    pub fn backspace(&mut self) {
        self.word.pop();
        self.last_undo = None;
        if self.word.is_empty() {
            self.escaped = false;
        }
    }

    /// Feed a single typed key string. Returns `Some(edit)` if Telex wants to
    /// rewrite the active word, or `None` to pass the key straight through.
    pub fn feed(&mut self, key: &str) -> Option<TelexEdit> {
        let mut it = key.chars();
        let ch = it.next()?;
        if it.next().is_some() {
            // Multi-char paste or special key
            self.reset();
            return None;
        }
        if !ch.is_alphabetic() {
            self.reset();
            return None;
        }
        if self.escaped {
            self.word.push(ch);
            if self.word.chars().count() > 24 {
                self.reset();
            }
            return None;
        }
        let lk = ch.to_lowercase().next().unwrap_or(ch);

        // Double-key undo: if user immediately presses the same Telex trigger again,
        // revert the transform, append the literal character (e.g. "â" + 'a' -> "aa"),
        // and escape the rest of this word so English words like "class" stay raw.
        if let Some((uk, prev_word)) = self.last_undo.take() {
            if uk == lk {
                let mut restored = prev_word;
                restored.push(ch);
                let edit = diff_word(&self.word, &restored);
                self.word = restored;
                self.escaped = true;
                return Some(edit);
            }
        }

        let prev_word = self.word.clone();
        let mut chars: Vec<char> = self.word.chars().collect();
        let mut changed = false;

        // 1. dd -> đ / DD -> Đ
        if lk == 'd' {
            if let Some(pos) = chars.iter().rposition(|&c| c == 'd' || c == 'D') {
                // Only transform if this d is at start of word or right before cursor
                if pos == chars.len() - 1 || pos == 0 {
                    chars[pos] = if chars[pos].is_uppercase() { 'Đ' } else { 'đ' };
                    changed = true;
                }
            }
        }

        // 2. Vowel shape modifiers: aa->â, ee->ê, oo->ô, aw->ă, ow->ơ, uw->ư, uow->ươ
        if !changed && matches!(lk, 'a' | 'e' | 'o') {
            let target = match lk {
                'a' => 'â',
                'e' => 'ê',
                _ => 'ô',
            };
            if let Some(pos) = chars.iter().rposition(|&c| {
                decompose_vowel(c).is_some_and(|(b, _, _)| b == lk)
            }) {
                let (_, tone, upper) = decompose_vowel(chars[pos]).unwrap();
                chars[pos] = compose_vowel(target, tone, upper);
                changed = true;
            }
        }

        if !changed && lk == 'w' {
            // Check for "uo" -> "ươ" first
            let mut uo_pos = None;
            for i in 0..chars.len().saturating_sub(1) {
                if let (Some(('u', t0, u0)), Some(('o', t1, u1))) =
                    (decompose_vowel(chars[i]), decompose_vowel(chars[i + 1]))
                {
                    uo_pos = Some((i, t0, u0, t1, u1));
                }
            }
            if let Some((i, t0, u0, t1, u1)) = uo_pos {
                chars[i] = compose_vowel('ư', t0, u0);
                chars[i + 1] = compose_vowel('ơ', t1, u1);
                changed = true;
            } else if let Some(pos) = chars.iter().rposition(|&c| {
                decompose_vowel(c).is_some_and(|(b, _, _)| matches!(b, 'a' | 'o' | 'u'))
            }) {
                let (base, tone, upper) = decompose_vowel(chars[pos]).unwrap();
                let nb = match base {
                    'a' => 'ă',
                    'o' => 'ơ',
                    _ => 'ư',
                };
                chars[pos] = compose_vowel(nb, tone, upper);
                changed = true;
            } else if !chars.is_empty() && chars.len() <= 3 && !chars.iter().any(|&c| decompose_vowel(c).is_some()) {
                // Standalone 'w' after initial consonant(s) -> 'ư' (e.g. "tw" -> "tư", "nhw" -> "như")
                chars.push(if ch.is_uppercase() { 'Ư' } else { 'ư' });
                changed = true;
            }
        }

        // 3. Tone marks: s/f/r/x/j and z (clear)
        if !changed {
            if let Some(tone) = tone_of_key(lk) {
                if let Some(pos) = pick_tone_index(&chars) {
                    let old_tone = strip_tones(&mut chars);
                    if tone == 0 {
                        if old_tone != 0 {
                            changed = true;
                        }
                    } else if old_tone != tone {
                        let (base, _, upper) = decompose_vowel(chars[pos]).unwrap();
                        chars[pos] = compose_vowel(base, tone, upper);
                        changed = true;
                    } else {
                        // Same tone pressed again: undo tone, append literal key, and escape word
                        chars.push(ch);
                        let next: String = chars.into_iter().collect();
                        let edit = diff_word(&self.word, &next);
                        self.word = next;
                        self.escaped = true;
                        return Some(edit);
                    }
                }
            }
        }

        if changed {
            // Re-balance tone placement if a vowel shape changed (e.g. "toans" -> "toán", "nguois" -> "ngưới")
            if matches!(lk, 'a' | 'e' | 'o' | 'w') {
                let had_tone = strip_tones(&mut chars);
                if had_tone != 0 {
                    if let Some(pos) = pick_tone_index(&chars) {
                        let (base, _, upper) = decompose_vowel(chars[pos]).unwrap();
                        chars[pos] = compose_vowel(base, had_tone, upper);
                    }
                }
            }
            let next: String = chars.into_iter().collect();
            let edit = diff_word(&self.word, &next);
            self.word = next;
            if lk != 'z' {
                self.last_undo = Some((lk, prev_word));
            }
            return Some(edit);
        }

        self.word.push(ch);
        // Keep word buffer bounded
        if self.word.chars().count() > 24 {
            self.word.clear();
        }
        None
    }

    /// Feed a key using Vietnamese VNI rules:
    /// 1=sắc, 2=huyền, 3=hỏi, 4=ngã, 5=nặng, 6=â/ê/ô, 7=ơ/ư, 8=ă, 9=đ, 0=clear tone.
    pub fn feed_vni(&mut self, key: &str) -> Option<TelexEdit> {
        let mut it = key.chars();
        let ch = it.next()?;
        if it.next().is_some() {
            self.reset();
            return None;
        }
        if !ch.is_alphabetic() && !matches!(ch, '0'..='9') {
            self.reset();
            return None;
        }
        if ch.is_alphabetic() {
            self.word.push(ch);
            if self.word.chars().count() > 24 {
                self.word.clear();
            }
            self.last_undo = None;
            return None;
        }
        if self.word.is_empty() || self.escaped {
            self.reset();
            return None;
        }
        if let Some((uk, prev_word)) = self.last_undo.take() {
            if uk == ch {
                let mut restored = prev_word;
                restored.push(ch);
                let edit = diff_word(&self.word, &restored);
                self.word = restored;
                self.escaped = true;
                return Some(edit);
            }
        }
        let prev_word = self.word.clone();
        let mut chars: Vec<char> = self.word.chars().collect();
        let mut changed = false;
        match ch {
            '9' => {
                if let Some(pos) = chars.iter().rposition(|&c| c == 'd' || c == 'D') {
                    chars[pos] = if chars[pos].is_uppercase() { 'Đ' } else { 'đ' };
                    changed = true;
                }
            }
            '6' => {
                if let Some(pos) = chars.iter().rposition(|&c| decompose_vowel(c).is_some_and(|(b, _, _)| matches!(b, 'a' | 'e' | 'o'))) {
                    let (b, tone, upper) = decompose_vowel(chars[pos]).unwrap();
                    let nb = match b { 'a' => 'â', 'e' => 'ê', _ => 'ô' };
                    chars[pos] = compose_vowel(nb, tone, upper);
                    changed = true;
                }
            }
            '7' => {
                let mut uo_pos = None;
                for i in 0..chars.len().saturating_sub(1) {
                    if let (Some(('u', t0, u0)), Some(('o', t1, u1))) = (decompose_vowel(chars[i]), decompose_vowel(chars[i + 1])) {
                        uo_pos = Some((i, t0, u0, t1, u1));
                    }
                }
                if let Some((i, t0, u0, t1, u1)) = uo_pos {
                    chars[i] = compose_vowel('ư', t0, u0);
                    chars[i + 1] = compose_vowel('ơ', t1, u1);
                    changed = true;
                } else if let Some(pos) = chars.iter().rposition(|&c| decompose_vowel(c).is_some_and(|(b, _, _)| matches!(b, 'o' | 'u'))) {
                    let (b, tone, upper) = decompose_vowel(chars[pos]).unwrap();
                    chars[pos] = compose_vowel(if b == 'o' { 'ơ' } else { 'ư' }, tone, upper);
                    changed = true;
                }
            }
            '8' => {
                if let Some(pos) = chars.iter().rposition(|&c| decompose_vowel(c).is_some_and(|(b, _, _)| b == 'a')) {
                    let (_, tone, upper) = decompose_vowel(chars[pos]).unwrap();
                    chars[pos] = compose_vowel('ă', tone, upper);
                    changed = true;
                }
            }
            '0'..='5' => {
                let tone = (ch as u8 - b'0') as usize;
                if let Some(pos) = pick_tone_index(&chars) {
                    let old_tone = strip_tones(&mut chars);
                    if tone == 0 {
                        changed = old_tone != 0;
                    } else if old_tone != tone {
                        let (base, _, upper) = decompose_vowel(chars[pos]).unwrap();
                        chars[pos] = compose_vowel(base, tone, upper);
                        changed = true;
                    } else {
                        chars.push(ch);
                        let next: String = chars.into_iter().collect();
                        let edit = diff_word(&self.word, &next);
                        self.word = next;
                        self.escaped = true;
                        return Some(edit);
                    }
                }
            }
            _ => {}
        }
        if changed {
            if matches!(ch, '6' | '7' | '8') {
                let had_tone = strip_tones(&mut chars);
                if had_tone != 0 {
                    if let Some(pos) = pick_tone_index(&chars) {
                        let (base, _, upper) = decompose_vowel(chars[pos]).unwrap();
                        chars[pos] = compose_vowel(base, had_tone, upper);
                    }
                }
            }
            let next: String = chars.into_iter().collect();
            let edit = diff_word(&self.word, &next);
            self.word = next;
            if ch != '0' {
                self.last_undo = Some((ch, prev_word));
            }
            return Some(edit);
        }
        self.reset();
        None
    }
}

/// Built-in Android/Gboard-style downloadable keyboard language packs (0 idle RAM).
pub struct KbdLangSpec {
    pub code: &'static str,
    pub name: &'static str,
    pub sub: &'static str,
    pub short: &'static str,
    pub row1: &'static [&'static str],
    pub row2: &'static [&'static str],
    pub row3: &'static [&'static str],
}

const QWERTY_1: &[&str] = &["q", "w", "e", "r", "t", "y", "u", "i", "o", "p"];
const QWERTY_2: &[&str] = &["a", "s", "d", "f", "g", "h", "j", "k", "l"];
const QWERTY_3: &[&str] = &["z", "x", "c", "v", "b", "n", "m"];

pub const KBD_LANGS: &[KbdLangSpec] = &[
    KbdLangSpec { code: "en", name: "English", sub: "QWERTY", short: "EN", row1: QWERTY_1, row2: QWERTY_2, row3: QWERTY_3 },
    KbdLangSpec { code: "vi", name: "Tiếng Việt (Telex)", sub: "aa→â, aw→ă, dd→đ, s/f/r/x/j", short: "VI", row1: QWERTY_1, row2: QWERTY_2, row3: QWERTY_3 },
    KbdLangSpec { code: "vi_vni", name: "Tiếng Việt (VNI)", sub: "1-5 dấu, 6=^, 7=ơư, 8=ă, 9=đ", short: "VNI", row1: QWERTY_1, row2: QWERTY_2, row3: QWERTY_3 },
    KbdLangSpec {
        code: "fr", name: "Français", sub: "AZERTY", short: "FR",
        row1: &["a", "z", "e", "r", "t", "y", "u", "i", "o", "p"],
        row2: &["q", "s", "d", "f", "g", "h", "j", "k", "l", "m"],
        row3: &["w", "x", "c", "v", "b", "n"],
    },
    KbdLangSpec {
        code: "de", name: "Deutsch", sub: "QWERTZ", short: "DE",
        row1: &["q", "w", "e", "r", "t", "z", "u", "i", "o", "p", "ü"],
        row2: &["a", "s", "d", "f", "g", "h", "j", "k", "l", "ö", "ä"],
        row3: &["y", "x", "c", "v", "b", "n", "m"],
    },
    KbdLangSpec {
        code: "es", name: "Español", sub: "QWERTY + ñ", short: "ES",
        row1: QWERTY_1,
        row2: &["a", "s", "d", "f", "g", "h", "j", "k", "l", "ñ"],
        row3: QWERTY_3,
    },
    KbdLangSpec {
        code: "ru", name: "Русский", sub: "ЙЦУКЕН", short: "RU",
        row1: &["й", "ц", "у", "к", "е", "н", "г", "ш", "щ", "з", "х"],
        row2: &["ф", "ы", "в", "а", "п", "р", "о", "л", "д", "ж", "э"],
        row3: &["я", "ч", "с", "м", "и", "т", "ь", "б", "ю"],
    },
    KbdLangSpec { code: "ja", name: "Japanese (Romaji)", sub: "Romaji -> Hiragana", short: "JA", row1: QWERTY_1, row2: QWERTY_2, row3: QWERTY_3 },
    KbdLangSpec {
        code: "ko", name: "Korean (2-Beolsik)", sub: "Hangul composer", short: "KO",
        row1: &["ㅂ", "ㅈ", "ㄷ", "ㄱ", "ㅅ", "ㅛ", "ㅕ", "ㅑ", "ㅐ", "ㅔ"],
        row2: &["ㅁ", "ㄴ", "ㅇ", "ㄹ", "ㅎ", "ㅗ", "ㅓ", "ㅏ", "ㅣ"],
        row3: &["ㅋ", "ㅌ", "ㅊ", "ㅍ", "ㅠ", "ㅜ", "ㅡ"],
    },
];

pub fn kbd_spec(code: &str) -> &'static KbdLangSpec {
    KBD_LANGS.iter().find(|s| s.code == code).unwrap_or(&KBD_LANGS[0])
}

/// Compact Romaji -> Hiragana live IME for Japanese keyboard mode.
#[derive(Clone, Default)]
pub struct RomajiState {
    buf: String,
}

const ROMAJI_TABLE: &[(&str, &str)] = &[
    ("kya", "きゃ"), ("kyu", "きゅ"), ("kyo", "きょ"), ("sha", "しゃ"), ("shu", "しゅ"), ("sho", "しょ"),
    ("cha", "ちゃ"), ("chu", "ちゅ"), ("cho", "ちょ"), ("nya", "にゃ"), ("nyu", "にゅ"), ("nyo", "にょ"),
    ("hya", "ひゃ"), ("hyu", "ひゅ"), ("hyo", "ひょ"), ("mya", "みゃ"), ("myu", "みゅ"), ("myo", "みょ"),
    ("rya", "りゃ"), ("ryu", "りゅ"), ("ryo", "りょ"), ("gya", "ぎゃ"), ("gyu", "ぎゅ"), ("gyo", "ぎょ"),
    ("ja", "じゃ"), ("ju", "じゅ"), ("jo", "じょ"), ("bya", "びゃ"), ("byu", "びゅ"), ("byo", "びょ"),
    ("pya", "ぴゃ"), ("pyu", "ぴゅ"), ("pyo", "ぴょ"), ("shi", "し"), ("chi", "ち"), ("tsu", "つ"),
    ("ka", "か"), ("ki", "き"), ("ku", "く"), ("ke", "け"), ("ko", "こ"),
    ("sa", "さ"), ("si", "し"), ("su", "す"), ("se", "せ"), ("so", "そ"),
    ("ta", "た"), ("ti", "ち"), ("tu", "つ"), ("te", "て"), ("to", "と"),
    ("na", "な"), ("ni", "に"), ("nu", "ぬ"), ("ne", "ね"), ("no", "の"),
    ("ha", "は"), ("hi", "ひ"), ("fu", "ふ"), ("hu", "ふ"), ("he", "へ"), ("ho", "ほ"),
    ("ma", "ま"), ("mi", "み"), ("mu", "む"), ("me", "め"), ("mo", "も"),
    ("ya", "や"), ("yu", "ゆ"), ("yo", "よ"),
    ("ra", "ら"), ("ri", "り"), ("ru", "る"), ("re", "れ"), ("ro", "ろ"),
    ("wa", "わ"), ("wo", "を"), ("nn", "ん"),
    ("ga", "が"), ("gi", "ぎ"), ("gu", "ぐ"), ("ge", "げ"), ("go", "ご"),
    ("za", "ざ"), ("ji", "じ"), ("zi", "じ"), ("zu", "ず"), ("ze", "ぜ"), ("zo", "ぞ"),
    ("da", "だ"), ("di", "ぢ"), ("du", "づ"), ("de", "で"), ("do", "ど"),
    ("ba", "ば"), ("bi", "び"), ("bu", "ぶ"), ("be", "べ"), ("bo", "ぼ"),
    ("pa", "ぱ"), ("pi", "ぴ"), ("pu", "ぷ"), ("pe", "ぺ"), ("po", "ぽ"),
    ("a", "あ"), ("i", "い"), ("u", "う"), ("e", "え"), ("o", "お"),
];

impl RomajiState {
    pub fn reset(&mut self) { self.buf.clear(); }
    pub fn backspace(&mut self) { self.buf.pop(); }
    pub fn feed(&mut self, key: &str) -> Option<TelexEdit> {
        let mut it = key.chars();
        let ch = it.next()?;
        if it.next().is_some() || !ch.is_ascii_alphabetic() {
            self.reset();
            return None;
        }
        let lc = ch.to_ascii_lowercase();
        let prev_len = self.buf.chars().count();
        self.buf.push(lc);
        // Double consonant (except n) -> small tsu 'っ' + keep 2nd consonant
        let bs: Vec<char> = self.buf.chars().collect();
        if bs.len() == 2 && bs[0] == bs[1] && !matches!(bs[0], 'a' | 'i' | 'u' | 'e' | 'o' | 'n') {
            self.buf = bs[1].to_string();
            return Some(TelexEdit { backspaces: prev_len, insert: format!("っ{}", bs[1]) });
        }
        // 'n' followed by non-vowel/non-y/non-n -> 'ん' + new char
        if bs.len() == 2 && bs[0] == 'n' && !matches!(bs[1], 'a' | 'i' | 'u' | 'e' | 'o' | 'y' | 'n') {
            self.buf = bs[1].to_string();
            return Some(TelexEdit { backspaces: prev_len, insert: format!("ん{}", bs[1]) });
        }
        if let Some((_, kana)) = ROMAJI_TABLE.iter().find(|(r, _)| *r == self.buf.as_str()) {
            self.buf.clear();
            return Some(TelexEdit { backspaces: prev_len, insert: (*kana).to_string() });
        }
        if !ROMAJI_TABLE.iter().any(|(r, _)| r.starts_with(self.buf.as_str())) {
            self.buf = lc.to_string();
            if let Some((_, kana)) = ROMAJI_TABLE.iter().find(|(r, _)| *r == self.buf.as_str()) {
                self.buf.clear();
                return Some(TelexEdit { backspaces: 0, insert: (*kana).to_string() });
            }
        }
        None
    }
}

/// Compact Korean 2-Beolsik Hangul syllable composer (Jamo -> Unicode AC00..D7A3).
#[derive(Clone, Default)]
pub struct HangulState {
    cho: Option<usize>,
    jung: Option<usize>,
    jong: Option<usize>,
}

const CHO: [char; 19] = ['ㄱ','ㄲ','ㄴ','ㄷ','ㄸ','ㄹ','ㅁ','ㅂ','ㅃ','ㅅ','ㅆ','ㅇ','ㅈ','ㅉ','ㅊ','ㅋ','ㅌ','ㅍ','ㅎ'];
const JUNG: [char; 21] = ['ㅏ','ㅐ','ㅑ','ㅒ','ㅓ','ㅔ','ㅕ','ㅖ','ㅗ','ㅘ','ㅙ','ㅚ','ㅛ','ㅜ','ㅝ','ㅞ','ㅟ','ㅠ','ㅡ','ㅢ','ㅣ'];
const JONG: [char; 28] = ['\0','ㄱ','ㄲ','ㄳ','ㄴ','ㄵ','ㄶ','ㄷ','ㄹ','ㄺ','ㄻ','ㄼ','ㄽ','ㄾ','ㄿ','ㅀ','ㅁ','ㅂ','ㅄ','ㅅ','ㅆ','ㅇ','ㅈ','ㅊ','ㅋ','ㅌ','ㅍ','ㅎ'];

impl HangulState {
    pub fn reset(&mut self) { self.cho = None; self.jung = None; self.jong = None; }
    fn compose(&self) -> Option<char> {
        match (self.cho, self.jung, self.jong) {
            (Some(c), Some(v), f) => char::from_u32(0xAC00 + (c as u32 * 21 + v as u32) * 28 + f.unwrap_or(0) as u32),
            (Some(c), None, _) => Some(CHO[c]),
            _ => None,
        }
    }
    pub fn backspace(&mut self) -> Option<TelexEdit> {
        if self.jong.is_some() {
            self.jong = None;
            return self.compose().map(|ch| TelexEdit { backspaces: 1, insert: ch.to_string() });
        }
        if self.jung.is_some() {
            self.jung = None;
            return self.compose().map(|ch| TelexEdit { backspaces: 1, insert: ch.to_string() });
        }
        self.reset();
        None
    }
    pub fn feed(&mut self, key: &str) -> Option<TelexEdit> {
        let mut it = key.chars();
        let ch = it.next()?;
        if it.next().is_some() {
            self.reset();
            return None;
        }
        let is_c = CHO.iter().position(|&x| x == ch);
        let is_v = JUNG.iter().position(|&x| x == ch);
        if is_c.is_none() && is_v.is_none() {
            self.reset();
            return None;
        }
        if let Some(v) = is_v {
            if self.cho.is_some() && self.jung.is_none() {
                self.jung = Some(v);
                return Some(TelexEdit { backspaces: 1, insert: self.compose()?.to_string() });
            }
            if let Some(f) = self.jong.take() {
                let prev = self.compose()?;
                let fch = JONG[f];
                if let Some(nc) = CHO.iter().position(|&x| x == fch) {
                    self.cho = Some(nc);
                    self.jung = Some(v);
                    self.jong = None;
                    let cur = self.compose()?;
                    return Some(TelexEdit { backspaces: 1, insert: format!("{prev}{cur}") });
                }
            }
            self.reset();
            return None;
        }
        if let Some(c) = is_c {
            if self.cho.is_some() && self.jung.is_some() && self.jong.is_none() {
                if let Some(f) = JONG.iter().position(|&x| x == ch) {
                    self.jong = Some(f);
                    return Some(TelexEdit { backspaces: 1, insert: self.compose()?.to_string() });
                }
            }
            self.cho = Some(c);
            self.jung = None;
            self.jong = None;
            return None;
        }
        None
    }
}

/// Unified multi-language IME dispatcher for Cheip OS keyboard.
#[derive(Clone, Default)]
pub struct ImeEngine {
    telex: TelexState,
    romaji: RomajiState,
    hangul: HangulState,
}

impl ImeEngine {
    pub fn new() -> Self { Self::default() }
    pub fn reset(&mut self) {
        self.telex.reset();
        self.romaji.reset();
        self.hangul.reset();
    }
    pub fn backspace(&mut self, lang: &str) -> Option<TelexEdit> {
        match lang {
            "vi" | "vi_vni" => { self.telex.backspace(); None }
            "ja" => { self.romaji.backspace(); None }
            "ko" => self.hangul.backspace(),
            _ => None,
        }
    }
    pub fn feed(&mut self, lang: &str, key: &str) -> Option<TelexEdit> {
        match lang {
            "vi" => self.telex.feed(key),
            "vi_vni" => self.telex.feed_vni(key),
            "ja" => self.romaji.feed(key),
            "ko" => self.hangul.feed(key),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn type_lang(lang: &str, s: &str) -> String {
        let mut ime = ImeEngine::new();
        let mut out = String::new();
        for ch in s.chars() {
            let mut buf = [0u8; 4];
            let ks = ch.encode_utf8(&mut buf);
            if let Some(ed) = ime.feed(lang, ks) {
                for _ in 0..ed.backspaces {
                    out.pop();
                }
                out.push_str(&ed.insert);
            } else {
                out.push(ch);
            }
        }
        out
    }

    fn type_str(s: &str) -> String {
        type_lang("vi", s)
    }

    #[test]
    fn basic_vietnamese_words() {
        assert_eq!(type_str("Tieengs Vieetj"), "Tiếng Việt");
        assert_eq!(type_str("dduowcj"), "được");
        assert_eq!(type_str("nguowif"), "người");
        assert_eq!(type_str("hoaf"), "hoà");
        assert_eq!(type_str("thuyr"), "thuỷ");
        assert_eq!(type_str("xin chaof"), "xin chào");
        assert_eq!(type_str("aws"), "ắ");
        assert_eq!(type_str("DD"), "Đ");
        assert_eq!(type_str("cuar"), "của");
        assert_eq!(type_str("nuowcs"), "nước");
        assert_eq!(type_str("quoocs"), "quốc");
        assert_eq!(type_str("gif"), "gì");
        assert_eq!(type_str("giuwax"), "giữa");
    }

    #[test]
    fn tone_clear_and_english_undo() {
        assert_eq!(type_str("vieetjz"), "viêt");
        assert_eq!(type_str("seee"), "see");
        assert_eq!(type_str("boook"), "book");
        assert_eq!(type_str("addd"), "add");
        assert_eq!(type_str("classs"), "class");
        assert_eq!(type_str("cofffee"), "coffee");
        assert_eq!(type_str("classs vieetj"), "class việt");
    }

    #[test]
    fn vni_romaji_and_hangul_imes() {
        assert_eq!(type_lang("vi_vni", "Tie6ng1 Vie6t5"), "Tiếng Việt");
        assert_eq!(type_lang("vi_vni", "d9u7o7c5"), "được");
        assert_eq!(type_lang("ja", "konnnichiha"), "こんにちは");
        assert_eq!(type_lang("ja", "konnnichiwa"), "こんにちわ");
        assert_eq!(type_lang("ko", "ㅎㅏㄴㄱㅡㄹ"), "한글");
        assert!(KBD_LANGS.len() >= 9);
    }
}
