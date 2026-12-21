use laravel::console::{Console, command};
use laravel::model::update;

use crate::models::User;

/// Grant or revoke the administrator role. Pass `revoke` as the second argument to remove it.
#[command("users:admin")]
async fn set_admin(console: &mut Console, email: String, action: Option<String>) -> laravel::Result<()> {
    let is_admin = action.as_deref() != Some("revoke");

    let Some(mut user) = User::first_where(User::email.eq(email.as_str())).await? else {
        console.error(format!("No account with email {email}"));
        return Ok(());
    };

    update!(user { is_admin: is_admin }).await?;
    console.line(if is_admin {
        format!("{email} is now an administrator")
    } else {
        format!("{email} is no longer an administrator")
    });

    Ok(())
}
