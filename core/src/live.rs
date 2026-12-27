//! One live picture (landscape or vertical): the delay engine plus every site it goes to.
use crate::Logger;
use crate::config::Destination;
use crate::engine::{Change, Engine, EngineEvent, EngineMsg, EngineStatus};
use crate::media::{InPacket, Kind};
use crate::output::{OutputHandle, OutputStatus};
use bytes::Bytes;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tokio::runtime::Handle;
use tokio::sync::{mpsc, oneshot};

/// How far back viewers can be sent instantly: the longest delay button, and a little over.
pub const REWIND_MS: u64 = 65_000;

pub struct Live {
    tx: mpsc::Sender<EngineMsg>,
    outs: Arc<Mutex<Vec<OutputHandle>>>,
    ended: Arc<std::sync::atomic::AtomicBool>,
    lost: AtomicU64,
}

impl Live {
    pub fn start(rt: &Handle, to: Vec<Destination>, log: Logger) -> Live {
        Live::with(rt, to, REWIND_MS, log)
    }
    /// `rewind_ms` 0 keeps no history, which saves its memory when the delay isn't used.
    pub fn with(rt: &Handle, to: Vec<Destination>, rewind_ms: u64, log: Logger) -> Live {
        let _in = rt.enter();
        let outs: Arc<Mutex<Vec<OutputHandle>>> = Arc::new(Mutex::new(to.into_iter().map(|d| OutputHandle::spawn(d, log.clone())).collect()));
        let ended = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (tx, rx) = mpsc::channel(8192);
        let (o, e) = (outs.clone(), ended.clone());
        let engine = Engine::new(
            2,
            3_600_000,
            Box::new(move |ev| match ev {
                EngineEvent::Packet(p) => o.lock().unwrap().iter_mut().for_each(|x| x.offer(&p)),
                EngineEvent::Notice(m) => log(m),
                EngineEvent::Ended => {
                    o.lock().unwrap().iter().for_each(|x| x.end());
                    e.store(true, Ordering::SeqCst);
                }
            }),
        );
        rt.spawn(engine.run(rx));
        let _ = tx.try_send(EngineMsg::Configure { filler_fps: 2, max_delay_ms: 3_600_000, ramp_pct: 30, rewind_ms });
        let _ = tx.try_send(EngineMsg::SourceStart);
        Live { tx, outs, ended, lost: AtomicU64::new(0) }
    }

    fn send(&self, m: EngineMsg) {
        if self.tx.try_send(m).is_err() {
            self.lost.fetch_add(1, Ordering::Relaxed);
        }
    }
    pub fn packet(&self, kind: Kind, ts_ms: u32, data: Bytes) {
        self.send(EngineMsg::Packet(InPacket { kind, ts: ts_ms, data, vod: None }));
    }
    /// A sound frame, with the VOD's version of the same moment.
    pub fn sound(&self, ts_ms: u32, data: Bytes, vod: Option<Bytes>) {
        self.send(EngineMsg::Packet(InPacket { kind: Kind::Audio, ts: ts_ms, data, vod }));
    }
    pub fn set_delay(&self, seconds: u64, style: &str) {
        let how = match style {
            "Gradual" => Change::Gradual,
            "Still" => Change::Instant,
            _ => Change::Rewind,
        };
        self.send(EngineMsg::SetDelay { ms: seconds * 1000, filler: None, how });
    }
    /// Mark this moment. The answer comes when viewers get to it, which can be an hour later with a long
    /// delay: its place in the stream's video in milliseconds, or None if it was skipped.
    pub fn mark(&self) -> oneshot::Receiver<Option<u64>> {
        let (t, r) = oneshot::channel();
        self.send(EngineMsg::Mark(t));
        r
    }
    /// Stop taking new video. Viewers still get what's left in the delay buffer.
    pub fn end(&self) {
        self.send(EngineMsg::SourceEnd);
    }
    /// True once everything has been sent and the sites have been told the stream is over.
    pub fn done(&self) -> bool {
        self.ended.load(Ordering::SeqCst) && self.outs.lock().unwrap().iter().all(|o| !o.is_busy())
    }
    pub async fn status(&self) -> (Option<EngineStatus>, Vec<OutputStatus>) {
        let (t, r) = oneshot::channel();
        let e = if self.tx.try_send(EngineMsg::Status(t)).is_ok() { r.await.ok() } else { None };
        (e, self.outs.lock().unwrap().iter().map(|o| o.status()).collect())
    }
    pub fn lost(&self) -> u64 {
        self.lost.load(Ordering::Relaxed)
    }
}
