//! Display-only translations. Solver identifiers and saved configuration stay in English.

use clap::ValueEnum;

pub mod zh_tw;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ValueEnum)]
pub enum Language {
    #[default]
    En,
    // The other spellings of the zh-TW code are in zh_tw::CODES.
    #[value(name = "zh-tw", alias = "zh-TW", alias = "ZH-TW")]
    ZhTw,
}

impl Language {
    pub fn text<'a>(self, english: &'a str) -> &'a str {
        if self == Self::En {
            return english;
        }
        zh_tw::text(english)
    }

    pub fn item(self, english: &str) -> String {
        if self == Self::En {
            return english.to_owned();
        }
        if let Some(item) = english.strip_suffix(" (for energy)") {
            return format!("{} {}", self.item(item), self.text("(for energy)"));
        }
        let name = english.split('_').map(|word| {
            let mut letters = word.chars();
            match letters.next() {
                Some(first) => first.to_uppercase().collect::<String>() + letters.as_str(),
                None => String::new(),
            }
        }).collect::<Vec<_>>().join(" ");
        self.text(&name).to_owned()
    }

    pub fn facility(self, english: &str) -> String {
        if self == Self::En { return english.to_owned(); }
        match english.split_once(" (") {
            Some((name, detail)) => format!("{} ({detail}", self.text(name)),
            None => self.text(english).to_owned(),
        }
    }
}
