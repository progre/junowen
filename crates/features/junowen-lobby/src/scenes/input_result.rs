use crate::scenes::LobbyScene;

/// 画面の切り替えと呼び出し元への要求は、同じ入力で両方起きることがある
pub struct OnSceneInputResult<R> {
    pub next_scene: Option<LobbyScene>,
    pub request: Option<R>,
}

impl<R> OnSceneInputResult<R> {
    pub fn none() -> Self {
        Self {
            next_scene: None,
            request: None,
        }
    }

    pub fn change_scene(scene: LobbyScene) -> Self {
        Self {
            next_scene: Some(scene),
            request: None,
        }
    }

    pub fn request(request: R) -> Self {
        Self {
            next_scene: None,
            request: Some(request),
        }
    }
}
