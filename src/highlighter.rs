// Copyright 2026 Columnar Technologies Inc.
// SPDX-License-Identifier: Apache-2.0

use crate::language::QueryLanguage;
use nu_ansi_term::{Color, Style};
use reedline::{Highlighter, StyledText};
use std::io::Cursor;
use syntect::easy::HighlightLines;
use syntect::highlighting::{FontStyle, Style as SyntectStyle, Theme, ThemeSet};
use syntect::parsing::SyntaxSet;
use terminal_colorsaurus::{QueryOptions, ThemeMode, theme_mode};

pub struct SyntectHighlighter {
    syntax_set: SyntaxSet,
    theme: Theme,
    syntax_extension: &'static str,
}

impl SyntectHighlighter {
    pub fn new(language: QueryLanguage) -> Self {
        let syntax_set = load_syntax_set();
        let theme = get_theme();

        Self {
            syntax_set,
            theme,
            syntax_extension: language.syntax_extension(),
        }
    }

    fn rgb_to_ansi_color(r: u8, g: u8, b: u8) -> Color {
        Color::Rgb(r, g, b)
    }

    fn syntect_style_to_ansi(style: &SyntectStyle) -> Style {
        let mut ansi_style = Style::new();

        ansi_style = ansi_style.fg(Self::rgb_to_ansi_color(
            style.foreground.r,
            style.foreground.g,
            style.foreground.b,
        ));

        if style.font_style.contains(FontStyle::BOLD) {
            ansi_style = ansi_style.bold();
        }
        if style.font_style.contains(FontStyle::ITALIC) {
            ansi_style = ansi_style.italic();
        }
        if style.font_style.contains(FontStyle::UNDERLINE) {
            ansi_style = ansi_style.underline();
        }

        ansi_style
    }
}

impl Highlighter for SyntectHighlighter {
    fn highlight(&self, line: &str, _cursor: usize) -> StyledText {
        let mut styled = StyledText::new();

        let syntax = self
            .syntax_set
            .find_syntax_by_extension(self.syntax_extension)
            .unwrap_or_else(|| self.syntax_set.find_syntax_plain_text());

        let mut highlighter = HighlightLines::new(syntax, &self.theme);

        let Ok(ranges) = highlighter.highlight_line(line, &self.syntax_set) else {
            styled.push((Style::new(), line.to_string()));
            return styled;
        };

        for (style, text) in ranges {
            let ansi_style = Self::syntect_style_to_ansi(&style);
            styled.push((ansi_style, text.to_string()));
        }

        styled
    }
}

#[cfg(not(feature = "prql"))]
fn load_syntax_set() -> SyntaxSet {
    SyntaxSet::load_defaults_newlines()
}

#[cfg(feature = "prql")]
fn load_syntax_set() -> SyntaxSet {
    use syntect::parsing::SyntaxDefinition;

    let prql = SyntaxDefinition::load_from_str(crate::language::prql::SYNTAX, true, Some("PRQL"))
        .expect("Failed to load PRQL syntax");
    let mut builder = SyntaxSet::load_defaults_newlines().into_builder();
    builder.add(prql);
    builder.build()
}

fn get_theme() -> Theme {
    let dark_theme_bytes = include_bytes!("../themes/catppuccin-mocha.tmTheme");
    let light_theme_bytes = include_bytes!("../themes/catppuccin-latte.tmTheme");

    let dark_theme = ThemeSet::load_from_reader(&mut Cursor::new(dark_theme_bytes))
        .expect("Failed to load Catppuccin Mocha theme");
    let light_theme = ThemeSet::load_from_reader(&mut Cursor::new(light_theme_bytes))
        .expect("Failed to load Catppuccin Latte theme");

    match theme_mode(QueryOptions::default()) {
        Ok(ThemeMode::Light) => light_theme,
        _ => dark_theme,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sql_syntax_is_available() {
        let syntax_set = load_syntax_set();
        let extension = QueryLanguage::Sql.syntax_extension();
        assert!(syntax_set.find_syntax_by_extension(extension).is_some());
    }

    #[cfg(feature = "prql")]
    #[test]
    fn test_prql_syntax_is_available() {
        let syntax_set = load_syntax_set();
        let extension = QueryLanguage::Prql.syntax_extension();
        let syntax = syntax_set.find_syntax_by_extension(extension).unwrap();
        assert_eq!(syntax.name, "PRQL");
    }
}
