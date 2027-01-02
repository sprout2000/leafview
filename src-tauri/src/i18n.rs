use std::{collections::HashMap, sync::LazyLock};

pub type Messages = HashMap<String, String>;

/// The languages LeafView is translated into.
/// To add a language, create locales/{code}.json and add it here.
/// Credits for each translation are kept next to it.
const LOCALES: &[(&str, &str)] = &[
    ("ar", include_str!("../locales/ar.json")), // https://github.com/sprout2000/leafview/pull/274 by SuhaibAtef
    ("cs", include_str!("../locales/cs.json")), // https://github.com/sprout2000/leafview/pull/68 by PetrTodorov
    ("de", include_str!("../locales/de.json")), // https://github.com/sprout2000/leafview/pull/166 by DrDeee
    ("en", include_str!("../locales/en.json")),
    ("es", include_str!("../locales/es.json")), // https://github.com/sprout2000/leafview/pull/178 by singuerinc
    ("fr", include_str!("../locales/fr.json")), // https://github.com/sprout2000/leafview/pull/312 by BackSpace54
    ("hi", include_str!("../locales/hi.json")), // https://github.com/sprout2000/leafview/pull/335 by sushant-sonawane121
    ("hu", include_str!("../locales/hu.json")), // https://github.com/sprout2000/leafview/pull/305 by Levminer
    ("id", include_str!("../locales/id.json")), // https://github.com/sprout2000/leafview/pull/344 by fazelllyyy
    ("it", include_str!("../locales/it.json")), // https://github.com/sprout2000/leafview/pull/331 by bovirus
    ("ja", include_str!("../locales/ja.json")),
    ("ko", include_str!("../locales/ko.json")), // https://github.com/sprout2000/leafview/pull/344 by fazelllyyy
    ("ms", include_str!("../locales/ms.json")), // https://github.com/sprout2000/leafview/pull/344 by fazelllyyy
    ("pl", include_str!("../locales/pl.json")), // https://github.com/sprout2000/leafview/pull/214 by nukeop
    ("pt", include_str!("../locales/pt.json")), // https://github.com/sprout2000/leafview/pull/232 by guaycuru
    ("ru", include_str!("../locales/ru.json")), // https://github.com/sprout2000/leafview/pull/215 by kitt3911
    ("tr", include_str!("../locales/tr.json")), // https://github.com/sprout2000/leafview/pull/328 by LeaveNhA
    ("uk", include_str!("../locales/uk.json")), // by bigvovan
    ("zh-CN", include_str!("../locales/zh_cn.json")), // https://github.com/sprout2000/leafview/pull/235 by ArcherGu
    ("zh-TW", include_str!("../locales/zh_tw.json")),
];

/// The messages in the language of the OS.
pub static MESSAGES: LazyLock<Messages> = LazyLock::new(|| {
    let code = sys_locale::get_locales()
        .find_map(|locale| find_language(&locale))
        .unwrap_or("en");
    messages(code)
});

pub fn t(key: &str) -> &str {
    MESSAGES.get(key).map_or(key, String::as_str)
}

fn messages(code: &str) -> Messages {
    LOCALES
        .iter()
        .find(|(c, _)| *c == code)
        .and_then(|(_, json)| serde_json::from_str(json).ok())
        .unwrap_or_default()
}

/// Returns the code in LOCALES for a BCP 47 tag such as "de-AT".
fn find_language(locale: &str) -> Option<&'static str> {
    let mut subtags = locale.split(['-', '_']);
    let language = subtags.next()?.to_ascii_lowercase();

    let code = if language == "zh" {
        let traditional = subtags.any(|s| {
            ["hant", "tw", "hk", "mo"]
                .iter()
                .any(|t| t.eq_ignore_ascii_case(s))
        });
        if traditional { "zh-TW" } else { "zh-CN" }
    } else {
        &language
    };

    LOCALES.iter().map(|(c, _)| *c).find(|c| *c == code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_languages() {
        assert_eq!(find_language("ja-JP"), Some("ja"));
        assert_eq!(find_language("de-AT"), Some("de"));
        assert_eq!(find_language("pt_BR"), Some("pt"));
        assert_eq!(find_language("zh-Hans-CN"), Some("zh-CN"));
        assert_eq!(find_language("zh-Hant-HK"), Some("zh-TW"));
        assert_eq!(find_language("zh-TW"), Some("zh-TW"));
        assert_eq!(find_language("nl-NL"), None);
    }

    #[test]
    fn every_language_has_the_same_keys() {
        let mut keys: Vec<_> = messages("en").into_keys().collect();
        keys.sort();
        assert!(!keys.is_empty());

        for (code, _) in LOCALES {
            let mut other: Vec<_> = messages(code).into_keys().collect();
            other.sort();
            assert_eq!(other, keys, "{code}");
        }
    }
}
