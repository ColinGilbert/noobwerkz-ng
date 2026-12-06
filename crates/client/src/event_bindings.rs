use std::collections::HashMap;

pub enum GameEvent {
    CameraBack,
    CameraForward,
    CameraLeft,
    CameraRight,
}

pub struct EventsContext {
    pub keybindings: HashMap<winit::keyboard::KeyCode, GameEvent>,
}