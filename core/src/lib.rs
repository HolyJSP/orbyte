//! Orbyte's platform-independent parts.
//!
//! `amf0`, `engine`, `media`, `output`, `rtmp` and `stretch` come from OBS-InstaDelay (MIT).

pub mod aac;
pub mod adapt;
pub mod amf0;
pub mod camera;
pub mod card;
pub mod clip;
pub mod codec;
pub mod config;
pub mod cover;
pub mod dsp;
pub mod emotes;
pub mod games;
pub mod profiles;
pub mod webdock;
pub mod engine;
pub mod feeds;
pub mod flv;
pub mod h264;
pub mod lean;
pub mod live;
pub mod log;
pub mod look;
pub mod marks;
pub mod media;
pub mod mixer;
pub mod mp4;
pub mod obs;
pub mod output;
pub mod plugins;
pub mod remote;
pub mod replay;
pub mod rtmp;
pub mod sites;
pub mod speed;
pub mod standin;
pub mod state;
pub mod find;
pub mod guard;
pub mod stretch;
pub mod twitch;
pub mod update;

/// Log sink shared across tasks.
pub type Logger = std::sync::Arc<dyn Fn(String) + Send + Sync>;
pub mod veil;
