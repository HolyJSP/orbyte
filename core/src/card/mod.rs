//! NVIDIA's and AMD's video encoders, spoken to directly instead of through Windows. That gives the settings
//! that make a picture better at the same bitrate, which Windows' own way doesn't offer.
//!
//! Nothing here belongs to one system: the app hands over the driver's start function, the graphics device and
//! the textures. The tests hand over a pretend driver that is as strict as the real one is meant to be.
pub mod amd;
#[rustfmt::skip]
mod amd_api;
#[rustfmt::skip]
mod nv_api;
pub mod nvidia;

use crate::codec::{Codec, Frame, Parser};
use crate::h264::Order;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Textures that take turns. Two B-frames, one being encoded, one waiting, and some room for a hiccup.
pub const SLOTS: usize = 8;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Effort {
    /// Only the encoder's own part of the graphics card, so a game loses nothing.
    Light,
    /// A quick look ahead at each picture, and more bits where the eye notices.
    Balanced,
    Best,
}

#[derive(Clone, Copy, Debug)]
pub struct Want {
    pub w: u32,
    pub h: u32,
    pub fps: u32,
    pub kbps: u32,
    pub codec: Codec,
    /// Seconds between keyframes.
    pub key_secs: u32,
    pub bframes: u32,
    pub effort: Effort,
}

pub enum Took {
    /// When it's shown in microseconds, the texture that's free again, and the picture.
    Frame(u64, usize, Vec<u8>),
    /// Nothing yet.
    Later,
    /// Everything has come out.
    Over,
}

pub trait Card: Send {
    /// B-frames in a row that it really makes, which can be fewer than asked for.
    fn bframes(&self) -> u32;
    /// Parameter sets, for encoders that give them apart from the pictures.
    fn header(&self) -> Vec<u8> {
        vec![]
    }
    /// Encode the picture in this texture.
    fn send(&mut self, slot: usize, us: u64, key: bool, kbps: u32) -> Result<(), String>;
    /// `rush`: no new picture came for a moment, so don't leave the last one waiting.
    fn take(&mut self, rush: bool) -> Result<Took, String>;
    /// No more pictures are coming. `take` then gives what's left.
    fn finish(&mut self) -> Result<(), String>;
}

/// What the app shares with the encoder's thread.
pub struct Desk {
    pub key: Arc<AtomicBool>,
    /// Bitrate to use from now on, in kbps.
    pub rate: Arc<AtomicU32>,
    /// Textures nobody is using.
    pub free: Arc<Mutex<Vec<usize>>>,
    pub order: Arc<Mutex<Order>>,
}

/// Runs an encoder until `rx` closes. Each picture arrives as a texture number and its time.
pub fn run(mut card: Box<dyn Card>, codec: Codec, rx: Receiver<(usize, u64)>, desk: Desk, mut out: impl FnMut(u64, Frame)) -> Result<(), String> {
    let mut parser = Parser::new(codec);
    let mut give = |head: &dyn Fn() -> Vec<u8>, us: u64, slot: usize, d: Vec<u8>| {
        desk.free.lock().unwrap().push(slot);
        let mut f = parser.frame(&d);
        if f.key && f.config.is_none() {
            parser.frame(&head());
            f = parser.frame(&d);
        }
        if !f.data.is_empty() {
            let (dts, cts) = desk.order.lock().unwrap().take(us, f.key);
            f.cts = cts;
            out(dts, f);
        }
    };
    let mut idle = false; // everything has come out, so there's nothing to look for
    loop {
        match rx.recv_timeout(Duration::from_millis(if idle { 500 } else { 3 })) {
            Ok((slot, us)) => {
                idle = false;
                card.send(slot, us, desk.key.swap(false, Relaxed), desk.rate.load(Relaxed))?;
                while let Took::Frame(us, slot, d) = card.take(false)? {
                    give(&|| card.header(), us, slot, d);
                }
            }
            Err(RecvTimeoutError::Timeout) => loop {
                match card.take(true)? {
                    Took::Frame(us, slot, d) => give(&|| card.header(), us, slot, d),
                    Took::Later => break,
                    Took::Over => {
                        idle = true;
                        break;
                    }
                }
            },
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    card.finish()?;
    let until = Instant::now() + Duration::from_secs(2);
    while Instant::now() < until {
        match card.take(true)? {
            Took::Frame(us, slot, d) => give(&|| card.header(), us, slot, d),
            Took::Later => std::thread::sleep(Duration::from_millis(1)),
            Took::Over => break,
        }
    }
    Ok(())
}

/// Something the graphics driver owns. It may be used from any one thread at a time.
#[derive(Clone, Copy)]
struct Ptr(*mut c_void);
unsafe impl Send for Ptr {}

#[cfg(test)]
mod tests;
