mod stdio_signaling;

use anyhow::{Result, bail};
use bytes::Bytes;
use junowen_connection::signaling::{
    SignalingCodeType,
    socket::{
        AsyncReadWriteSocket, SignalingSocket,
        async_read_write_socket::{SignalingClientMessage, SignalingServerMessage},
        frame::{read_frame, write_frame},
    },
};
use tokio::{
    net::windows::named_pipe::{self, NamedPipeClient},
    spawn,
};

use stdio_signaling::{print_signaling_code, read_signaling_code};

async fn connect_as_answerer(pipe: &mut NamedPipeClient) -> Result<()> {
    let SignalingClientMessage::OfferDesc(_) = read_frame(pipe).await? else {
        bail!("unexpected message");
    };
    let offer_desc = read_signaling_code("Input host's signaling code:")?;
    write_frame(pipe, SignalingServerMessage::RequestAnswer(offer_desc)).await?;
    let SignalingClientMessage::AnswerDesc(answer_desc) = read_frame(pipe).await? else {
        bail!("unexpected message");
    };
    print_signaling_code(SignalingCodeType::BattleAnswer, &answer_desc);
    println!("Waiting for host to connect...");
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let name = &format!(r"\\.\pipe\{}", env!("CARGO_PKG_NAME"));
    let server_pipe = named_pipe::ServerOptions::new().create(name).unwrap();
    let mut client_pipe = named_pipe::ClientOptions::new().open(name).unwrap();
    server_pipe.connect().await?;

    let task = spawn(async move {
        let mut socket = AsyncReadWriteSocket::new(server_pipe);
        socket.receive_signaling().await.unwrap()
    });
    connect_as_answerer(&mut client_pipe).await.unwrap();
    let (_conn, mut dc, _host) = task.await.unwrap();

    let msg = dc.recv().await.unwrap();
    println!("msg: {:?}", msg);
    dc.message_sender
        .send(Bytes::from_iter(b"pong".iter().copied()))
        .await?;
    let msg = dc.recv().await.unwrap();
    println!("msg: {:?}", msg);
    dc.message_sender
        .send(Bytes::from_iter(b"pong".iter().copied()))
        .await?;
    let msg = dc.recv().await;
    println!("msg: {:?}", msg);

    Ok(())
}
