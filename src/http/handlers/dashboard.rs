use laravel::auth::{Authenticated, MustVerifyEmail};
use laravel::inertia;
use laravel::prelude::*;

use crate::models::User;

pub async fn show(user: Authenticated<User>) -> Response {
    if !user.has_verified_email() {
        return Redirect::to("/verify-email").into_response();
    }

    inertia::render("dashboard", ()).into_response()
}
