use laravel::console::{Console, command};
use laravel::model::update;

use crate::models::User;
use crate::plans;

/// Move an account to another plan, until billing can do it.
#[command("plans:set")]
async fn set_plan(console: &mut Console, email: String, plan: String) -> laravel::Result<()> {
    if plans::find(&plan).is_none() {
        console.error(format!("Unknown plan \"{plan}\". Use free, pro or team."));
        return Ok(());
    }

    let Some(mut user) = User::first_where(User::email.eq(email.as_str())).await? else {
        console.error(format!("No account with email {email}"));
        return Ok(());
    };

    update!(user { plan: plan.as_str() }).await?;
    console.line(format!("{email} is now on the {plan} plan"));

    Ok(())
}
