use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{auth, dashboard, settings, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    // === Guest only ===
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route
            .post("/login", auth::login)
            .middleware(Throttle::per_minute(5).bucket("login"));
        route.get("/register", auth::show_register);
        route
            .post("/register", auth::register)
            .middleware(Throttle::per_minute(5).bucket("register"));
        route.get("/forgot-password", auth::show_forgot_password);
        route
            .post("/forgot-password", auth::send_reset_link)
            .middleware(Throttle::per_minute(5).bucket("password-reset"));
        route.get("/reset-password/{token}", auth::show_reset_password);
        route.post("/reset-password", auth::reset_password);
    });

    route.post("/logout", auth::logout).middleware(Authenticate);

    // === Authenticated — verification belum tentu selesai ===
    route.middleware(Authenticate).group(|route| {
        route.get("/verify-email", auth::show_verification_notice);
        route
            .post("/verify-email", auth::resend_verification)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/verify-email/{id}/{hash}", auth::verify_email)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));

        // Settings — tidak butuh email verified (sesuai MIGRATION.md)
        route.get("/settings/profile", settings::profile);
        route.patch("/settings/profile", settings::update_profile);
        route.delete("/settings/profile", settings::destroy);

        route.redirect("/settings", "/settings/profile");
        route.get("/settings/security", settings::security);
        route
            .put("/settings/password", settings::update_password)
            .middleware(Throttle::per_minute(6).bucket("user-password-update"));
        route.get("/settings/appearance", settings::appearance);
    });

    // === Dashboard — butuh auth + verified (dicek di handler) ===
    route.get("/dashboard", dashboard::show).middleware(Authenticate);

    route.fallback(async || laravel::abort(404));
}
