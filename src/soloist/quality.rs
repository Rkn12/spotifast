use std::path::Path;

pub const LEVELS: [u8; 4] = [2, 3, 4, 5];

/// Centre frequencies of the six equalizer bands, in hertz, low to high.
pub const EQ_BANDS_HZ: [f32; 6] = [60.0, 150.0, 400.0, 1_000.0, 2_400.0, 15_000.0];

/// Gain limit of each equalizer band, in decibels, in either direction.
pub const EQ_RANGE_DB: f32 = 12.0;

/// Spotify's own equalizer state, as stored in its prefs file.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Equalizer {
    /// Whether the equalizer is switched on.
    pub on: bool,
    /// Gain of each band in decibels, in the order of `EQ_BANDS_HZ`.
    pub bands_db: [f32; 6],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prefs {
    pub quality: Option<u8>,
    pub normalize: bool,
    /// `None` where Spotifast does its own equalizing, which writes no equalizer keys.
    pub equalizer: Option<Equalizer>,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            quality: None,
            normalize: true,
            equalizer: None,
        }
    }
}

impl Prefs {
    fn entries(&self) -> [(&'static str, Option<String>); 10] {
        let quality = self
            .quality
            .filter(|level| LEVELS.contains(level))
            .map(|level| level.to_string());
        let equalizer = self.equalizer;
        let gain = |band: usize| equalizer.map(|eq| stored_gain(eq.bands_db[band]).to_string());
        [
            ("audio.play_bitrate_enumeration", quality.clone()),
            ("audio.play_bitrate_non_metered_enumeration", quality),
            ("audio.normalize_v2", Some(self.normalize.to_string())),
            ("audio.equalizer_v2", equalizer.map(|eq| eq.on.to_string())),
            ("audio.equalizer.low_shelf_gain_v2", gain(0)),
            ("audio.equalizer.low_peak_gain_v2", gain(1)),
            ("audio.equalizer.low_mid_peak_gain_v2", gain(2)),
            ("audio.equalizer.high_mid_peak_gain_v2", gain(3)),
            ("audio.equalizer.high_peak_gain_v2", gain(4)),
            ("audio.equalizer.high_shelf_gain_v2", gain(5)),
        ]
    }
}

/// Converts a gain in decibels to Spotify's signed fraction of `i32::MAX`, full scale being `EQ_RANGE_DB`.
fn stored_gain(db: f32) -> i32 {
    if !db.is_finite() {
        return 0;
    }
    let db = f64::from(db.clamp(-EQ_RANGE_DB, EQ_RANGE_DB));
    (db / f64::from(EQ_RANGE_DB) * f64::from(i32::MAX)).round() as i32
}

pub fn apply(data: &Path, prefs: &Prefs) {
    let settings = data.join("settings");
    if std::fs::create_dir_all(&settings).is_err() {
        return;
    }
    let users = std::fs::read_dir(settings.join("Users"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|user| user.path().join("prefs"))
        .filter(|path| path.is_file());
    for path in std::iter::once(settings.join("prefs")).chain(users) {
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(_) => continue,
        };
        let updated = with_prefs(&text, prefs);
        if updated == text {
            continue;
        }
        let staged = path.with_extension("spotifast");
        if let Err(error) =
            std::fs::write(&staged, updated).and_then(|()| std::fs::rename(&staged, &path))
        {
            log::warn!("Couldn't write Soloist's playback preferences: {error}");
        }
    }
}

fn with_prefs(text: &str, prefs: &Prefs) -> String {
    let entries = prefs.entries();
    let owned = |line: &str| {
        entries.iter().any(|(key, _)| {
            line.strip_prefix(key)
                .is_some_and(|rest| rest.starts_with('='))
        })
    };
    let mut kept: String = text
        .lines()
        .filter(|line| !owned(line))
        .flat_map(|line| [line, "\n"])
        .collect();
    for (key, value) in &entries {
        if let Some(value) = value {
            kept.push_str(&format!("{key}={value}\n"));
        }
    }
    kept
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stream {
    pub uri: String,
    pub codec: String,
    pub bitrate: u32,
    pub average_bitrate: u32,
    pub sample_rate: u32,
    pub sample_format: String,
    pub output: String,
    pub normalization: String,
    pub gain_db: Option<f32>,
}

impl Stream {
    pub fn lossless(&self) -> bool {
        matches!(self.codec.as_str(), "flac" | "alac")
    }

    pub fn codec_name(&self) -> String {
        match self.codec.as_str() {
            "vorbis" => "Vorbis".into(),
            "opus" => "Opus".into(),
            other => other.to_ascii_uppercase(),
        }
    }

    pub fn khz(&self) -> String {
        khz(self.sample_rate)
    }

    pub fn kbps(&self) -> u32 {
        let bits = if self.average_bitrate > 0 {
            self.average_bitrate
        } else {
            self.bitrate
        };
        (bits + 500) / 1000
    }

    pub fn bit_depth(&self) -> Option<u8> {
        if !self.lossless() {
            return None;
        }
        let raw_16_bit = u64::from(self.sample_rate) * 16 * 2;
        if raw_16_bit > 0 && u64::from(self.average_bitrate) > raw_16_bit {
            return Some(24);
        }
        match self.bitrate {
            TIER_24_BIT => Some(24),
            TIER_16_BIT => Some(16),
            _ => None,
        }
    }

    pub fn label(&self) -> String {
        match self.bit_depth() {
            Some(bits) => format!("{} {bits}/{}", self.codec_name(), self.khz()),
            None if self.lossless() || self.kbps() == 0 => {
                format!("{} {}", self.codec_name(), self.khz())
            }
            None => format!("{} {}", self.codec_name(), self.kbps()),
        }
    }
}

const TIER_16_BIT: u32 = 700_000;
const TIER_24_BIT: u32 = 1_400_000;

fn khz(hz: u32) -> String {
    let khz = format!("{:.1}", hz as f64 / 1000.0);
    if let Some(whole) = khz.strip_suffix(".0") {
        return whole.to_owned();
    }
    khz
}

#[derive(Default)]
pub struct Reader {
    pending: Stream,
    decoding: bool,
}

impl Reader {
    pub fn line(&mut self, line: &str) -> Option<Stream> {
        let field = |key: &str| line.split_once(key).map(|(_, value)| value.trim());
        if let Some(uri) = field("track_uri: ") {
            self.pending = Stream {
                uri: uri.to_owned(),
                ..Stream::default()
            };
            self.decoding = false;
        } else if let Some(mode) = field("normalization: ") {
            self.pending.normalization = mode.to_ascii_lowercase();
        } else if let Some(gain) = field("GainCalculator with loudness: ") {
            self.pending.gain_db = gain
                .split("dB")
                .next()
                .and_then(|db| db.trim().parse().ok());
        } else if let Some(rate) = field("average bitrate: ") {
            self.pending.average_bitrate = number(rate).unwrap_or(0);
        } else if let Some((_, format)) = line
            .split_once("AudioRendererImpl")
            .and_then(|(_, rest)| rest.split_once("format ["))
        {
            self.pending.output = format.split(']').next().unwrap_or_default().to_owned();
        } else if let Some(codec) = field("codec: ") {
            self.pending.codec = codec.to_ascii_lowercase();
            self.pending.bitrate = 0;
            self.pending.sample_rate = 0;
            self.pending.sample_format.clear();
            self.decoding = true;
        } else if self.decoding {
            if let Some(rate) = field("sample rate: ") {
                self.pending.sample_rate = number(rate)?;
                return Some(self.pending.clone());
            } else if let Some(format) = field("sample format: ") {
                self.pending.sample_format = format.to_owned();
                self.decoding = false;
                return Some(self.pending.clone());
            } else if let Some(rate) = field("bitrate: ") {
                self.pending.bitrate = number(rate).unwrap_or(0);
            }
        }
        None
    }
}

fn number(text: &str) -> Option<u32> {
    text.split_whitespace().next()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verbose_output_names_each_opened_file() {
        let mut reader = Reader::default();
        let lines = [
            "    track_uri: spotify:track:a",
            "    normalization: track",
            "FileStreamer file average bitrate: 160000",
            "    codec: vorbis",
            "    bitrate: 160000 bits/s",
            "    sample rate: 44100 Hz",
            "    track_uri: spotify:track:b",
            "    normalization: album",
            "AudioRendererImpl 0000017A942C3950 format [32-bit-float-pcm, 44100 Hz] driver [stream type default]",
            "Create GainCalculator with loudness: -5.038745dB, true peak: -5.038745dB, is_speech: false",
            "FileStreamer file average bitrate: 1655066",
            "    codec: flac",
            "    bitrate: 1400000 bits/s",
            "    sample rate: 44100 Hz",
            "    sample format: 32-bit-float-pcm",
        ];
        let streams: Vec<_> = lines.iter().filter_map(|line| reader.line(line)).collect();
        assert_eq!(streams.len(), 3);
        assert_eq!(streams[0].uri, "spotify:track:a");
        assert_eq!(streams[0].label(), "Vorbis 160");
        assert!(!streams[0].lossless());
        let flac = &streams[2];
        assert_eq!(flac.uri, "spotify:track:b");
        assert_eq!(flac.bit_depth(), Some(24));
        assert_eq!(flac.label(), "FLAC 24/44.1");
        assert_eq!(flac.output, "32-bit-float-pcm, 44100 Hz");
        assert_eq!(flac.sample_format, "32-bit-float-pcm");
        assert_eq!(flac.gain_db, Some(-5.038745));
        assert_eq!(flac.normalization, "album");
        assert!(flac.lossless());
    }

    #[test]
    fn prefs_replace_only_their_own_keys() {
        let text = "app.locale=\"en\"\naudio.play_bitrate_enumeration=2\naudio.gapless_migrated_to_ps=true\n";
        let lossless = Prefs {
            quality: Some(5),
            normalize: false,
            equalizer: None,
        };
        let written = with_prefs(text, &lossless);
        assert!(written.starts_with("app.locale=\"en\"\naudio.gapless_migrated_to_ps=true\n"));
        assert!(written.contains("audio.play_bitrate_enumeration=5\n"));
        assert!(written.contains("audio.play_bitrate_non_metered_enumeration=5\n"));
        assert!(written.contains("audio.normalize_v2=false\n"));
        assert_eq!(with_prefs(&written, &lossless), written);
        let default = with_prefs(&written, &Prefs::default());
        assert!(!default.contains("play_bitrate"));
        assert!(default.contains("audio.normalize_v2=true\n"));
    }

    #[test]
    fn equalizer_keys_are_written_once_and_removed_by_default() {
        assert_eq!(stored_gain(12.0), 2_147_483_647);
        assert_eq!(stored_gain(-12.0), -2_147_483_647);
        assert_eq!(stored_gain(0.0), 0);
        assert_eq!(stored_gain(f32::NAN), 0);
        assert!((stored_gain(6.7) - 1_199_011_703).abs() < 100);

        let text = "app.locale=\"en\"\naudio.equalizer_v2=false\n";
        let on = Prefs {
            quality: None,
            normalize: true,
            equalizer: Some(Equalizer {
                on: true,
                bands_db: [6.7, 0.0, 0.0, 0.0, 0.0, -12.0],
            }),
        };
        let written = with_prefs(text, &on);
        assert!(written.starts_with("app.locale=\"en\"\n"));
        assert_eq!(written.matches("audio.equalizer").count(), 7);
        assert_eq!(written.matches("audio.equalizer_v2=true\n").count(), 1);
        let low = format!("audio.equalizer.low_shelf_gain_v2={}\n", stored_gain(6.7));
        assert!(written.contains(&low));
        assert!(written.contains("audio.equalizer.high_shelf_gain_v2=-2147483647\n"));
        assert_eq!(with_prefs(&written, &on), written);

        let off = Prefs {
            equalizer: Some(Equalizer {
                on: false,
                bands_db: [0.0; 6],
            }),
            ..Prefs::default()
        };
        assert!(with_prefs("", &off).contains("audio.equalizer_v2=false\n"));

        let default = with_prefs(&written, &Prefs::default());
        assert!(!default.contains("equalizer"));
        assert!(default.contains("app.locale=\"en\"\n"));
    }
}
