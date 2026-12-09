use laravel::prelude::*;

use crate::http::handlers::app;

pub fn routes(route: &mut Router) {
    route.get("/", app::show);

    route.fallback(async || laravel::abort(404));
}
