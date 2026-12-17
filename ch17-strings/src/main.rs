use std::borrow::Cow;

fn get_name() -> Cow<'static, str> {
    match std::env::var("USER").ok() {
        Some(v) => Cow::Owned(v),
        None => Cow::Borrowed("whoever you are"),
    }
}

#[derive(Debug, Clone)]
pub struct User {
    name: String,
    password: String,
}

impl User {
    pub const MIN_PASSWORD_LENGTH: usize = 8;
    pub const MAX_PASSWORD_LENGTH: usize = 256;
    pub const SPECIAL_CHARACTERS: [char; 4] = ['!', '@', '#', '$'];
}

#[derive(Debug)]
pub enum UserPasswordValidationError {
    TooShort { actual: usize },
    TooLong { actual: usize },
    NoSpecialCharacter,
}

impl UserPasswordValidationError {
    pub fn message(&self) -> Cow<'static, str> {
        match self {
            Self::TooShort { actual } => Cow::Owned(format!(
                "password must be at least {} characters; got {actual}",
                User::MIN_PASSWORD_LENGTH,
            )),
            Self::TooLong { actual} => Cow::Owned(format!(
                "password must be at most {} characters; got {actual}",
                User::MAX_PASSWORD_LENGTH,
            )),
            Self::NoSpecialCharacter => Cow::Borrowed("password must contain a special char") 
        }
    }
}

impl std::fmt::Display for UserPasswordValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message().as_ref())
    }
}

impl std::error::Error for UserPasswordValidationError {}

impl User {
    fn new(name: String, password: String) -> Result<Self, UserPasswordValidationError> {
        Self::validate_password(&password)?;
        Ok(User { name, password })
    }

    fn validate_password(password: &str) -> Result<(), UserPasswordValidationError> {
        Self::validate_password_length(password)?;
        Self::validate_password_special_characters(password)?;
        Ok(())
    }

    fn validate_password_length(password: &str) -> Result<(), UserPasswordValidationError> {
        let actual = password.chars().count();
        match actual {
            length if length < User::MIN_PASSWORD_LENGTH => {
                Err(UserPasswordValidationError::TooShort { actual })
            }
            length if length > User::MAX_PASSWORD_LENGTH => {
                Err(UserPasswordValidationError::TooLong { actual })
            }
            _ => Ok(()),
        }
    }

    fn validate_password_special_characters(
        password: &str,
    ) -> Result<(), UserPasswordValidationError> {
        if password.contains(&User::SPECIAL_CHARACTERS) {
            Ok(())
        } else {
            Err(UserPasswordValidationError::NoSpecialCharacter)
        }
    }
}

fn main() {
    let errors = [
        UserPasswordValidationError::TooShort { actual: 3 },
        UserPasswordValidationError::TooLong { actual: 300 },
        UserPasswordValidationError::NoSpecialCharacter,
    ];

    for error in errors {
        println!("{error}");
    }
}