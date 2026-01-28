//! Testing assertion macros

/// Assert that a response has a specific status code
#[macro_export]
macro_rules! assert_status {
    ($response:expr, $status:expr) => {
        assert_eq!(
            $response.status(),
            $status,
            "Expected status {}, got {}",
            $status,
            $response.status()
        );
    };
}

/// Assert that a response is successful (2xx)
#[macro_export]
macro_rules! assert_success {
    ($response:expr) => {
        assert!(
            $response.is_success(),
            "Expected success status, got {}",
            $response.status()
        );
    };
}

/// Assert that a JSON response contains a field with expected value
#[macro_export]
macro_rules! assert_json_field {
    ($json:expr, $field:expr, $expected:expr) => {
        assert_eq!(
            $json[$field], $expected,
            "Expected {}={:?}, got {:?}",
            $field, $expected, $json[$field]
        );
    };
}

/// Assert that a JSON response contains a field
#[macro_export]
macro_rules! assert_json_has {
    ($json:expr, $field:expr) => {
        assert!(
            !$json[$field].is_null(),
            "Expected field '{}' to exist",
            $field
        );
    };
}

/// Assert that a result is Ok
#[macro_export]
macro_rules! assert_ok {
    ($result:expr) => {
        assert!($result.is_ok(), "Expected Ok, got Err: {:?}", $result.err());
    };
}

/// Assert that a result is Err
#[macro_export]
macro_rules! assert_err {
    ($result:expr) => {
        assert!($result.is_err(), "Expected Err, got Ok");
    };
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    #[test]
    fn test_assert_json_field() {
        let json = json!({"name": "Alice", "age": 30});
        assert_json_field!(json, "name", "Alice");
        assert_json_field!(json, "age", 30);
    }

    #[test]
    fn test_assert_json_has() {
        let json = json!({"name": "Alice"});
        assert_json_has!(json, "name");
    }

    #[test]
    fn test_assert_ok() {
        let result: Result<i32, &str> = Ok(42);
        assert_ok!(result);
    }

    #[test]
    fn test_assert_err() {
        let result: Result<i32, &str> = Err("error");
        assert_err!(result);
    }
}
