//! Latin letters under lyrics written in another script.
//!
//! Korean follows Revised Romanization with the sound changes of the spoken
//! word (같이 is "gachi"), Japanese reads its kanji through the IPADIC
//! dictionary built into the binary, and every other script is transliterated
//! letter by letter. Lines already in Latin letters get nothing.

use std::sync::OnceLock;

use crate::lyrics::Lyrics;

/// Gives each line of `lyrics` its romanization, when it needs one.
pub fn lyrics(lyrics: &mut Lyrics) {
    // Kanji with no kana anywhere in the song are Chinese, not Japanese.
    let japanese = lyrics.lines.iter().any(|line| line.text.chars().any(is_kana));
    for line in &mut lyrics.lines {
        // An older romanization script appended its own line; keep the words.
        if let Some((words, _)) = line.text.split_once('\n') {
            line.text = words.to_string();
        }
        line.romanized = line_text(&line.text, japanese);
    }
}

/// The Latin reading of one line, or `None` when it is already readable.
pub fn line_text(text: &str, japanese: bool) -> Option<String> {
    if !text.chars().any(needs_romanization) {
        return None;
    }
    let latin = if japanese && text.chars().any(is_japanese) {
        japanese::romanize(text)
    } else {
        other(text)
    };
    let latin = tidy(&latin);
    (!latin.is_empty() && latin != text).then_some(latin)
}

/// A letter outside the Latin script.
fn needs_romanization(c: char) -> bool {
    c.is_alphabetic() && !is_latin(c)
}

fn is_latin(c: char) -> bool {
    c.is_ascii()
        || matches!(c,
            '\u{00C0}'..='\u{024F}' // Latin-1 Supplement and Latin Extended-A and -B
            | '\u{0250}'..='\u{02AF}' // IPA
            | '\u{1E00}'..='\u{1EFF}' // Latin Extended Additional (Vietnamese)
            | '\u{2C60}'..='\u{2C7F}'
            | '\u{A720}'..='\u{A7FF}'
            | '\u{FF21}'..='\u{FF3A}'
            | '\u{FF41}'..='\u{FF5A}')
}

fn is_kana(c: char) -> bool {
    matches!(c, '\u{3041}'..='\u{309F}' | '\u{30A1}'..='\u{30FA}' | '\u{31F0}'..='\u{31FF}')
}

fn is_japanese(c: char) -> bool {
    is_kana(c) || is_han(c) || c == '々' || c == 'ー'
}

fn is_han(c: char) -> bool {
    matches!(c, '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}')
}

fn is_hangul(c: char) -> bool {
    matches!(c, '\u{AC00}'..='\u{D7A3}')
}

