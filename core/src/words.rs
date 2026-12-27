//! Every text in the languages Hopdrop speaks. The apps ask for theirs through
//! the bridge, and the web pages use what the visitor's browser prefers. The
//! texts are in lang/, and lang/check.py keeps them complete.

use std::{collections::HashMap, sync::OnceLock};

pub struct Language {
    /// Such as "de" or "zh-Hant".
    pub code: &'static str,
    /// What its speakers call it.
    pub name: &'static str,
    json: &'static str,
    words: OnceLock<HashMap<String, String>>,
}

macro_rules! languages {
    ($($code:literal $name:literal),* $(,)?) => {
        [$(Language {
            code: $code,
            name: $name,
            json: include_str!(concat!("../../lang/", $code, ".json")),
            words: OnceLock::new(),
        }),*]
    };
}

static ENGLISH: Language = Language { code: "en", name: "English", json: "{}", words: OnceLock::new() };

static OTHERS: [Language; 32] = languages![
    "id" "Bahasa Indonesia", "cs" "Čeština", "da" "Dansk", "de" "Deutsch",
    "es" "Español", "fr" "Français", "it" "Italiano", "hu" "Magyar", "nl" "Nederlands",
    "nb" "Norsk bokmål", "pl" "Polski", "pt-BR" "Português (Brasil)", "ro" "Română",
    "fi" "Suomi", "sv" "Svenska", "vi" "Tiếng Việt", "tr" "Türkçe", "el" "Ελληνικά",
    "ru" "Русский", "uk" "Українська", "he" "עברית", "ar" "العربية", "hi" "हिन्दी",
    "bn" "বাংলা", "ta" "தமிழ்", "te" "తెలుగు", "ml" "മലയാളം", "th" "ไทย",
    "ja" "日本語", "ko" "한국어", "zh-Hans" "简体中文",
    "zh-Hant" "繁體中文",
];

/// Capitals and a final "…" depend on the app, so they do not count.
fn fold(text: &str) -> String {
    text.strip_suffix('…').unwrap_or(text).to_lowercase()
}

impl Language {
    pub fn all() -> impl Iterator<Item = &'static Language> {
        std::iter::once(&ENGLISH).chain(&OTHERS)
    }

    /// The first of these tags that we speak, such as "de-AT", or English.
    pub fn choose<'a>(wanted: impl IntoIterator<Item = &'a str>) -> &'static Language {
        wanted.into_iter().find_map(Self::find).unwrap_or(&ENGLISH)
    }

    fn find(tag: &str) -> Option<&'static Language> {
        let tag = tag.trim().replace('_', "-").to_lowercase();
        let base = tag.split('-').next()?;
        let code = match base {
            "pt" => "pt-BR",
            "zh" if tag.split('-').any(|part| ["hant", "tw", "hk", "mo"].contains(&part)) => "zh-Hant",
            "zh" => "zh-Hans",
            // Old codes, and the other written Norwegian.
            "in" => "id",
            "iw" => "he",
            "no" | "nn" => "nb",
            other => other,
        };
        Self::all().find(|l| l.code == code)
    }

    /// For the `Accept-Language` header.
    pub fn of_browser(header: &str) -> &'static Language {
        let mut wanted: Vec<(&str, f32)> = header
            .split(',')
            .map(|one| {
                let (tag, rest) = one.split_once(';').unwrap_or((one, ""));
                (tag, rest.trim().strip_prefix("q=").and_then(|q| q.parse().ok()).unwrap_or(1.0))
            })
            .collect();
        wanted.sort_by(|a, b| b.1.total_cmp(&a.1));
        Self::choose(wanted.into_iter().map(|(tag, _)| tag))
    }

    pub fn right_to_left(&self) -> bool {
        matches!(self.code, "ar" | "he")
    }

    /// Folded English to this language. Places for values are written {0}, {1}.
    pub fn words(&self) -> &HashMap<String, String> {
        self.words.get_or_init(|| {
            let all: HashMap<String, String> = serde_json::from_str(self.json).unwrap_or_default();
            all.into_iter().map(|(english, own)| (fold(&english), own)).collect()
        })
    }

    /// Texts that are not translated stay English.
    pub fn say(&self, english: &str) -> String {
        match self.words().get(&fold(english)) {
            Some(own) if english.ends_with('…') => format!("{own}…"),
            Some(own) => own.clone(),
            None => english.to_owned(),
        }
    }

    pub fn fill(&self, english: &str, value: &str) -> String {
        self.say(english).replace("{0}", value)
    }

    /// Translate a finished message, such as an error, which may have values in
    /// it or a cause after a colon.
    pub fn explain(&self, message: &str) -> String {
        if self.words().is_empty() {
            return message.to_owned();
        }
        if let Some(own) = self.words().get(&fold(message)) {
            return own.clone();
        }
        message.split('\n').map(|line| self.explain_line(line)).collect::<Vec<_>>().join("\n")
    }

    fn explain_line(&self, line: &str) -> String {
        if let Some(own) = self.words().get(&fold(line)) {
            return own.clone();
        }
        for english in WITH_VALUE {
            let (before, after) = english.split_once("{0}").expect("all have a value");
            let value = line.strip_prefix(before).and_then(|rest| rest.strip_suffix(after));
            if let Some(value) = value.filter(|v| !v.contains(": ")) {
                return self.fill(english, value);
            }
        }
        match line.split_once(": ") {
            Some((first, rest)) => format!("{}: {}", self.explain_line(first), self.explain_line(rest)),
            None => line.to_owned(),
        }
    }
}

