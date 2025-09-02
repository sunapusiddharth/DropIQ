pub mod auth;
pub mod files;
pub mod subscription;
pub mod shares;
pub mod ai_routes;

use actix_web::web;

pub fn init_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/api")
        .configure(auth::init_routes)
        .configure(files::init_routes)
        .configure(subscription::init_routes)
        .configure(shares::init_routes)
        .configure(ai_routes::init_routes)
    );
}