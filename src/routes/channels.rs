use laravel::broadcast::Channels;
use laravel::prelude::*;

use crate::models::User;

pub fn routes(channel: &mut Channels) {
    channel.private("monitor.{user_id}", monitor);
}

/// Each account listens only to its own monitor.
async fn monitor(Params(user_id): Params<u64>, user: Authenticated<User>) -> bool {
    user.id == user_id
}
