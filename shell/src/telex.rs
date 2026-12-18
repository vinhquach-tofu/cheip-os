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
}

#[cfg(test)]
mod tests {
    use super::*;

    fn type_str(s: &str) -> String {
        let mut st = TelexState::new();
        let mut out = String::new();
        for ch in s.chars() {
            let mut buf = [0u8; 4];
            let ks = ch.encode_utf8(&mut buf);
            if let Some(ed) = st.feed(ks) {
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
        // Double-key undo for English words
        assert_eq!(type_str("seee"), "see");
        assert_eq!(type_str("boook"), "book");
        assert_eq!(type_str("addd"), "add");
        assert_eq!(type_str("classs"), "class");
        assert_eq!(type_str("cofffee"), "coffee");
        assert_eq!(type_str("classs vieetj"), "class việt");
    }
}
