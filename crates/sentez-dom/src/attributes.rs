use std::sync::LazyLock;

#[derive(serde::Deserialize)]
struct AttributeRules {
    max_name_length: usize,
    punctuation: String,
    reserved_prefix: String,
}

pub fn valid_attribute_name(name: &str) -> bool {
    static RULES: LazyLock<AttributeRules> = LazyLock::new(|| {
        toml::from_str(include_str!("../../../data/config/engine/attributes.toml"))
            .expect("embedded attributes.toml is valid")
    });
    !name.is_empty()
        && name.len() <= RULES.max_name_length
        && !name.starts_with(&RULES.reserved_prefix)
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || RULES.punctuation.contains(c))
}

