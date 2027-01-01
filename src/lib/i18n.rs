//! Runtime interface language (pi-web lib/i18n): six locale packs already
//! exist as `lib_i18n_messages_*` tables keyed by message key; the CPUI
//! components carry Chinese literals, so switching language reverse-maps each
//! displayed Chinese string to its key through the zh-CN table and renders
//! the target locale's message (exact match first, then `{name}` templates).
//! Installed once as a `cpui::set_text_filter` hook so every `ui.text`,
//! button, placeholder, tooltip and rich-text run goes through it.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Language rows in pi-web's `localeOptions` order: id, label.
pub const LOCALES: [(&str, &str); 6] = [
    ("en", "English"),
    ("zh-CN", "简体中文"),
    ("zh-TW", "繁體中文"),
    ("ko", "한국어"),
    ("ru", "Русский"),
    ("ar", "العربية"),
];

/// Current language index into [`LOCALES`]; zh-CN is the source language the
/// components are written in (and the default).
static LANG: AtomicUsize = AtomicUsize::new(1);
static GENERATION: AtomicUsize = AtomicUsize::new(0);

fn table(lang: usize, key: &str) -> Option<&'static str> {
    match lang {
        0 => crate::lib::lib_i18n_messages_en::message(key),
        1 => crate::lib::lib_i18n_messages_zh_cn::message(key),
        2 => crate::lib::lib_i18n_messages_zh_tw::message(key),
        3 => crate::lib::lib_i18n_messages_ko::message(key),
        4 => crate::lib::lib_i18n_messages_ru::message(key),
        _ => crate::lib::lib_i18n_messages_ar::message(key),
    }
}

/// A zh-CN message with `{name}` placeholders, split into literal segments
/// and parameter names, plus the rest of the message key.
struct Template {
    key: &'static str,
    segments: Vec<&'static str>,
    params: Vec<String>,
}

struct Maps {
    /// exact zh-CN text -> message key
    exact: HashMap<&'static str, &'static str>,
    /// templates (zh-CN text containing `{name}`)
    templates: Vec<Template>,
}

fn maps() -> &'static Maps {
    static MAPS: OnceLock<Maps> = OnceLock::new();
    MAPS.get_or_init(|| {
        let mut exact = HashMap::new();
        let mut templates = Vec::new();
        for (key, text) in crate::lib::lib_i18n_messages_zh_cn::messages() {
            if !text.contains('{') {
                exact.entry(*text).or_insert(*key);
                continue;
            }
            let mut segments: Vec<&'static str> = Vec::new();
            let mut params: Vec<String> = Vec::new();
            let mut rest = *text;
            loop {
                match rest.find('{') {
                    Some(open) => {
                        let after = &rest[open + 1..];
                        match after.find('}') {
                            Some(close) => {
                                segments.push(&rest[..open]);
                                params.push(after[..close].to_string());
                                rest = &after[close + 1..];
                            }
                            None => break,
                        }
                    }
                    None => break,
                }
            }
            segments.push(rest);
            // A template with only an unmatched brace: keep it exact.
            if params.is_empty() {
                exact.entry(*text).or_insert(*key);
            } else {
                templates.push(Template { key, segments, params });
            }
        }
        // Longest templates first: the more literal text, the more specific.
        templates.sort_by_key(|t| std::cmp::Reverse(t.segments.iter().map(|s| s.len()).sum::<usize>()));
        Maps { exact, templates }
    })
}

/// Match `s` against a zh-CN template and return its `{name}` values.
fn match_template<'a>(t: &Template, s: &'a str) -> Option<Vec<&'a str>> {
    if t.segments.len() != t.params.len() + 1 {
        return None;
    }
    let first = t.segments[0];
    if !first.is_empty() {
        s.strip_prefix(first)?;
    }
    let mut rest = &s[first.len()..];
    let last = t.segments[t.segments.len() - 1];
    let mut values: Vec<&'a str> = Vec::with_capacity(t.params.len());
    for i in 0..t.params.len() {
        let next_literal = t.segments[i + 1];
        if i + 1 == t.params.len() {
            // Last param: consume up to the trailing literal.
            if next_literal.is_empty() {
                values.push(rest);
                rest = "";
            } else {
                let cut = rest.strip_suffix(next_literal)?;
                values.push(cut);
                rest = "";
            }
        } else if next_literal.is_empty() {
            return None;
        } else {
            let pos = rest.find(next_literal)?;
            values.push(&rest[..pos]);
            rest = &rest[pos + next_literal.len()..];
        }
    }
    if !rest.is_empty() {
        return None;
    }
    Some(values)
}

