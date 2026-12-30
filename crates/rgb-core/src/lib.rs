//! O que o motor e a janela do Kage RGB dividem: cores, efeitos e a configuração. Nada aqui fala com o Windows nem com as luzes.

pub mod album;
pub mod color;
pub mod config;
pub mod effect;
pub mod memory;
pub mod own;
pub mod release;
pub mod state;

pub use album::Album;
pub use color::{Color, Order, Rgb};
pub use config::{Config, Group, Night, Kind, Part, Port, Preset, Scene, Spot, WindowPlace, now};
pub use effect::{Effect, Family, Live, Traits, Tune};
pub use own::{Layer, Own};
pub use state::State;
