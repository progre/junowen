use anyhow::Result;
use junowen_connection::signaling_server::room::{DeleteRoomRequestBody, DeleteRoomResponse};
use tracing::info;

use crate::database::SharedRoomTables;

pub async fn delete_room(
    db: &impl SharedRoomTables,
    name: &str,
    body: DeleteRoomRequestBody,
) -> Result<DeleteRoomResponse> {
    if !db
        .remove_room(name.to_owned(), Some(body.into_key()))
        .await?
    {
        return Ok(DeleteRoomResponse::BadRequest);
    }
    db.remove_room_opponent_answer(name.to_owned()).await?;
    info!("[Shared Room] Removed: {}", name);
    Ok(DeleteRoomResponse::NoContent)
}