fn fill(template: &str, params: &[String], values: &[&str]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    loop {
        match rest.find('{') {
            Some(open) => {
                let after = &rest[open + 1..];
                match after.find('}') {
                    Some(close) => {
                        out.push_str(&rest[..open]);
                        let name = &after[..close];
                        if let Some(idx) = params.iter().position(|p| p == name) {
                            out.push_str(values[idx]);
                        } else {
                            out.push('{');
                            out.push_str(name);
                            out.push('}');
                        }
                        rest = &after[close + 1..];
                    }
                    None => {
                        out.push_str(rest);
                        return out;
                    }
                }
            }
            None => {
                out.push_str(rest);
                return out;
            }
        }
    }
}

struct Cache {
    generation: usize,
    map: HashMap<String, String>,
}

fn cache() -> &'static Mutex<Cache> {
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(Cache { generation: 0, map: HashMap::new() }))
}

/// Translate one displayed string into the current language; strings that
/// aren't in the zh-CN message table come back unchanged.
pub fn translate(s: &str) -> String {
    translate_for(s, LANG.load(Ordering::Relaxed))
}

/// `translate` into a specific language index (tests and the filter share it
/// without racing on the global state).
pub fn translate_for(s: &str, lang: usize) -> String {
    if lang == 1 || s.is_empty() {
        return s.to_string();
    }
    // UI strings are short; long markdown text is content, not chrome.
    if s.len() > 400 || !s.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c) || c == '（' || c == '，') {
        return s.to_string();
    }
    let generation = GENERATION.load(Ordering::Relaxed) ^ lang;
    if let Ok(mut cache) = cache().lock() {
        if cache.generation != generation {
            cache.map.clear();
            cache.generation = generation;
        }
        if let Some(hit) = cache.map.get(s) {
            return hit.clone();
        }
    }
    let m = maps();
    let out = if let Some(key) = m.exact.get(s) {
        table(lang, key).map(|t| t.to_string()).unwrap_or_else(|| s.to_string())
    } else {
        let mut found = None;
        for tpl in &m.templates {
            if let Some(values) = match_template(tpl, s) {
                if let Some(target) = table(lang, tpl.key) {
                    found = Some(fill(target, &tpl.params, &values));
                    break;
                }
            }
        }
        found.unwrap_or_else(|| s.to_string())
    };
    if let Ok(mut cache) = cache().lock() {
        if cache.map.len() > 8192 {
            cache.map.clear();
        }
        cache.map.insert(s.to_string(), out.clone());
    }
    out
}

fn filter_ffi(s: &str) -> String {
    translate(s)
}

/// The language currently chosen (index into [`LOCALES`]).
pub fn current() -> usize {
    LANG.load(Ordering::Relaxed)
}

/// Switches the interface language for all displayed text (and installs the
/// cpui text filter unless the source language zh-CN is selected).
pub fn apply_language(index: usize) {
    let index = index.min(LOCALES.len() - 1);
    LANG.store(index, Ordering::Relaxed);
    GENERATION.fetch_add(1, Ordering::Relaxed);
    if index == 1 {
        cpui::set_text_filter(None);
    } else {
        cpui::set_text_filter(Some(filter_ffi));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_and_template_translation() {
        assert_eq!(translate_for("设置", 1), "设置");
        assert_eq!(translate_for("设置", 0), "Settings");
        assert_eq!(translate_for("设置", 2), "設定");
    }

    #[test]
    fn template_match_extracts_params() {
        let m = maps();
        let tpl = m.templates.iter().find(|t| crate::lib::lib_i18n_messages_zh_cn::message(t.key)
            .map(|s| s.contains("{count}") && !s.contains("{") == false).unwrap_or(false))
            .or_else(|| m.templates.first());
        if let Some(t) = tpl {
            let zh = crate::lib::lib_i18n_messages_zh_cn::message(t.key).unwrap();
            // Substitute placeholders with sample values and match it back.
            let mut sample = String::new();
            let mut rest = zh;
            for p in &t.params {
                if let Some(pos) = rest.find(&format!("{{{p}}}")) {
                    sample.push_str(&rest[..pos]);
                    sample.push_str("42");
                    rest = &rest[pos + p.len() + 2..];
                }
            }
            sample.push_str(rest);
            let values = match_template(t, &sample).expect("template matches");
            assert_eq!(values.len(), t.params.len());
        }
    }
}
