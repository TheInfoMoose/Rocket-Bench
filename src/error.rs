use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum RbError {
    #[error("I/O error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("invalid component id: {0}")]
    InvalidComponentId(String),

    #[error("path escapes workspace boundary: {0}")]
    PathEscape(PathBuf),

    #[error("TOML parse error in {path}: {source}")]
    TomlParse {
        path: PathBuf,
        #[source]
        source: Box<toml::de::Error>,
    },

    #[error("TOML serialization error: {0}")]
    TomlSerialize(#[from] toml::ser::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("RON parse error in {path}: {source}")]
    RonParse {
        path: PathBuf,
        #[source]
        source: Box<ron::error::SpannedError>,
    },

    #[error("not found: {0}")]
    NotFound(String),

    #[error("already exists: {0}")]
    AlreadyExists(String),

    #[error("invalid argument: {0}")]
    InvalidArgument(String),

    #[error("validation error: {0}")]
    Validation(String),

    #[error("adapter error: {0}")]
    Adapter(String),
}

pub type RbResult<T> = std::result::Result<T, RbError>;

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    #[test]
    fn rb_error_size_is_below_clippy_large_err_threshold() {
        let size = std::mem::size_of::<RbError>();
        assert!(
            size < 128,
            "RbError size ({size} bytes) must stay below Clippy's 128-byte result_large_err threshold"
        );
    }

    #[test]
    fn toml_parse_error_preserves_display_and_source() {
        let err = toml::from_str::<toml::Value>("= invalid").unwrap_err();
        let rb_err = RbError::TomlParse {
            path: PathBuf::from("sample.toml"),
            source: Box::new(err),
        };
        let rendered = rb_err.to_string();
        assert!(
            rendered.contains("TOML parse error in sample.toml:"),
            "unexpected display output: {rendered}"
        );
        assert!(Error::source(&rb_err).is_some());
    }

    #[test]
    fn ron_parse_error_preserves_display_and_source() {
        let err = ron::from_str::<ron::Value>("not valid ron (((").unwrap_err();
        let rb_err = RbError::RonParse {
            path: PathBuf::from("sample.ron"),
            source: Box::new(err),
        };
        let rendered = rb_err.to_string();
        assert!(
            rendered.contains("RON parse error in sample.ron:"),
            "unexpected display output: {rendered}"
        );
        assert!(Error::source(&rb_err).is_some());
    }
}
