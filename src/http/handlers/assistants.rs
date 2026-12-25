use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::{assistant_authorizations, assistants};
use crate::models::{Assistant, AssistantPolicy, User};
use crate::support::toast;

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let connected = assistants::of(&user).await?;

    Ok(inertia::render(
        "Assistants/Index",
        props! {
            address => assistant_authorizations::resource(),
            assistants => connected,
        },
    ))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, assistant: Assistant) -> laravel::Result<Redirect> {
    user.authorize(AssistantPolicy::disconnect, &assistant).await?;
    let name = assistant.name.clone();
    assistants::disconnect(assistant).await?;

    toast::success_naming("assistants.disconnected", &name)?;

    Ok(Redirect::to("/assistants"))
}
