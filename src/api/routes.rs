use actix_web::web;

use crate::api::handlers::{auth, conversations, friends, messages, system};
use crate::api::middleware::auth::JwtAuth;
use crate::api::ws;
use crate::config::json_config;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.app_data(web::JsonConfig::default().error_handler(json_config::json_error_handler));
    cfg.route("/health", web::get().to(system::health));
    cfg.service(
        web::scope("/api/v1")
            .service(
                web::scope("/auth")
                    .route("/register", web::post().to(auth::register))
                    .route("/login", web::post().to(auth::login))
                    .route("/refresh", web::post().to(auth::refresh))
                    .route("/logout", web::post().to(auth::logout)),
            )
            .service(
                web::scope("")
                    .wrap(JwtAuth::new())
                    .service(
                        web::scope("/conversations")
                            .route("", web::get().to(conversations::list))
                            .route("", web::post().to(conversations::create))
                            .route("/{id}", web::get().to(conversations::get))
                            .route("/{id}", web::patch().to(conversations::update))
                            .route("/{id}", web::delete().to(conversations::delete))
                            .route("/{id}/messages", web::get().to(messages::list))
                            .route("/{id}/messages", web::post().to(messages::send)),
                    )
                    .service(
                        web::scope("/friends")
                            .route("", web::get().to(friends::list))
                            .route("/{id}", web::delete().to(friends::delete))
                            .route("/search", web::post().to(friends::search))
                            .route("/requests", web::get().to(friends::list_requests))
                            .route("/requests", web::post().to(friends::send_request))
                            .route("/requests/accept", web::post().to(friends::accept_request))
                            .route("/block", web::post().to(friends::block)),
                    )
                    .service(web::scope("/ws").route("/{conv_id}", web::get().to(ws::connect)))
                    .service(
                        web::scope("/messages").route("", web::post().to(messages::send_root)),
                    ),
            ),
    );
}
