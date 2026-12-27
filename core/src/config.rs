//! Where a stream goes.
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Destination {
    pub name: String,
    pub url: String,
    pub key: String,
    pub enabled: bool,
    /// Send the separate VOD sound too (Twitch).
    #[serde(default)]
    pub vod: bool,
    /// Takes HEVC and AV1 as well as H.264.
    #[serde(default)]
    pub modern: bool,
}
