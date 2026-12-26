use serde::Deserialize;

#[derive(Deserialize)]
pub struct FontChoice {
    pub name: String,
    pub value: String,
}

#[derive(Deserialize)]
pub struct PropertyEditors {
    pub font: Vec<FontChoice>,
}

embedded_toml!(
    property_editors,
    PropertyEditors,
    "../../../../data/config/studio/property_editors.toml"
);

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn palette_numbers_and_font_values_are_unique() {
        let config = property_editors();
        let palette = sentez_dom::brick_palette();
        let numbers: HashSet<i64> = palette.iter().map(|c| c.number).collect();
        let fonts: HashSet<&str> = config.font.iter().map(|f| f.value.as_str()).collect();
        assert_eq!(numbers.len(), palette.len());
        assert_eq!(fonts.len(), config.font.len());
        assert!(palette.len() >= 64);
        assert!(config.font.len() >= 16);
    }
}
