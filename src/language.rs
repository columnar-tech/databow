// Copyright 2026 Columnar Technologies Inc.
// SPDX-License-Identifier: Apache-2.0

//! The language queries are written in, and translation of queries to SQL.

use std::borrow::Cow;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum QueryLanguage {
    #[default]
    Sql,
    /// PRQL (https://prql-lang.org), compiled to SQL before execution.
    #[cfg(feature = "prql")]
    Prql,
}

impl QueryLanguage {
    /// Translate a query to the SQL sent to the database.
    pub fn to_sql(self, query: &str) -> Result<Cow<'_, str>, String> {
        match self {
            Self::Sql => Ok(Cow::Borrowed(query)),
            #[cfg(feature = "prql")]
            Self::Prql => prql::compile(query).map(Cow::Owned),
        }
    }

    /// File extension of the syntax used to highlight queries.
    pub fn syntax_extension(self) -> &'static str {
        match self {
            Self::Sql => "sql",
            #[cfg(feature = "prql")]
            Self::Prql => "prql",
        }
    }
}

#[cfg(feature = "prql")]
pub mod prql {
    use prqlc::{DisplayOptions, Options};

    /// Sublime Text syntax definition used to highlight PRQL queries.
    pub const SYNTAX: &str = include_str!("../syntaxes/PRQL.sublime-syntax");

    /// Compile a PRQL query to SQL.
    ///
    /// The SQL dialect is generic unless the query selects one with a
    /// `prql target:sql.<dialect>` header. PRQL has no statement terminator,
    /// so a trailing `;`, as used to end a query in the REPL, is ignored.
    pub fn compile(query: &str) -> Result<String, String> {
        let query = query.trim_end().trim_end_matches(';');
        let options = Options::default()
            .with_format(false)
            .with_signature_comment(false)
            .with_display(DisplayOptions::Plain);
        prqlc::compile(query, &options).map_err(|e| e.to_string().trim_end().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sql_is_unchanged() {
        let sql = QueryLanguage::Sql.to_sql("SELECT 1;").unwrap();
        assert!(matches!(sql, Cow::Borrowed("SELECT 1;")));
    }

    #[cfg(feature = "prql")]
    mod prql_tests {
        use super::*;

        fn compile(query: &str) -> Result<String, String> {
            QueryLanguage::Prql.to_sql(query).map(Cow::into_owned)
        }

        #[test]
        fn test_compile() {
            assert_eq!(
                compile("from t\nfilter a > 1\nselect {a, b}").unwrap(),
                "SELECT a, b FROM t WHERE a > 1"
            );
        }

        #[test]
        fn test_compile_ignores_trailing_semicolon() {
            assert_eq!(
                compile("from t | take 1;\n").unwrap(),
                "SELECT * FROM t LIMIT 1"
            );
        }

        #[test]
        fn test_compile_uses_target_dialect() {
            assert_eq!(
                compile("prql target:sql.mssql\nfrom t | take 1").unwrap(),
                "SELECT * FROM t ORDER BY (SELECT NULL) OFFSET 0 ROWS FETCH FIRST 1 ROWS ONLY"
            );
        }

        #[test]
        fn test_compile_error() {
            let err = compile("from t | filter a ==").unwrap_err();
            assert!(err.contains("Error"), "error: {err}");
            assert!(!err.contains('\x1b'), "error has ANSI escapes: {err:?}");
        }
    }
}
