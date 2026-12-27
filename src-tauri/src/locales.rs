use crate::config::Language;

const EN: &str = include_str!("../../locales/en.json");
const ES: &str = include_str!("../../locales/es.json");

pub fn text(language: Language, key: &str) -> String {
    let source = match language {
        Language::En => EN,
        Language::Es => ES,
    };
    let value: serde_json::Value =
        serde_json::from_str(source).expect("locale JSON no válido");
    key.split('.')
        .try_fold(&value, |current, part| current.get(part))
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| key.to_owned())
}
