use std::sync::mpsc::{Receiver, Sender};

use serde::{Serialize, de::DeserializeOwned};

/// 受信したデータのデコードは、ゲームのスレッドとは別の場所で行う。
/// デコードに失敗した場合は、その通信路を切断として扱う。
pub trait MessageChannel {
    fn into_mpsc<T: Send + 'static>(
        self,
        encode: fn(&T) -> Vec<u8>,
        decode: fn(&[u8]) -> anyhow::Result<T>,
    ) -> (Sender<T>, Receiver<T>);
}

pub fn into_message_mpsc<T>(channel: impl MessageChannel) -> (Sender<T>, Receiver<T>)
where
    T: Serialize + DeserializeOwned + Send + 'static,
{
    channel.into_mpsc(
        |msg| rmp_serde::to_vec(msg).unwrap(),
        |input| Ok(rmp_serde::from_slice(input)?),
    )
}
