// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Synthesized module root: crates/kr-render/src/lib.rs (not emitted directly in binary .rodata/.rdata)

pub mod anim;
pub mod canvas_text;
pub mod counter;
pub mod custom;
pub mod env;
pub mod fast;
pub mod frame;
pub mod geom;
pub mod gpu;
pub mod graph;
pub mod krunker;
pub mod models;
pub mod paint;
pub mod particles;
pub mod player;
pub mod pmrem;
pub mod post;
pub mod primitives;
pub mod pull;
pub mod renderer;
pub mod resources;
pub mod scene;
pub mod shaders;
pub mod ui_types;
pub mod vshadow;
pub mod vsplit;
pub mod wgpu_renderer;

pub use ui_types::{UiDrawList, UiFont, UiImage, UiQuad, UiText, UiTextureId};
pub use wgpu_renderer::{KrRenderer, RenderError};
