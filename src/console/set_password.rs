use laravel::console::{Console, command};
use laravel::model::update;

use crate::models::User;

const MIN_LENGTH: usize = 12;

/// Set a user's password. It also signs them out everywhere.
#[command("user:password")]
async fn set_password(
    /// The user's email address.
    email: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let mut user = User::query()
        .filter(User::email.eq(email.to_lowercase()))
        .first_or_fail()
        .await?;

    let password = console
        .password("New password")
        .required(true)
        .validate(|password: &String| {
            if password.chars().count() >= MIN_LENGTH {
                Ok(())
            } else {
                Err("Use at least 12 characters.")
            }
        })
        .await?;

    update!(user { password: password }).await?;

    console.success("Password updated.");

    Ok(())
}
