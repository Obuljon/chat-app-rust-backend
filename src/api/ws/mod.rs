use actix_web::{ web, HttpRequest, HttpResponse };
use futures::StreamExt;
use tracing::{ field, instrument, warn };
use uuid::Uuid;

use crate::api::middleware::auth::AuthUser;
use crate::api::AppState;
use crate::domain::error::AppError;

#[instrument(skip(state, req, stream), fields(conversation_id = %conversation_id, user_id = %user.user_id))]
pub async fn connect(
    conversation_id: web::Path<Uuid>,
    req: HttpRequest,
    stream: web::Payload,
    state: web::Data<AppState>,
    user: web::ReqData<AuthUser>
) -> Result<HttpResponse, AppError> {
    let conv_id = conversation_id.into_inner();
    state.conversations.get(user.user_id, conv_id).await?;

    let (response, mut session, mut msg_stream) = actix_ws
        ::handle(&req, stream)
        .map_err(|err| AppError::Internal(anyhow::anyhow!(err.to_string())))?;

    tracing::Span::current().record("conversation_id", &field::display(conv_id));

    actix_web::rt::spawn(async move {
        while let Some(message) = msg_stream.next().await {
            match message {
                Ok(actix_ws::Message::Text(text)) => {
                    if let Err(err) = session.text(format!("ack: {text}")).await {
                        warn!(error = %err, "failed to send ws text");
                        break;
                    }
                }
                Ok(actix_ws::Message::Binary(data)) => {
                    if let Err(err) = session.binary(data).await {
                        warn!(error = %err, "failed to send ws binary");
                        break;
                    }
                }
                Ok(actix_ws::Message::Ping(bytes)) => {
                    if let Err(err) = session.pong(&bytes).await {
                        warn!(error = %err, "failed to send ws pong");
                        break;
                    }
                }
                Ok(actix_ws::Message::Close(reason)) => {
                    let _ = session.close(reason).await;
                    break;
                }
                Ok(actix_ws::Message::Pong(_)) => {}
                Ok(actix_ws::Message::Continuation(_)) => {}
                Ok(actix_ws::Message::Nop) => {}
                Err(err) => {
                    warn!(error = %err, "ws stream error");
                    break;
                }
            }
        }
    });

    Ok(response)
}