/// Messages from this crate and the bridge that have a value inside.
pub const WITH_VALUE: [&str; 13] = [
    "No device with Hopdrop open answered at {0}.",
    "\"{0}\" is not an address or a known device",
    "Port {0} is taken by Hopdrop itself.",
    "Could not open port {0}",
    "that is more than {0} files; send an archive",
    "{0} is still being written",
    "{0} is not a folder.",
    "{0} is damaged",
    "cannot create {0}",
    "cannot open {0}",
    "cannot read {0}",
    "cannot write to {0}",
    "cannot save as {0}",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_language() {
        let code = |tags: &[&str]| Language::choose(tags.iter().copied()).code;
        assert_eq!(code(&["xx", "de-AT", "fr"]), "de");
        assert_eq!(code(&["zh-CN"]), "zh-Hans");
        assert_eq!(code(&["zh-TW"]), "zh-Hant");
        assert_eq!(code(&["pt_PT"]), "pt-BR");
        assert_eq!(code(&["iw"]), "he");
        assert_eq!(code(&["en-GB", "de"]), "en");
        assert_eq!(Language::of_browser("xx, fr;q=0.5, ta-IN;q=0.9").code, "ta");
        assert_eq!(Language::of_browser("").code, "en");
    }

    #[test]
    fn translates_messages() {
        let german = Language::choose(["de"]);
        assert_ne!(german.say("Cancel"), "Cancel");
        assert_eq!(german.say("SEND TEXT…"), german.say("Send text") + "…");
        assert_eq!(german.say("not in the list"), "not in the list");
        let port = german.explain("Could not open port 80: in use");
        assert!(port.contains("80") && port.ends_with(": in use") && !port.starts_with("Could"), "{port}");
        let two = german.explain("Anna: The other device declined.\nBo: x");
        assert!(two.starts_with("Anna: ") && !two.contains("declined") && two.ends_with("\nBo: x"), "{two}");
        assert_eq!(ENGLISH.explain("cannot open x"), "cannot open x");
    }

    #[test]
    fn every_language_is_complete() {
        let german = Language::choose(["de"]).words();
        for language in &OTHERS {
            let words = language.words();
            assert_eq!(words.len(), german.len(), "{}", language.code);
            for (english, own) in words {
                assert!(german.contains_key(english), "{}: {english}", language.code);
                for value in ["{0}", "{1}"] {
                    assert_eq!(english.contains(value), own.contains(value), "{}: {own}", language.code);
                }
            }
            for english in WITH_VALUE {
                assert!(words.contains_key(&fold(english)), "{}: {english}", language.code);
            }
        }
    }
}
