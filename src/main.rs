use std::io;
use std::sync::Arc;

use actix_web::{middleware::NormalizePath, web, App, HttpServer};
use actix_web_prom::PrometheusMetricsBuilder;

use ai_chat_backend::api::middleware::request_id::RequestId;
use ai_chat_backend::api::routes;
use ai_chat_backend::api::AppState;
use ai_chat_backend::config::Settings;
use ai_chat_backend::domain::use_cases::auth::AuthUseCase;
use ai_chat_backend::domain::use_cases::chat::SendMessageUseCase;
use ai_chat_backend::domain::use_cases::conversations::ConversationUseCase;
use ai_chat_backend::infrastructure::cache::redis::RedisMessageCache;
use ai_chat_backend::infrastructure::db::conversation_repo::PgConversationRepo;
use ai_chat_backend::infrastructure::db::message_repo::PgMessageRepo;
use ai_chat_backend::infrastructure::db::pool::create_pool;
use ai_chat_backend::infrastructure::db::user_repo::PgUserRepo;
use ai_chat_backend::telemetry;

#[actix_web::main]
async fn main() -> io::Result<()> {
    let settings = Settings::from_env().map_err(|err| io::Error::new(io::ErrorKind::Other, err))?;
    telemetry::init(&settings);

    let db_pool = create_pool(&settings.database)
        .await
        .map_err(|err| io::Error::new(io::ErrorKind::Other, err))?;

    let redis_pool = RedisMessageCache::create_pool(&settings.redis)
        .map_err(|err| io::Error::new(io::ErrorKind::Other, err))?;

    let message_repo = PgMessageRepo::new(db_pool.clone());
    let conversation_repo = PgConversationRepo::new(db_pool.clone());
    let user_repo = PgUserRepo::new(db_pool.clone());
    let message_cache = RedisMessageCache::new(redis_pool.clone());

    let send_message = SendMessageUseCase::new(
        Arc::new(message_repo),
        Arc::new(conversation_repo.clone()),
        Arc::new(message_cache),
    );

    let conversations = ConversationUseCase::new(Arc::new(conversation_repo));
    let auth = AuthUseCase::new(Arc::new(user_repo));

    let state = AppState {
        send_message,
        conversations,
        auth,
        jwt_secret: settings.auth.jwt_secret.clone(),
        jwt_access_ttl_minutes: settings.auth.jwt_access_ttl_minutes,
    };

    let bind_addr = format!("{}:{}", settings.server.host, settings.server.port);

    let prometheus = PrometheusMetricsBuilder::new("api")
        .endpoint("/metrics")
        .build()
        .map_err(|err| io::Error::new(io::ErrorKind::Other, err))?;

    HttpServer::new(move || {
        App::new()
            .wrap(prometheus.clone())
            .app_data(web::Data::new(state.clone()))
            .wrap(tracing_actix_web::TracingLogger::default())
            .wrap(RequestId::new())
            .wrap(NormalizePath::trim())
            .configure(routes::configure)
    })
    .bind(bind_addr)?
    .run()
    .await
}
