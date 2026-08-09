use regex::Regex;
use std::ops::Deref;
use std::sync::LazyLock;

static EMAIL_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$").unwrap());

/// Doc test
/// Should fail to compile because `as_mut` should not be implemented in this lib,
/// to keep invariant of valid email inside, so users cannot call it and modify outside
///  let s = email.as_mut();
///          ^^^^ cannot borrow as mutable
/// ```complie_fail
/// use task_1_5::EmailString;
/// let mut email = EmailString::new("ievgen.gavrysh@gmail.com").unwrap();
/// let _ = email.as_mut();
/// ```
#[derive(Debug)]
pub struct EmailString {
    raw: String,
}

impl EmailString {
    pub fn new(raw: impl Into<String>) -> Result<Self, String> {
        let raw = raw.into();
        Self::validate(&raw)?;
        Ok(EmailString { raw })
    }

    pub fn try_modify<F>(&mut self, f: F) -> Result<(), String>
    where
        F: FnOnce(&mut String),
    {
        let mut temp = self.raw.clone();
        f(&mut temp);

        Self::validate(&temp)?;

        self.raw = temp;
        Ok(())
    }

    fn validate(target: &str) -> Result<(), String> {
        match EMAIL_REGEX.is_match(target) {
            true => Ok(()),
            false => Err(format!(
                "invalid email address: provided string('{}') does not match regexp({})",
                target, *EMAIL_REGEX
            )),
        }
    }
}

impl TryFrom<&str> for EmailString {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.to_string().try_into()
    }
}

impl TryFrom<String> for EmailString {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        EmailString::new(value)
    }
}

impl Deref for EmailString {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        self.raw.as_ref()
    }
}

impl AsRef<str> for EmailString {
    fn as_ref(&self) -> &str {
        self.raw.as_ref()
    }
}

/// Avoid this as it breaks EmailString invariant
/// ```rust
/// impl AsMut<str> for EmailString {
///     fn as_mut(&mut self) -> &mut str {
///         self.raw.as_mut()
///     }
/// }
/// ```

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_email_creates_email_string() {
        let email = "ievgen.gavrysh@gmail.com";
        assert_eq!(EmailString::new(email.to_string()).unwrap().as_ref(), email);
    }

    #[test]
    fn test_valid_email_creates_email_string2() {
        let email = "ievgen.gavrysh@gmail.com";
        let output: EmailString = email.try_into().unwrap();
        assert!(output.eq(email));
    }

    #[test]
    fn test_invalid_email_errors_creating_email_string() {
        let email = "foobar";
        let res: Result<EmailString, _> = email.try_into();
        let err = res.expect_err("expected to fail as 'foobar' is not a valid email address");
        assert!(
            err.starts_with("invalid email address"),
            "unexpected error message: {err}"
        );
    }

    #[test]
    fn test_deref_for_valid_email_string() {
        let email_str_input = "ievgen.gavrysh@gmail.com";
        let email = EmailString::new(email_str_input).unwrap();
        assert_eq!(email.len(), email_str_input.len());
    }

    #[test]
    fn test_as_ref_for_valid_email_string() {
        let email_str_input = "ievgen.gavrysh@gmail.com";
        let email = EmailString::new(email_str_input).unwrap();
        let raw_str = email.as_ref();
        assert_eq!(raw_str.len(), email_str_input.len());
    }

    #[test]
    fn test_try_modify_with_valid_string() {
        let email_string_input = "ievgen.gavrysh@gmail.com";
        let mut email = EmailString::new(email_string_input).unwrap();
        let res = email.try_modify(|val| {
            val.make_ascii_uppercase();
        });
        res.expect("expected operation to succeed");
    }

    #[test]
    fn test_try_modify_with_invalid_string() {
        let email_string_input = "ievgen.gavrysh@gmail.com";
        let email_string_input2 = "foobar";
        let mut email = EmailString::new(email_string_input).unwrap();
        let res = email.try_modify(|val| {
            *val = email_string_input2.to_owned();
        });
        let err = res.expect_err("expected operation to return an error");
        assert!(
            err.starts_with("invalid email address"),
            "expected error to start with 'invalid email address', got: '{err}'"
        );
    }
}