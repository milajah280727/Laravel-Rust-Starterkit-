// Route helpers for the Laravel Rust port.
//
// Laravel Rust has no Wayfinder/Ziggy route generator, so these helpers keep the
// starter kit's `route()` / `route.form()` call sites working with plain paths.

export type FormRoute = {
    action: string;
    method: 'get' | 'post' | 'put' | 'patch' | 'delete';
};

export const home = () => '/';
export const dashboard = () => '/dashboard';
export const login = () => '/login';
export const register = () => '/register';
export const logout = () => '/logout';
