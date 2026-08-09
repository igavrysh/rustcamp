use std::borrow::Cow;
use std::env;
use std::ffi::{OsStr, OsString};

pub fn get_config_path() -> Result<Cow<'static, OsStr>, &'static OsStr> {
    get_config_path_from(env::args_os().skip(1), |key| env::var_os(key))
}

fn get_config_path_from<I, F>(
    mut args: I,
    get_env: F,
) -> Result<Cow<'static, OsStr>, &'static OsStr>
where
    I: Iterator<Item = OsString>,
    F: FnOnce(&str) -> Option<OsString>
{
    while let Some(arg) = args.next() {
        if arg.as_encoded_bytes() == b"--config"
            || arg.as_encoded_bytes() == b"-c" {
            return match args.next() {
                Some(arg) => Ok(Cow::Owned(arg)),
                None => Err(OsStr::new("--config requires one argument")),
            }
        }
    }

    if let Some(env_val) = get_env("APP_CONF") {
        if env_val.is_empty() {
            return Err(OsStr::new("APP_CONF environment variable is empty"))
        }
        Ok(Cow::Owned(env_val))
    } else {
        Ok(Cow::Borrowed(OsStr::new("/etc/app/app.conf")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::borrow::Cow;
    use std::ffi::{OsStr, OsString};

    fn make_args(args: &[&str]) -> impl Iterator<Item = OsString> {
        args.iter().map(OsString::from).collect::<Vec<_>>().into_iter()
    }

    #[test]
    fn test_cli_config_long_flag() {
        let args = make_args(&["--config", "/custom/path.conf"]);
        let res = get_config_path_from(args, |_| None);
        let path = res.unwrap();

        assert_eq!(path, OsStr::new("/custom/path.conf"));
        assert!(matches!(path, Cow::Owned(_)));
    }

    #[test]
    fn test_cli_config_short_flag() {
        let args = make_args(&["-c", "/custom/short.conf"]);
        let res = get_config_path_from(args, |_| None);
        let path = res.unwrap();

        assert_eq!(path, OsStr::new("/custom/short.conf"));
        assert!(matches!(path, Cow::Owned(_)));
    }

    #[test]
    fn test_cli_config_missing_value_returns_err() {
        let args = make_args(&["--config"]);
        let res = get_config_path_from(args, |_| None);

        assert_eq!(res, Err(OsStr::new("--config requires one argument")));
    }

    #[test]
    fn test_env_var_fallback() {
        let args = make_args(&[]);
        let res = get_config_path_from(args, |key| {
            if key == "APP_CONF" {
                Some(OsString::from("/env/path.conf"))
            } else {
                None
            }
        });
        let path = res.unwrap();

        assert_eq!(path, OsStr::new("/env/path.conf"));
        assert!(matches!(path, Cow::Owned(_)));
    }

    #[test]
    fn test_env_var_empty_returns_err() {
        let args = make_args(&[]);
        let res = get_config_path_from(args, |key| {
            if key == "APP_CONF" {
                Some(OsString::from(""))
            } else {
                None
            }
        });

        assert_eq!(res, Err(OsStr::new("APP_CONF environment variable is empty")));
    }

    #[test]
    fn test_default_fallback() {
        let args = make_args(&[]);
        let res = get_config_path_from(args, |_| None);
        let path = res.unwrap();

        assert_eq!(path, OsStr::new("/etc/app/app.conf"));
        assert!(matches!(path, Cow::Borrowed(_)));
    }

    #[test]
    fn test_cli_overrides_env_var() {
        let args = make_args(&["--config", "/cli/path.conf"]);
        let res = get_config_path_from(args, |key| {
            if key == "APP_CONF" {
                Some(OsString::from("/env/path.conf"))
            } else {
                None
            }
        });
        let path = res.unwrap();

        assert_eq!(path, OsStr::new("/cli/path.conf"));
        assert!(matches!(path, Cow::Owned(_)));
    }
}