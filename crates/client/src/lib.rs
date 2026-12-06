#![recursion_limit = "1024"]

pub mod window_state;
pub mod app;
pub mod graphics;
pub mod camera3d;
pub mod texture;
pub mod model3d;
pub mod resource;
pub mod instance3d;
pub mod rendering;
pub mod model3d_node;
pub mod skinned_model3d_node;
pub mod vertex;
pub mod scene3d;
pub mod light3d;
pub mod user_context;
pub mod callbacks;
pub mod model_material;
pub mod skinned_model3d;
pub mod index_types;
pub mod character3d;
pub mod asset_manager;
pub mod egui_renderer;
pub mod particles3d;
pub mod ecs_components_common;
pub mod ecs;
pub mod event_bindings;
pub mod terrain_model;
pub mod terrain_model_node;
pub mod prop3d;
pub mod building3d;

pub use bytemuck as bytemuck;
pub use egui as egui;
pub use futures as futures;
pub use web_time as web_time;
pub use glam as glam;
pub use simple_particles as simple_particles;