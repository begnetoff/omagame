//! A presentation-only catalog. English remains the stable language of saves and commands.
use serde::{Deserialize, Serialize};
use std::{borrow::Cow, cell::RefCell, collections::HashMap};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    #[default]
    English,
    Russian,
}
impl Language {
    pub const ALL: [Self; 2] = [Self::English, Self::Russian];
    pub fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Russian => "Русский",
        }
    }
}
#[derive(Debug)]
enum Part {
    Literal(String),
    Value(String),
}
fn parts(template: &str) -> Vec<Part> {
    let mut result = vec![];
    let mut rest = template;
    let mut index = 0;
    while let Some(start) = rest.find('{') {
        if start > 0 {
            result.push(Part::Literal(rest[..start].into()));
        }
        let Some(end) = rest[start..].find('}') else {
            break;
        };
        let key = rest[start + 1..start + end].split(':').next().unwrap();
        let key = if key.is_empty() {
            let key = index.to_string();
            index += 1;
            key
        } else {
            key.into()
        };
        result.push(Part::Value(key));
        rest = &rest[start + end + 1..];
    }
    if !rest.is_empty() {
        result.push(Part::Literal(rest.into()));
    }
    result
}
struct Template {
    en: Vec<Part>,
    ru: Vec<Part>,
    weight: usize,
}
struct Catalog {
    language: Language,
    exact: HashMap<String, String>,
    templates: Vec<Template>,
    cache: HashMap<String, String>,
}
impl Catalog {
    fn new() -> Self {
        let entries: Vec<[String; 2]> =
            serde_json::from_str(include_str!("../assets/locales/ru.json"))
                .expect("Bundled Russian catalog");
        let mut exact = HashMap::new();
        let mut templates = vec![];
        for [en, ru] in &entries {
            if en.contains('{') {
                let source = parts(en);
                let weight = source
                    .iter()
                    .map(|p| match p {
                        Part::Literal(s) => s.len(),
                        _ => 0,
                    })
                    .sum();
                if weight >= 3 {
                    templates.push(Template {
                        en: source,
                        ru: parts(ru),
                        weight,
                    });
                }
            } else {
                exact.insert(en.clone(), ru.clone());
            }
        }
        for [en, ru] in &entries {
            if !en.contains('{') {
                exact
                    .entry(en.to_uppercase())
                    .or_insert_with(|| ru.to_uppercase());
            }
        }
        templates.sort_by_key(|t| std::cmp::Reverse(t.weight));
        Self {
            language: Language::English,
            exact,
            templates,
            cache: HashMap::new(),
        }
    }
    fn resolve(&self, input: &str, depth: u8) -> Option<String> {
        if let Some(value) = self.exact.get(input) {
            return Some(value.clone());
        }
        if depth > 3 {
            return None;
        }
        for t in &self.templates {
            let mut rest = input;
            let mut values = HashMap::new();
            let mut matched = true;
            for (i, part) in t.en.iter().enumerate() {
                match part {
                    Part::Literal(s) => {
                        if let Some(tail) = rest.strip_prefix(s) {
                            rest = tail;
                        } else {
                            matched = false;
                            break;
                        }
                    }
                    Part::Value(key) => {
                        let end = match t.en.get(i + 1) {
                            Some(Part::Literal(s)) => rest.find(s),
                            None => Some(rest.len()),
                            _ => None,
                        };
                        let Some(end) = end else {
                            matched = false;
                            break;
                        };
                        let value = &rest[..end];
                        if values.get(key).is_some_and(|old| *old != value) {
                            matched = false;
                            break;
                        }
                        values.insert(key, value);
                        rest = &rest[end..];
                    }
                }
            }
            if !matched || !rest.is_empty() {
                continue;
            }
            let mut result = String::new();
            for part in &t.ru {
                match part {
                    Part::Literal(s) => result.push_str(s),
                    Part::Value(key) => {
                        let Some(value) = values.get(key) else {
                            matched = false;
                            break;
                        };
                        result.push_str(
                            &self
                                .resolve(value, depth + 1)
                                .unwrap_or_else(|| value.to_string()),
                        );
                    }
                }
            }
            if matched {
                return Some(result);
            }
        }
        // Error decoration is added at the UI boundary, outside the simulation catalog.
        input
            .strip_prefix("! ")
            .and_then(|s| self.resolve(s, depth + 1))
            .map(|s| format!("! {s}"))
    }
}
thread_local! { static CATALOG: RefCell<Catalog> = RefCell::new(Catalog::new()); }
pub fn set_language(language: Language) {
    CATALOG.with_borrow_mut(|c| c.language = language);
}
pub fn tr(input: &str) -> Cow<'_, str> {
    CATALOG.with_borrow_mut(|c| {
        if c.language == Language::English {
            return Cow::Borrowed(input);
        }
        if let Some(value) = c.cache.get(input) {
            return Cow::Owned(value.clone());
        }
        match c.resolve(input, 0) {
            Some(value) => {
                if c.cache.len() >= 2048 {
                    c.cache.clear();
                }
                c.cache.insert(input.to_owned(), value.clone());
                Cow::Owned(value)
            }
            None => Cow::Borrowed(input),
        }
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_has_no_duplicate_keys_empty_translations_or_missing_parameters() {
        let entries: Vec<[String; 2]> =
            serde_json::from_str(include_str!("../assets/locales/ru.json")).unwrap();
        let mut seen = std::collections::HashSet::new();
        for [en, ru] in &entries {
            assert!(seen.insert(en.clone()), "Duplicate: {en}");
            assert!(!ru.trim().is_empty(), "Empty: {en}");
            let keys = |s: &str| -> std::collections::BTreeSet<String> {
                parts(s)
                    .into_iter()
                    .filter_map(|p| {
                        if let Part::Value(k) = p {
                            Some(k)
                        } else {
                            None
                        }
                    })
                    .collect()
            };
            assert_eq!(keys(en), keys(ru), "Parameters: {en}");
        }
    }
    #[test]
    fn every_dynamic_message_retains_its_parameters() {
        let c = Catalog::new();
        for t in &c.templates {
            let fill = |parts: &[Part]| -> String {
                parts
                    .iter()
                    .map(|p| match p {
                        Part::Literal(s) => s.clone(),
                        Part::Value(k) => format!("⟪{k}⟫"),
                    })
                    .collect()
            };
            let en = fill(&t.en);
            assert_eq!(
                c.resolve(&en, 0).as_deref(),
                Some(fill(&t.ru).as_str()),
                "Template: {en}"
            );
        }
    }
    #[test]
    fn core_content_and_tutorial_have_russian_translations() {
        let c = Catalog::new();
        for kind in crate::sim::KINDS {
            assert!(c.resolve(kind.name(), 0).is_some(), "{}", kind.name());
            assert!(
                c.resolve(kind.description(), 0).is_some(),
                "{}",
                kind.description()
            );
        }
        for resource in crate::sim::RESOURCES {
            assert!(c.resolve(resource.name(), 0).is_some());
        }
        for recipe in crate::content::builtin() {
            assert!(c.resolve(&recipe.name, 0).is_some());
        }
        let mut game = crate::sim::Game::new(7421);
        let mut tutorial = crate::tutorial::Tutorial::begin(&mut game, true, false);
        for step in 0..crate::tutorial::STEPS {
            tutorial.step = step;
            assert!(c.resolve(tutorial.title(), 0).is_some());
            assert!(c.resolve(tutorial.instruction(), 0).is_some());
        }
    }
    #[test]
    fn translates_live_values_without_changing_saved_identifiers() {
        set_language(Language::Russian);
        assert_eq!(tr("Collected 10 items"), "Собрано предметов: 10");
        assert_eq!(
            tr("! Observe this world before editing"),
            "! Сначала начните наблюдение за этим миром"
        );
        assert_eq!(tr("PRIVATE MODULE 42"), "PRIVATE MODULE 42");
        set_language(Language::English);
        assert_eq!(tr("Collected 10 items"), "Collected 10 items");
    }
}
