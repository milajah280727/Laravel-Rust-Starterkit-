use laravel::auth::{Auth, Authenticated, EmailVerification};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::auth::PASSWORD_RULES;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email, ignore = user))]
    email: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteAccount {
    #[validate(required, current_password)]
    password: Password,
}

pub async fn profile() -> Page {
    inertia::render("settings/profile", props! { mustVerifyEmail => true })
}

pub async fn update_profile(
    Authenticated(mut user): Authenticated<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    let email_changed = user.email != form.email;
    let email_verified_at = if email_changed { None } else { user.email_verified_at };

    update!(user {
        name: &form.name,
        email: &form.email,
        email_verified_at,
    })
    .await?;

    if email_changed {
        verification.send_link(&user).await?;
    }

    inertia::flash("toast", json!({ "type": "success", "message": "Profile updated." }))?;

    Ok(redirect!(profile))
}

pub async fn destroy(
    auth: Auth<User>,
    Authenticated(user): Authenticated<User>,
    Valid(_form): Valid<DeleteAccount>,
) -> laravel::Result<Redirect> {
    // Hapus user dulu. Jika gagal (misal karena constraint), user tetap login.
    user.delete().await?;
    // Jika berhasil dihapus, baru bersihkan sesi.
    auth.logout().await?;

    Ok(Redirect::to("/"))
}

pub async fn security() -> Page {
    inertia::render("settings/security", props! { passwordRules => PASSWORD_RULES })
}

pub async fn update_password(auth: Auth<User>, Valid(form): Valid<UpdatePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    inertia::flash("toast", json!({ "type": "success", "message": "Password updated." }))?;

    Ok(Redirect::back().with("status", "Password updated."))
}

pub async fn appearance() -> Page {
    inertia::render("settings/appearance", ())
}