/// Korean words by their sounds, everything else letter by letter; Latin
/// text and punctuation stay as they are.
fn other(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    let mut chars = text.chars().peekable();
    while let Some(&c) = chars.peek() {
        if is_hangul(c) {
            let mut word = String::new();
            while let Some(&c) = chars.peek().filter(|c| is_hangul(**c)) {
                word.push(c);
                chars.next();
            }
            out.push_str(&korean::romanize_word(&word));
            continue;
        }
        chars.next();
        if needs_romanization(c) || is_han(c) {
            match deunicode::deunicode_char(c) {
                // Chinese characters come back capitalised with a space after.
                Some(latin) if is_han(c) => {
                    if !out.is_empty() && !out.ends_with(' ') {
                        out.push(' ');
                    }
                    out.push_str(&latin.to_lowercase());
                }
                Some(latin) => out.push_str(latin),
                None => out.push(c),
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// One space between words, and none inside brackets or before punctuation.
fn tidy(text: &str) -> String {
    let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = String::with_capacity(joined.len());
    for c in joined.chars() {
        if matches!(c, ',' | '.' | '!' | '?' | ')' | ']' | ':' | ';') && out.ends_with(' ') {
            out.pop();
        }
        if c == ' ' && (out.ends_with('(') || out.ends_with('[')) {
            continue;
        }
        out.push(c);
    }
    out.trim().to_string()
}

mod korean {
    const ONSETS: [char; 19] = [
        'ㄱ', 'ㄲ', 'ㄴ', 'ㄷ', 'ㄸ', 'ㄹ', 'ㅁ', 'ㅂ', 'ㅃ', 'ㅅ', 'ㅆ', 'ㅇ', 'ㅈ', 'ㅉ', 'ㅊ', 'ㅋ', 'ㅌ',
        'ㅍ', 'ㅎ',
    ];
    const ONSET_LATIN: [&str; 19] = [
        "g", "kk", "n", "d", "tt", "r", "m", "b", "pp", "s", "ss", "", "j", "jj", "ch", "k", "t",
        "p", "h",
    ];
    const VOWEL_LATIN: [&str; 21] = [
        "a", "ae", "ya", "yae", "eo", "e", "yeo", "ye", "o", "wa", "wae", "oe", "yo", "u", "wo",
        "we", "wi", "yu", "eu", "ui", "i",
    ];
    /// `None` is a syllable without a final consonant.
    const CODAS: [Option<char>; 28] = [
        None,
        Some('ㄱ'),
        Some('ㄲ'),
        Some('ㄳ'),
        Some('ㄴ'),
        Some('ㄵ'),
        Some('ㄶ'),
        Some('ㄷ'),
        Some('ㄹ'),
        Some('ㄺ'),
        Some('ㄻ'),
        Some('ㄼ'),
        Some('ㄽ'),
        Some('ㄾ'),
        Some('ㄿ'),
        Some('ㅀ'),
        Some('ㅁ'),
        Some('ㅂ'),
        Some('ㅄ'),
        Some('ㅅ'),
        Some('ㅆ'),
        Some('ㅇ'),
        Some('ㅈ'),
        Some('ㅊ'),
        Some('ㅋ'),
        Some('ㅌ'),
        Some('ㅍ'),
        Some('ㅎ'),
    ];

    struct Syllable {
        onset: char,
        vowel: usize,
        coda: Option<char>,
    }

    /// The two letters a double final consonant is made of.
    fn cluster(coda: char) -> Option<(char, char)> {
        Some(match coda {
            'ㄳ' => ('ㄱ', 'ㅅ'),
            'ㄵ' => ('ㄴ', 'ㅈ'),
            'ㄶ' => ('ㄴ', 'ㅎ'),
            'ㄺ' => ('ㄹ', 'ㄱ'),
            'ㄻ' => ('ㄹ', 'ㅁ'),
            'ㄼ' => ('ㄹ', 'ㅂ'),
            'ㄽ' => ('ㄹ', 'ㅅ'),
            'ㄾ' => ('ㄹ', 'ㅌ'),
            'ㄿ' => ('ㄹ', 'ㅍ'),
            'ㅀ' => ('ㄹ', 'ㅎ'),
            'ㅄ' => ('ㅂ', 'ㅅ'),
            _ => return None,
        })
    }

    /// How a final consonant sounds when no vowel follows it.
    fn closed(coda: char) -> char {
        match coda {
            'ㄲ' | 'ㅋ' | 'ㄳ' | 'ㄺ' => 'ㄱ',
            'ㄵ' | 'ㄶ' => 'ㄴ',
            'ㅅ' | 'ㅆ' | 'ㅈ' | 'ㅊ' | 'ㅌ' | 'ㅎ' => 'ㄷ',
            'ㄼ' | 'ㄽ' | 'ㄾ' | 'ㅀ' => 'ㄹ',
            'ㄻ' => 'ㅁ',
            'ㅍ' | 'ㄿ' | 'ㅄ' => 'ㅂ',
            other => other,
        }
    }

    fn aspirated(c: char) -> Option<char> {
        Some(match c {
            'ㄱ' => 'ㅋ',
            'ㄷ' => 'ㅌ',
            'ㅂ' => 'ㅍ',
            'ㅈ' => 'ㅊ',
            _ => return None,
        })
    }

    fn nasal(c: char) -> char {
        match c {
            'ㄱ' => 'ㅇ',
            'ㄷ' => 'ㄴ',
            'ㅂ' => 'ㅁ',
            other => other,
        }
    }

    /// A final consonant and the next syllable's first, after the sound
    /// changes between them.
    fn join(coda: Option<char>, onset: char, vowel: usize) -> (Option<char>, char) {
        let Some(coda) = coda else {
            return (None, onset);
        };
        let (head, tail) = match cluster(coda) {
            Some((head, tail)) => (Some(head), tail),
            None => (None, coda),
        };
        // ㅣ and ㅕ, before which ㄷ and ㅌ turn into ㅈ and ㅊ.
        let palatal = matches!(vowel, 20 | 6);

        if onset == 'ㅇ' {
            if tail == 'ㅇ' {
                return (Some(coda), onset);
            }
            if tail == 'ㅎ' {
                // 좋아 joa, 않아 ana
                return match head {
                    Some(head) => (None, head),
                    None => (None, 'ㅇ'),
                };
            }
            let tail = match (tail, palatal) {
                ('ㄷ', true) => 'ㅈ', // 굳이 guji
                ('ㅌ', true) => 'ㅊ', // 같이 gachi
                (tail, _) => tail,
            };
            return (head, tail);
        }

        if tail == 'ㅎ' {
            if let Some(hard) = aspirated(onset) {
                return (head, hard); // 좋다 jota
            }
            if onset == 'ㅅ' {
                return (head, 'ㅆ');
            }
            if onset == 'ㄴ' && head.is_none() {
                return (Some('ㄴ'), 'ㄴ');
            }
        } else if onset == 'ㅎ' && !matches!(tail, 'ㄴ' | 'ㄹ' | 'ㅁ' | 'ㅇ') {
            if tail == 'ㄷ' && palatal {
                return (head, 'ㅊ'); // 닫혀 dachyeo
            }
            let sound = if aspirated(tail).is_some() { tail } else { closed(tail) };
            return (head, aspirated(sound).unwrap_or(onset)); // 못해 motae
        }

        let mut coda = closed(coda);
        let mut onset = onset;
        if onset == 'ㄹ' && !matches!(coda, 'ㄴ' | 'ㄹ') {
            onset = 'ㄴ'; // 종로 jongno
        }
        if matches!(onset, 'ㄴ' | 'ㅁ') {
            coda = nasal(coda); // 합니다 hamnida
        }
        if (coda == 'ㄴ' && onset == 'ㄹ') || (coda == 'ㄹ' && onset == 'ㄴ') {
            coda = 'ㄹ'; // 신라 silla
            onset = 'ㄹ';
        }
        (Some(coda), onset)
    }

    fn coda_latin(coda: Option<char>) -> &'static str {
        match coda {
            Some('ㄱ') => "k",
            Some('ㄴ') => "n",
            Some('ㄷ') => "t",
            Some('ㄹ') => "l",
            Some('ㅁ') => "m",
            Some('ㅂ') => "p",
            Some('ㅇ') => "ng",
            _ => "",
        }
    }

    /// One run of Hangul syllables.
    pub fn romanize_word(word: &str) -> String {
        let mut syllables: Vec<Syllable> = word
            .chars()
            .map(|c| {
                let code = c as u32 - 0xAC00;
                Syllable {
                    onset: ONSETS[(code / 588) as usize],
                    vowel: (code % 588 / 28) as usize,
                    coda: CODAS[(code % 28) as usize],
                }
            })
            .collect();
        for i in 1..syllables.len() {
            let (coda, onset) = join(syllables[i - 1].coda, syllables[i].onset, syllables[i].vowel);
            syllables[i - 1].coda = coda;
            syllables[i].onset = onset;
        }
        if let Some(last) = syllables.last_mut() {
            last.coda = last.coda.map(closed);
        }

        let mut out = String::new();
        let mut before = None;
        for syllable in &syllables {
            if before == Some('ㄹ') && syllable.onset == 'ㄹ' {
                out.push('l');
            } else {
                let index = ONSETS.iter().position(|&o| o == syllable.onset).unwrap_or(11);
                out.push_str(ONSET_LATIN[index]);
            }
            out.push_str(VOWEL_LATIN[syllable.vowel]);
            out.push_str(coda_latin(syllable.coda));
            before = syllable.coda;
        }
        out
    }
}

mod japanese {
    use std::borrow::Cow;

    use lindera::dictionary::load_dictionary;
    use lindera::mode::Mode;
    use lindera::segmenter::Segmenter;

    use super::OnceLock;

    /// The dictionary is tens of megabytes once loaded, so it waits for the
    /// first Japanese song.
    fn segmenter() -> Option<&'static Segmenter> {
        static SEGMENTER: OnceLock<Option<Segmenter>> = OnceLock::new();
        SEGMENTER
            .get_or_init(|| match load_dictionary("embedded://ipadic") {
                Ok(dictionary) => Some(Segmenter::new(Mode::Normal, dictionary, None)),
                Err(error) => {
                    log::warn!("Japanese dictionary unavailable: {error}");
                    None
                }
            })
            .as_ref()
    }

    /// Each space-separated part on its own, so the lyric's spaces stay.
    pub fn romanize(text: &str) -> String {
        text.split_whitespace()
            .map(romanize_part)
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn romanize_part(part: &str) -> String {
        let Some(segmenter) = segmenter() else {
            return wana_kana::to_romaji::to_romaji(part);
        };
        let Ok(mut tokens) = segmenter.segment(Cow::Borrowed(part)) else {
            return wana_kana::to_romaji::to_romaji(part);
        };
        // Words, each a run of kana: an ending, an auxiliary or a small っ
        // joins the word before it, so 飲んだ is "nonda" and 見て is "mite".
        let mut words: Vec<String> = Vec::new();
        let mut join_next = false;
        let mut before = String::new();
        for token in tokens.iter_mut() {
            let surface = token.surface.to_string();
            let details = token.details();
            let pos = details.first().copied().unwrap_or("*");
            let sub = details.get(1).copied().unwrap_or("*");
            // だ after a noun is its own word: 大好きだった is "daisuki datta".
            let after_verb = matches!(before.as_str(), "動詞" | "形容詞" | "助動詞");
            let reading = match (pos, surface.as_str()) {
                ("助詞", "は") => "ワ".to_string(),
                ("助詞", "へ") => "エ".to_string(),
                _ => details
                    .get(7)
                    .filter(|reading| **reading != "*" && !reading.is_empty())
                    .map_or_else(|| surface.clone(), |reading| (*reading).to_string()),
            };
            let attaches = join_next
                || ((pos == "助動詞" || sub == "接続助詞") && after_verb)
                || sub == "接尾"
                || pos == "記号";
            match words.last_mut() {
                Some(word) if attaches => word.push_str(&reading),
                _ => words.push(reading),
            }
            before = pos.to_string();
            join_next = words
                .last()
                .is_some_and(|word| word.ends_with('ッ') || word.ends_with('っ'));
        }
        words
            .iter()
            .map(|word| wana_kana::to_romaji::to_romaji(word))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn korean_follows_how_words_sound() {
        for (hangul, latin) in [
            ("같이", "gachi"),
            ("좋다", "jota"),
            ("좋아", "joa"),
            ("한국말", "hangungmal"),
            ("신라", "silla"),
            ("종로", "jongno"),
            ("독립", "dongnip"),
            ("못해", "motae"),
            ("없어", "eopseo"),
            ("읽어", "ilgeo"),
            ("않아", "ana"),
            ("잃어", "ireo"),
            ("사랑해", "saranghae"),
            ("괜찮아", "gwaenchana"),
            ("있었어", "isseosseo"),
            ("앉아", "anja"),
            ("붙여", "buchyeo"),
            ("합니다", "hamnida"),
            ("설날", "seollal"),
            ("입학", "ipak"),
            ("안녕하세요", "annyeonghaseyo"),
            ("굳이", "guji"),
            ("닫혀", "dachyeo"),
            ("값", "gap"),
            ("부엌", "bueok"),
            ("좋네", "jonne"),
            ("많다", "manta"),
            ("싫은", "sireun"),
            ("국물", "gungmul"),
            ("먹는", "meongneun"),
            ("전화", "jeonhwa"),
            ("밖에", "bakke"),
        ] {
            assert_eq!(korean::romanize_word(hangul), latin, "{hangul}");
        }
        assert_eq!(
            line_text("하늘을 봐 oh", false).as_deref(),
            Some("haneureul bwa oh")
        );
    }

    #[test]
    fn latin_lines_need_nothing() {
        assert_eq!(line_text("Je t'aime, mon amour", false), None);
        assert_eq!(line_text("Tiếng Việt", false), None);
        assert_eq!(line_text("♪", false), None);
    }

    #[test]
    fn other_scripts_are_spelled_in_latin_letters() {
        assert_eq!(line_text("北京", false).as_deref(), Some("bei jing"));
        assert_eq!(line_text("Привет, мир", false).as_deref(), Some("Privet, mir"));
    }

    #[test]
    fn japanese_reads_its_kanji() {
        assert_eq!(
            line_text("君のことが大好きだった", true).as_deref(),
            Some("kimi no koto ga daisuki datta")
        );
        assert_eq!(
            line_text("今日は東京へ行きます", true).as_deref(),
            Some("kyou wa toukyou e ikimasu")
        );
        assert_eq!(
            line_text("ありがとう、さよなら yeah", true).as_deref(),
            Some("arigatou, sayonara yeah")
        );
    }

    #[test]
    fn an_older_scripts_second_line_is_dropped() {
        let mut found = Lyrics {
            lines: vec![crate::lyrics::Line {
                at_ms: Some(0),
                text: "사랑해\n(saranghae)".into(),
                romanized: None,
            }],
            synced: true,
            instrumental: false,
        };
        lyrics(&mut found);
        assert_eq!(found.lines[0].text, "사랑해");
        assert_eq!(found.lines[0].romanized.as_deref(), Some("saranghae"));
    }
}
