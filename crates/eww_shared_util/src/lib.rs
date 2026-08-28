pub mod locale;
pub mod span;
pub mod wrappers;

pub use locale::*;
pub use span::*;
pub use wrappers::*;

/// Quote one argument for safe interpolation into a POSIX shell command.
pub fn shell_quote(value: impl std::fmt::Display) -> String {
    format!("'{}'", value.to_string().replace('\'', "'\"'\"'"))
}

#[cfg(test)]
mod tests {
    use super::shell_quote;

    #[test]
    fn quotes_shell_arguments() {
        assert_eq!(shell_quote("hello world"), "'hello world'");
        assert_eq!(shell_quote("a'b"), "'a'\"'\"'b'");
        assert_eq!(shell_quote("$(touch nope)"), "'$(touch nope)'");
    }
}

#[macro_export]
macro_rules! snapshot_debug {
    ( $($name:ident => $test:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() { ::insta::assert_debug_snapshot!($test); }
        )*
    };
}
#[macro_export]
macro_rules! snapshot_string {
    ( $($name:ident => $test:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() { ::insta::assert_snapshot!($test); }
        )*
    };
}

#[macro_export]
macro_rules! snapshot_ron {
    ( $($name:ident => $test:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                ::insta::with_settings!({sort_maps => true}, {
                    ::insta::assert_ron_snapshot!($test);
                });
            }
        )*
    };
}
