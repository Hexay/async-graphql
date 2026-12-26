use std::{
    collections::HashMap,
    sync::{Arc, LazyLock, RwLock},
};

use regex::Regex;

use crate::{InputType, InputValueError};

/// Returns the compiled expression, or `None` if it is invalid.
///
/// Compiling takes much longer than matching, so every expression is only
/// compiled once.
fn compiled(regex: &'static str) -> Option<Arc<Regex>> {
    static CACHE: LazyLock<RwLock<HashMap<&'static str, Option<Arc<Regex>>>>> =
        LazyLock::new(Default::default);

    if let Some(re) = CACHE.read().unwrap().get(regex) {
        return re.clone();
    }
    let re = Regex::new(regex).ok().map(Arc::new);
    CACHE.write().unwrap().insert(regex, re.clone());
    re
}

pub fn regex<T: AsRef<str> + InputType>(
    value: &T,
    regex: &'static str,
) -> Result<(), InputValueError<T>> {
    if compiled(regex).is_some_and(|re| re.is_match(value.as_ref())) {
        Ok(())
    } else {
        Err(format_args!("value doesn't match expected format '{}'", regex).into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_url() {
        assert!(regex(&"123".to_string(), "^[0-9]+$").is_ok());
        assert!(regex(&"12a3".to_string(), "^[0-9]+$").is_err());
        assert!(regex(&"abc".to_string(), "^[a-z]+$").is_ok());
        assert!(regex(&"123".to_string(), "^[a-z]+$").is_err());
    }

    #[test]
    fn test_invalid_expression() {
        assert!(regex(&"123".to_string(), "[").is_err());
        assert!(regex(&"123".to_string(), "[").is_err());
    }
}
