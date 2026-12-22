use anyhow::Result;
use junowen_connection::signaling_server::{
    custom::{PostSharedRoomKeepRequestBody, PostSharedRoomKeepResponse},
    room::{
        PostRoomJoinRequestBody, PostRoomJoinResponse, PostRoomKeepResponse,
        PutRoomResponseAnswerBody,
    },
};
use tracing::info;
use uuid::Uuid;

use crate::database::{PutError, SharedRoomOpponentAnswer, SharedRoomTables};
use crate::routes::room_utils::RETRY_AFTER_INTERVAL_SEC;
use crate::routes::room_utils::{now_sec, ttl_sec};

use super::find_guest;

pub async fn post_room_keep(
    db: &impl SharedRoomTables,
    name: &str,
    body: PostSharedRoomKeepRequestBody,
) -> Result<PostSharedRoomKeepResponse> {
    let key = body.into_key();
    if Uuid::parse_str(&key).is_err() {
        return Ok(PostRoomKeepResponse::BadRequest);
    }
    if !db
        .keep_room(name.to_owned(), key, ttl_sec(now_sec()))
        .await?
    {
        return Ok(PostRoomKeepResponse::BadRequest);
    }
    Ok(
        if let Some(answer) = find_guest(db, name.to_owned()).await? {
            PostRoomKeepResponse::Ok(PutRoomResponseAnswerBody::new(answer.into_sdp()))
        } else {
            let retry_after = RETRY_AFTER_INTERVAL_SEC;
            PostRoomKeepResponse::NoContent { retry_after }
        },
    )
}

pub async fn post_room_join(
    db: &impl SharedRoomTables,
    name: &str,
    body: PostRoomJoinRequestBody,
) -> Result<PostRoomJoinResponse> {
    let answer =
        SharedRoomOpponentAnswer::new(name.to_owned(), body.into_answer(), ttl_sec(now_sec()));
    match db.put_room_opponent_answer(answer).await {
        Ok(()) => {
            info!("[Shared Room] Answered: {}", name);
            Ok(PostRoomJoinResponse::Ok)
        }
        Err(PutError::Conflict) => Ok(PostRoomJoinResponse::Conflict),
        Err(PutError::Unknown(err)) => Err(err),
    }
}
