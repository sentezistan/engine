use serde::Deserialize;

#[derive(Deserialize)]
pub struct SyntaxColors {
    pub keyword: crate::config::Rgb,
    pub builtin: crate::config::Rgb,
    pub string: crate::config::Rgb,
    pub number: crate::config::Rgb,
    pub comment: crate::config::Rgb,
    pub default: crate::config::Rgb,
    pub error: crate::config::Rgb,
    pub warning: crate::config::Rgb,
    pub function: crate::config::Rgb,
    pub property: crate::config::Rgb,
    pub match_bracket: crate::config::Rgb,
    pub current_line: crate::config::Rgb,
    pub selection: crate::config::Rgb,
    pub gutter: crate::config::Rgb,
    pub gutter_active: crate::config::Rgb,
}

#[derive(Deserialize)]
pub struct Syntax {
    pub keywords: Vec<String>,
    pub builtins: Vec<String>,
    pub colors: SyntaxColors,
}

embedded_toml!(syntax, Syntax, "../../../../data/theme/luau_syntax.toml");
